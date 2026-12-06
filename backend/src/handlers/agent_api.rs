use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use serde::{Deserialize, Serialize};
use utoipa::IntoParams;
use uuid::Uuid;

use crate::{
    database,
    errors::AppError,
    handlers::AppState,
    models::RegisteredAgent,
    schemas::{
        AgentBusinessDetailDto, AgentBusinessListResponse, AgentFaqsResponse,
        AgentPortfolioResponse, AgentPricingItemDto, AgentPricingResponse, AgentServicesResponse,
        BusinessProfileDto, PublicContactDto,
    },
    services::agent_auth,
};

#[derive(Debug, Deserialize, IntoParams)]
pub struct AgentBusinessListQuery {
    pub page: Option<i64>,
    pub page_size: Option<i64>,
    pub q: Option<String>,
    pub industry: Option<String>,
    pub service: Option<String>,
}

fn outcome_from_error(err: &AppError) -> (&'static str, i32) {
    match err {
        AppError::RateLimited => ("rate_limited", 429),
        AppError::Unauthorized(_) => ("unauthorized", 401),
        AppError::NotFound(_) => ("not_found", 404),
        AppError::Forbidden(_) | AppError::UnsafeUrl(_) => ("rejected", 403),
        AppError::BadRequest(_) | AppError::InvalidUrl(_) => ("bad_request", 400),
        _ => ("error", 500),
    }
}

/// Optional/Required Agent Authentication + Per-Agent Rate Limiting.
/// If `Authorization: Bearer <key>` or `X-Agent-Key: <key>` is present, validates it strictly.
async fn authenticate_if_present(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<Option<RegisteredAgent>, AppError> {
    if let Some(plaintext) = agent_auth::extract_api_key(headers) {
        let agent = database::authenticate_agent_by_key(&state.pool, &plaintext).await?;
        state
            .per_agent_rate_limiter
            .check(agent.id, agent.rate_limit_per_minute)
            .await?;
        let key_hash = agent_auth::hash_api_key(&plaintext);
        database::increment_agent_usage(&state.pool, agent.id, &key_hash).await;
        Ok(Some(agent))
    } else {
        state.agent_rate_limiter.check().await?;
        Ok(None)
    }
}

/// Enforces V2 + V3 access rules for a specific business:
/// - Unapproved businesses are always rejected (`403 Forbidden`).
/// - Publicly discoverable approved businesses remain accessible (V2 compatibility).
/// - Restricted (approved, non-discoverable) businesses require a valid agent API key
///   AND an explicit `business_agent_permissions` grant (`401` / `403`).
async fn authorize_business_access(
    state: &AppState,
    headers: &HeaderMap,
    business_id: Uuid,
    endpoint: &str,
) -> Result<(BusinessProfileDto, Option<Uuid>), AppError> {
    let agent = match authenticate_if_present(state, headers).await {
        Ok(a) => a,
        Err(err) => {
            let (outcome, code) = outcome_from_error(&err);
            database::record_agent_activity_with_agent(
                &state.pool,
                Some(business_id),
                None,
                "rest",
                endpoint,
                outcome,
                code,
            )
            .await;
            return Err(err);
        }
    };

    let agent_id = agent.as_ref().map(|a| a.id);

    let profile = match database::get_business_detail(&state.pool, business_id).await {
        Ok(p) => p,
        Err(err) => {
            let (outcome, code) = outcome_from_error(&err);
            database::record_agent_activity_with_agent(
                &state.pool,
                Some(business_id),
                agent_id,
                "rest",
                endpoint,
                outcome,
                code,
            )
            .await;
            return Err(err);
        }
    };

    if !profile.is_approved {
        database::record_agent_activity_with_agent(
            &state.pool,
            Some(business_id),
            agent_id,
            "rest",
            endpoint,
            "rejected",
            403,
        )
        .await;
        return Err(AppError::Forbidden(
            "Business profile is not approved for agent access".to_string(),
        ));
    }

    if !profile.is_publicly_discoverable {
        let Some(ref auth_agent) = agent else {
            database::record_agent_activity_with_agent(
                &state.pool,
                Some(business_id),
                None,
                "rest",
                endpoint,
                "unauthorized",
                401,
            )
            .await;
            return Err(AppError::Unauthorized(
                "Authentication required to access this restricted business profile".to_string(),
            ));
        };

        let allowed = database::is_agent_permitted_for_business(
            &state.pool,
            business_id,
            auth_agent.id,
        )
        .await?;

        if !allowed {
            database::record_agent_activity_with_agent(
                &state.pool,
                Some(business_id),
                Some(auth_agent.id),
                "rest",
                endpoint,
                "rejected",
                403,
            )
            .await;
            return Err(AppError::Forbidden(
                "Agent is not permitted to access this business".to_string(),
            ));
        }
    }

    database::record_agent_activity_with_agent(
        &state.pool,
        Some(business_id),
        agent_id,
        "rest",
        endpoint,
        "success",
        200,
    )
    .await;

    Ok((profile, agent_id))
}

#[utoipa::path(
    get,
    path = "/api/agent/businesses",
    params(AgentBusinessListQuery),
    responses(
        (status = 200, description = "Paginated list of publicly discoverable approved businesses", body = AgentBusinessListResponse),
        (status = 401, description = "Invalid agent API key"),
        (status = 429, description = "Rate limit exceeded")
    ),
    tag = "Agent API"
)]
pub async fn agent_list_businesses(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AgentBusinessListQuery>,
) -> Result<Json<AgentBusinessListResponse>, AppError> {
    let agent = match authenticate_if_present(&state, &headers).await {
        Ok(a) => a,
        Err(err) => {
            let (outcome, code) = outcome_from_error(&err);
            database::record_agent_activity_with_agent(
                &state.pool,
                None,
                None,
                "rest",
                "GET /api/agent/businesses",
                outcome,
                code,
            )
            .await;
            return Err(err);
        }
    };
    let agent_id = agent.map(|a| a.id);

    match database::list_public_agent_businesses(
        &state.pool,
        query.page,
        query.page_size,
        query.q.as_deref(),
        query.industry.as_deref(),
        query.service.as_deref(),
    )
    .await
    {
        Ok(res) => {
            database::record_agent_activity_with_agent(
                &state.pool,
                None,
                agent_id,
                "rest",
                "GET /api/agent/businesses",
                "success",
                200,
            )
            .await;
            Ok(Json(res))
        }
        Err(err) => {
            let (outcome, code) = outcome_from_error(&err);
            database::record_agent_activity_with_agent(
                &state.pool,
                None,
                agent_id,
                "rest",
                "GET /api/agent/businesses",
                outcome,
                code,
            )
            .await;
            Err(err)
        }
    }
}

