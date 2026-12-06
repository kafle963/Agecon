use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::{
    database,
    errors::AppError,
    handlers::AppState,
    models::RegisteredAgent,
    schemas::{
        AgentCapabilitiesListResponse, AgentRequestDto, AgentRequestListResponse,
        AgentRequestResponsesDto, SubmitAgentRequestPayload,
    },
    services::{agent_auth, capabilities, mailer},
};

#[derive(Debug, Deserialize, IntoParams)]
pub struct AgentRequestsListQuery {
    pub status: Option<String>,
    pub business_id: Option<Uuid>,
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}

fn outcome_from_error(err: &AppError) -> (&'static str, i32) {
    match err {
        AppError::RateLimited => ("rate_limited", 429),
        AppError::Unauthorized(_) => ("unauthorized", 401),
        AppError::NotFound(_) => ("not_found", 404),
        AppError::Forbidden(_) | AppError::UnsafeUrl(_) => ("rejected", 403),
        AppError::BadRequest(_) | AppError::InvalidUrl(_) => ("bad_request", 400),
        AppError::Conflict(_) => ("conflict", 409),
        AppError::PayloadTooLarge(_) => ("payload_too_large", 413),
        _ => ("error", 500),
    }
}

/// Strictly authenticates an external agent using V3 API key (`Authorization: Bearer` or `X-Agent-Key`)
/// and enforces per-agent sliding-window rate limiting + usage tracking.
async fn require_authenticated_agent(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<RegisteredAgent, AppError> {
    let plaintext = agent_auth::extract_api_key(headers).ok_or_else(|| {
        AppError::Unauthorized(
            "Agent API key required (Authorization: Bearer <key> or X-Agent-Key)".to_string(),
        )
    })?;

    let agent = database::authenticate_agent_by_key(&state.pool, &plaintext).await?;
    state
        .per_agent_rate_limiter
        .check(agent.id, agent.rate_limit_per_minute)
        .await?;

    let key_hash = agent_auth::hash_api_key(&plaintext);
    database::increment_agent_usage(&state.pool, agent.id, &key_hash).await;
    Ok(agent)
}

async fn log_agent_interaction_error(
    state: &AppState,
    business_id: Option<Uuid>,
    agent_id: Option<Uuid>,
    endpoint: &str,
    err: &AppError,
) {
    let (outcome, code) = outcome_from_error(err);
    database::record_agent_activity_with_agent(
        &state.pool,
        business_id,
        agent_id,
        "rest",
        endpoint,
        outcome,
        code,
    )
    .await;
}

/// Verifies that the business is approved and the agent has permission to interact with it.
/// Publicly discoverable approved businesses are accessible to any authenticated active agent;
/// restricted businesses require an explicit `business_agent_permissions` grant.
async fn verify_business_interaction_access(
    state: &AppState,
    agent_id: Uuid,
    business_id: Uuid,
) -> Result<(String, Option<String>), AppError> {
    let profile = database::get_business_detail(&state.pool, business_id).await?;
    if !profile.is_approved {
        return Err(AppError::Forbidden(
            "Business profile is not approved for agent interactions".to_string(),
        ));
    }

    if !profile.is_publicly_discoverable {
        let allowed =
            database::is_agent_permitted_for_business(&state.pool, business_id, agent_id).await?;
        if !allowed {
            return Err(AppError::Forbidden(
                "Agent is not permitted to interact with this business".to_string(),
            ));
        }
    }

    Ok((profile.name, profile.contact_email))
}

#[utoipa::path(
    get,
    path = "/api/agent/businesses/{business_id}/capabilities",
    params(("business_id" = Uuid, Path, description = "Approved Business UUID")),
    responses(
        (status = 200, description = "Enabled and owner-approved capabilities for this business", body = AgentCapabilitiesListResponse),
        (status = 401, description = "Missing or invalid agent API key"),
        (status = 403, description = "Business not approved or agent not permitted"),
        (status = 404, description = "Business not found"),
        (status = 429, description = "Rate limit exceeded")
    ),
    tag = "Agent Interaction API"
)]
pub async fn agent_list_capabilities(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(business_id): Path<Uuid>,
) -> Result<Json<AgentCapabilitiesListResponse>, AppError> {
    let endpoint = "GET /api/agent/businesses/{id}/capabilities";
    let agent = match require_authenticated_agent(&state, &headers).await {
        Ok(a) => a,
        Err(err) => {
            log_agent_interaction_error(&state, Some(business_id), None, endpoint, &err).await;
            return Err(err);
        }
    };

    let (business_name, _) = match verify_business_interaction_access(&state, agent.id, business_id).await
    {
        Ok(name) => name,
        Err(err) => {
            log_agent_interaction_error(&state, Some(business_id), Some(agent.id), endpoint, &err)
                .await;
            return Err(err);
        }
    };

    let caps = database::list_business_capabilities(&state.pool, business_id, true).await?;
    database::record_agent_activity_with_agent(
        &state.pool,
        Some(business_id),
        Some(agent.id),
        "rest",
        endpoint,
        "success",
        200,
    )
    .await;

    Ok(Json(AgentCapabilitiesListResponse {
        business_id,
        business_name,
        capabilities: caps,
    }))
}