#[utoipa::path(
    get,
    path = "/api/agent/businesses/{business_id}",
    params(("business_id" = Uuid, Path, description = "Business UUID")),
    responses(
        (status = 200, description = "Approved business profile for external AI agents", body = AgentBusinessDetailDto),
        (status = 401, description = "Authentication required or invalid API key"),
        (status = 403, description = "Business profile is not approved or agent lacks permission"),
        (status = 404, description = "Business not found")
    ),
    tag = "Agent API"
)]
pub async fn agent_get_business(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(business_id): Path<Uuid>,
) -> Result<Json<AgentBusinessDetailDto>, AppError> {
    let endpoint = format!("GET /api/agent/businesses/{business_id}");
    let (p, _) = authorize_business_access(&state, &headers, business_id, &endpoint).await?;

    Ok(Json(AgentBusinessDetailDto {
        id: p.id,
        slug: p.public_slug,
        name: p.name,
        website_url: p.website_url,
        description: p.description,
        industry: p.industry,
        location: p.location,
        contact: PublicContactDto {
            email: p.contact_email,
            phone: p.phone,
        },
        business_hours: p.business_hours,
        social_links: p.social_links,
        approved_at: p.updated_at,
    }))
}

#[utoipa::path(
    get,
    path = "/api/agent/businesses/{business_id}/services",
    params(("business_id" = Uuid, Path, description = "Business UUID")),
    responses(
        (status = 200, description = "Approved business services", body = AgentServicesResponse),
        (status = 401, description = "Authentication required or invalid API key"),
        (status = 403, description = "Business profile is not approved or agent lacks permission"),
        (status = 404, description = "Business not found")
    ),
    tag = "Agent API"
)]
pub async fn agent_get_services(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(business_id): Path<Uuid>,
) -> Result<Json<AgentServicesResponse>, AppError> {
    let endpoint = format!("GET /api/agent/businesses/{business_id}/services");
    let (p, _) = authorize_business_access(&state, &headers, business_id, &endpoint).await?;

    Ok(Json(AgentServicesResponse {
        business_id: p.id,
        business_name: p.name,
        services: p.services,
    }))
}

#[utoipa::path(
    get,
    path = "/api/agent/businesses/{business_id}/pricing",
    params(("business_id" = Uuid, Path, description = "Business UUID")),
    responses(
        (status = 200, description = "Publicly approved pricing items", body = AgentPricingResponse),
        (status = 401, description = "Authentication required or invalid API key"),
        (status = 403, description = "Business profile is not approved or agent lacks permission"),
        (status = 404, description = "Business not found")
    ),
    tag = "Agent API"
)]
pub async fn agent_get_pricing(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(business_id): Path<Uuid>,
) -> Result<Json<AgentPricingResponse>, AppError> {
    let endpoint = format!("GET /api/agent/businesses/{business_id}/pricing");
    let (p, _) = authorize_business_access(&state, &headers, business_id, &endpoint).await?;

    Ok(Json(AgentPricingResponse {
        business_id: p.id,
        business_name: p.name,
        pricing_items: extract_public_pricing(&p.services),
    }))
}

#[utoipa::path(
    get,
    path = "/api/agent/businesses/{business_id}/portfolio",
    params(("business_id" = Uuid, Path, description = "Business UUID")),
    responses(
        (status = 200, description = "Approved portfolio items", body = AgentPortfolioResponse),
        (status = 401, description = "Authentication required or invalid API key"),
        (status = 403, description = "Business profile is not approved or agent lacks permission"),
        (status = 404, description = "Business not found")
    ),
    tag = "Agent API"
)]
pub async fn agent_get_portfolio(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(business_id): Path<Uuid>,
) -> Result<Json<AgentPortfolioResponse>, AppError> {
    let endpoint = format!("GET /api/agent/businesses/{business_id}/portfolio");
    let (p, _) = authorize_business_access(&state, &headers, business_id, &endpoint).await?;

    Ok(Json(AgentPortfolioResponse {
        business_id: p.id,
        business_name: p.name,
        portfolio_items: p.portfolio_items,
    }))
}

#[utoipa::path(
    get,
    path = "/api/agent/businesses/{business_id}/faqs",
    params(("business_id" = Uuid, Path, description = "Business UUID")),
    responses(
        (status = 200, description = "Approved business FAQs", body = AgentFaqsResponse),
        (status = 401, description = "Authentication required or invalid API key"),
        (status = 403, description = "Business profile is not approved or agent lacks permission"),
        (status = 404, description = "Business not found")
    ),
    tag = "Agent API"
)]
pub async fn agent_get_faqs(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(business_id): Path<Uuid>,
) -> Result<Json<AgentFaqsResponse>, AppError> {
    let endpoint = format!("GET /api/agent/businesses/{business_id}/faqs");
    let (p, _) = authorize_business_access(&state, &headers, business_id, &endpoint).await?;

    Ok(Json(AgentFaqsResponse {
        business_id: p.id,
        business_name: p.name,
        faqs: p.faqs,
    }))
}

pub fn extract_public_pricing(services: &[crate::schemas::ServiceDto]) -> Vec<AgentPricingItemDto> {
    services
        .iter()
        .filter_map(|s| {
            let pricing = s.pricing.as_deref()?.trim();
            if pricing.is_empty() {
                return None;
            }
            Some(AgentPricingItemDto {
                service_name: s.name.clone(),
                pricing: pricing.to_string(),
                description: s.description.clone(),
                source_url: s.source_url.clone(),
            })
        })
        .collect()
}

#[derive(Debug, Deserialize)]
pub struct AgentQueryRequest {
    pub business_id: Uuid,
    pub question: String,
    pub requires_owner: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct AgentQueryResponse {
    pub answered: bool,
    pub answer: Option<String>,
    pub sources: Vec<String>,
    pub needs_owner: bool,
}

fn build_fact_context_and_sources(
    facts: &[database::BusinessFactMatch],
    fallback_website_url: &str,
) -> (String, Vec<String>, Vec<Uuid>) {
    let context = facts
        .iter()
        .enumerate()
        .map(|(i, f)| format!("[{}] {}", i + 1, f.content))
        .collect::<Vec<_>>()
        .join("\n");

    let mut sources: Vec<String> = Vec::new();
    for fact in facts {
        let candidate = fact
            .source_url
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| fallback_website_url.trim());
        if !candidate.is_empty() && !sources.iter().any(|s| s == candidate) {
            sources.push(candidate.to_string());
        }
    }

    let fact_ids = facts.iter().map(|f| f.id).collect();
    (context, sources, fact_ids)
}

async fn escalate_query(
    state: &AppState,
    business_id: Uuid,
    agent_id: Option<Uuid>,
    question: &str,
    endpoint: &str,
    fact_ids: Vec<Uuid>,
) -> Result<Json<AgentQueryResponse>, AppError> {
    database::record_agent_query_log(
        &state.pool,
        business_id,
        agent_id,
        question,
        &fact_ids,
        None,
        &[],
        false,
        true,
    )
    .await;
    database::record_agent_activity_with_agent(
        &state.pool,
        Some(business_id),
        agent_id,
        "rest",
        endpoint,
        "escalated",
        200,
    )
    .await;
    Ok(Json(AgentQueryResponse {
        answered: false,
        answer: None,
        sources: vec![],
        needs_owner: true,
    }))
}