#[utoipa::path(
    post,
    path = "/api/agent/requests",
    request_body = SubmitAgentRequestPayload,
    responses(
        (status = 201, description = "Structured request submitted", body = AgentRequestDto),
        (status = 400, description = "Payload validation failed"),
        (status = 401, description = "Missing or invalid agent API key"),
        (status = 403, description = "Business/capability not permitted or disabled"),
        (status = 404, description = "Business or capability not found"),
        (status = 409, description = "Duplicate request detected"),
        (status = 413, description = "Payload exceeds maximum size"),
        (status = 429, description = "Rate limit exceeded")
    ),
    tag = "Agent Interaction API"
)]
pub async fn agent_submit_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<SubmitAgentRequestPayload>,
) -> Result<(StatusCode, Json<AgentRequestDto>), AppError> {
    let endpoint = "POST /api/agent/requests";
    let agent = match require_authenticated_agent(&state, &headers).await {
        Ok(a) => a,
        Err(err) => {
            log_agent_interaction_error(&state, Some(body.business_id), None, endpoint, &err).await;
            return Err(err);
        }
    };

    let (_, business_contact_email) =
        match verify_business_interaction_access(&state, agent.id, body.business_id).await {
            Ok(info) => info,
            Err(err) => {
                log_agent_interaction_error(
                    &state,
                    Some(body.business_id),
                    Some(agent.id),
                    endpoint,
                    &err,
                )
                .await;
                return Err(err);
            }
        };

    let cap = match database::get_business_capability(
        &state.pool,
        body.business_id,
        body.capability_id,
    )
    .await
    {
        Ok(c) => c,
        Err(err) => {
            log_agent_interaction_error(
                &state,
                Some(body.business_id),
                Some(agent.id),
                endpoint,
                &err,
            )
            .await;
            return Err(err);
        }
    };

    if !cap.is_enabled || !cap.owner_approved {
        let err = AppError::Forbidden(
            "Requested capability is currently disabled or awaiting owner approval".to_string(),
        );
        log_agent_interaction_error(
            &state,
            Some(body.business_id),
            Some(agent.id),
            endpoint,
            &err,
        )
        .await;
        return Err(err);
    }

    let (sanitized_payload, payload_hash) = match capabilities::validate_and_sanitize_payload(
        &cap.required_fields,
        &cap.optional_fields,
        &body.payload,
    ) {
        Ok(res) => res,
        Err(err) => {
            log_agent_interaction_error(
                &state,
                Some(body.business_id),
                Some(agent.id),
                endpoint,
                &err,
            )
            .await;
            return Err(err);
        }
    };

    match database::submit_agent_request(
        &state.pool,
        agent.id,
        body.business_id,
        cap.id,
        &cap.capability_type,
        sanitized_payload,
        &payload_hash,
    )
    .await
    {
        Ok(created) => {
            database::record_agent_activity_with_agent(
                &state.pool,
                Some(body.business_id),
                Some(agent.id),
                "rest",
                endpoint,
                "success",
                201,
            )
            .await;
            let reply_token = format!("req_{}", Uuid::new_v4().simple());
            if let Err(err) = database::set_request_reply_token(&state.pool, created.id, &reply_token).await {
                tracing::warn!(error = %err, request_id = %created.id, "Failed to persist reply_token");
            }
            mailer::spawn_request_notification(
                state.config.clone(),
                business_contact_email,
                created.clone(),
                Some(reply_token),
            );
            Ok((StatusCode::CREATED, Json(created)))
        }
        Err(err) => {
            log_agent_interaction_error(
                &state,
                Some(body.business_id),
                Some(agent.id),
                endpoint,
                &err,
            )
            .await;
            Err(err)
        }
    }
}

#[utoipa::path(
    get,
    path = "/api/agent/requests",
    params(AgentRequestsListQuery),
    responses(
        (status = 200, description = "Paginated requests submitted by the authenticated agent", body = AgentRequestListResponse),
        (status = 401, description = "Missing or invalid agent API key"),
        (status = 429, description = "Rate limit exceeded")
    ),
    tag = "Agent Interaction API"
)]
pub async fn agent_list_requests(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AgentRequestsListQuery>,
) -> Result<Json<AgentRequestListResponse>, AppError> {
    let endpoint = "GET /api/agent/requests";
    let agent = match require_authenticated_agent(&state, &headers).await {
        Ok(a) => a,
        Err(err) => {
            log_agent_interaction_error(&state, query.business_id, None, endpoint, &err).await;
            return Err(err);
        }
    };

    let res = database::list_agent_requests_for_agent(
        &state.pool,
        agent.id,
        query.status.as_deref(),
        query.business_id,
        query.page,
        query.page_size,
    )
    .await?;

    database::record_agent_activity_with_agent(
        &state.pool,
        query.business_id,
        Some(agent.id),
        "rest",
        endpoint,
        "success",
        200,
    )
    .await;

    Ok(Json(res))
}

#[utoipa::path(
    get,
    path = "/api/agent/requests/{request_id}",
    params(("request_id" = Uuid, Path, description = "Agent Request UUID")),
    responses(
        (status = 200, description = "Request status and details", body = AgentRequestDto),
        (status = 401, description = "Missing or invalid agent API key"),
        (status = 403, description = "Request belongs to another agent"),
        (status = 404, description = "Request not found"),
        (status = 429, description = "Rate limit exceeded")
    ),
    tag = "Agent Interaction API"
)]
pub async fn agent_get_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<Uuid>,
) -> Result<Json<AgentRequestDto>, AppError> {
    let endpoint = "GET /api/agent/requests/{id}";
    let agent = match require_authenticated_agent(&state, &headers).await {
        Ok(a) => a,
        Err(err) => {
            log_agent_interaction_error(&state, None, None, endpoint, &err).await;
            return Err(err);
        }
    };

    match database::get_agent_request_for_agent(&state.pool, agent.id, request_id).await {
        Ok(dto) => {
            database::record_agent_activity_with_agent(
                &state.pool,
                Some(dto.business_id),
                Some(agent.id),
                "rest",
                endpoint,
                "success",
                200,
            )
            .await;
            Ok(Json(dto))
        }
        Err(err) => {
            log_agent_interaction_error(&state, None, Some(agent.id), endpoint, &err).await;
            Err(err)
        }
    }
}

#[utoipa::path(
    get,
    path = "/api/agent/requests/{request_id}/responses",
    params(("request_id" = Uuid, Path, description = "Agent Request UUID")),
    responses(
        (status = 200, description = "Business responses for this request", body = AgentRequestResponsesDto),
        (status = 401, description = "Missing or invalid agent API key"),
        (status = 403, description = "Request belongs to another agent"),
        (status = 404, description = "Request not found"),
        (status = 429, description = "Rate limit exceeded")
    ),
    tag = "Agent Interaction API"
)]
pub async fn agent_get_request_responses(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<Uuid>,
) -> Result<Json<AgentRequestResponsesDto>, AppError> {
    let endpoint = "GET /api/agent/requests/{id}/responses";
    let agent = match require_authenticated_agent(&state, &headers).await {
        Ok(a) => a,
        Err(err) => {
            log_agent_interaction_error(&state, None, None, endpoint, &err).await;
            return Err(err);
        }
    };

    match database::get_agent_request_responses_for_agent(&state.pool, agent.id, request_id).await {
        Ok(dto) => {
            database::record_agent_activity_with_agent(
                &state.pool,
                None,
                Some(agent.id),
                "rest",
                endpoint,
                "success",
                200,
            )
            .await;
            Ok(Json(dto))
        }
        Err(err) => {
            log_agent_interaction_error(&state, None, Some(agent.id), endpoint, &err).await;
            Err(err)
        }
    }
}