/// Website-first instant Q&A endpoint (`POST /api/agent/query`).
/// Searches scanned business facts with PostgreSQL full-text search, phrases a concise
/// source-cited reply via the configured OpenAI-compatible LLM, or returns `needs_owner: true`.
pub async fn agent_query(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<AgentQueryRequest>,
) -> Result<Json<AgentQueryResponse>, AppError> {
    let endpoint = "POST /api/agent/query";
    let question = req.question.trim();
    if question.is_empty() {
        return Err(AppError::BadRequest("question cannot be empty".to_string()));
    }

    let (profile, agent_id) =
        authorize_business_access(&state, &headers, req.business_id, endpoint).await?;

    if req.requires_owner.unwrap_or(false) {
        return escalate_query(&state, req.business_id, agent_id, question, endpoint, vec![]).await;
    }

    let facts = database::search_business_facts(&state.pool, req.business_id, question).await?;
    if facts.is_empty() {
        return escalate_query(&state, req.business_id, agent_id, question, endpoint, vec![]).await;
    }

    let (context, sources, fact_ids) =
        build_fact_context_and_sources(&facts, &profile.website_url);

    // Rule: never answer without a verifiable source URL.
    if sources.is_empty() {
        return escalate_query(&state, req.business_id, agent_id, question, endpoint, fact_ids).await;
    }

    let answer_opt = crate::extractor::llm_extractor::complete_text(
        "Answer ONLY from the numbered facts. Be brief. If the facts do not answer the question, reply exactly NOT_FOUND.",
        &format!("Facts:\n{context}\n\nQuestion: {question}"),
        &state.config,
    )
    .await
    .map_err(AppError::Internal)?;

    let answer = match answer_opt {
        Some(text) => {
            if text.trim() == "NOT_FOUND" {
                return escalate_query(&state, req.business_id, agent_id, question, endpoint, fact_ids).await;
            }
            text
        }
        None => facts[0].content.clone(),
    };

    database::record_agent_query_log(
        &state.pool,
        req.business_id,
        agent_id,
        question,
        &fact_ids,
        Some(&answer),
        &sources,
        true,
        false,
    )
    .await;
    database::record_agent_activity_with_agent(
        &state.pool,
        Some(req.business_id),
        agent_id,
        "rest",
        endpoint,
        "success",
        200,
    )
    .await;

    Ok(Json(AgentQueryResponse {
        answered: true,
        answer: Some(answer),
        sources,
        needs_owner: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schemas::{clamp_pagination, ServiceDto};

    #[test]
    fn clamps_pagination_to_safe_bounds() {
        assert_eq!(clamp_pagination(None, None), (1, 20, 0));
        assert_eq!(clamp_pagination(Some(0), Some(200)), (1, 50, 0));
        assert_eq!(clamp_pagination(Some(3), Some(10)), (3, 10, 20));
    }

    #[test]
    fn filters_only_services_with_public_pricing() {
        let services = vec![
            ServiceDto {
                id: None,
                name: "SEO Audit".into(),
                description: Some("Full site audit".into()),
                pricing: Some("$499".into()),
                source_url: None,
            },
            ServiceDto {
                id: None,
                name: "Custom Enterprise".into(),
                description: None,
                pricing: Some("   ".into()),
                source_url: None,
            },
            ServiceDto {
                id: None,
                name: "Consulting".into(),
                description: None,
                pricing: None,
                source_url: None,
            },
        ];

        let pricing = extract_public_pricing(&services);
        assert_eq!(pricing.len(), 1);
        assert_eq!(pricing[0].service_name, "SEO Audit");
        assert_eq!(pricing[0].pricing, "$499");
    }

    #[test]
    fn deduplicates_sources_and_numbers_facts() {
        let f1 = Uuid::new_v4();
        let f2 = Uuid::new_v4();
        let facts = vec![
            database::BusinessFactMatch {
                id: f1,
                content: "SEO Audit (Pricing: $499)".into(),
                source_url: Some("https://example.com/pricing".into()),
                rank: 0.9,
            },
            database::BusinessFactMatch {
                id: f2,
                content: "Hours: Mon-Fri 9-5".into(),
                source_url: Some("https://example.com/pricing".into()),
                rank: 0.7,
            },
        ];

        let (ctx, sources, ids) = build_fact_context_and_sources(&facts, "https://example.com");
        assert!(ctx.contains("[1] SEO Audit"));
        assert!(ctx.contains("[2] Hours: Mon-Fri 9-5"));
        assert_eq!(sources, vec!["https://example.com/pricing".to_string()]);
        assert_eq!(ids, vec![f1, f2]);
    }
}
