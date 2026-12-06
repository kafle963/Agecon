use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode},
    response::IntoResponse,
    Json,
};
use serde_json::{json, Value};

use crate::{
    database,
    errors::AppError,
    handlers::{agent_api::AgentBusinessListQuery, AppState},
    schemas::{AgentBusinessListResponse, BusinessProfileDto},
};

/// Public directory listing (only approved + publicly discoverable businesses).
pub async fn list_public_directory(
    State(state): State<AppState>,
    Query(query): Query<AgentBusinessListQuery>,
) -> Result<Json<AgentBusinessListResponse>, AppError> {
    state.agent_rate_limiter.check().await?;
    let res = database::list_public_agent_businesses(
        &state.pool,
        query.page,
        query.page_size,
        query.q.as_deref(),
        query.industry.as_deref(),
        query.service.as_deref(),
    )
    .await?;
    Ok(Json(res))
}

/// Public directory detail by `public_slug` or UUID (only approved + publicly discoverable).
pub async fn get_public_directory_business(
    State(state): State<AppState>,
    Path(slug_or_id): Path<String>,
) -> Result<Json<BusinessProfileDto>, AppError> {
    state.agent_rate_limiter.check().await?;
    let profile = database::get_public_business_by_slug_or_id(&state.pool, &slug_or_id).await?;
    Ok(Json(profile))
}

/// Machine-readable `llms.txt` index listing publicly discoverable businesses and agent endpoints.
pub async fn get_llms_txt(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    let list = database::list_public_agent_businesses(&state.pool, Some(1), Some(50), None, None, None).await?;

    let mut lines = vec![
        "# Agecon".to_string(),
        "".to_string(),
        "> Agent Enablement Platform providing verified, structured business profiles for AI agents.".to_string(),
        "".to_string(),
        "## Agent Interfaces".to_string(),
        "- OpenAPI Spec: /api/openapi.json".to_string(),
        "- Agent Directory API: /api/agent/businesses".to_string(),
        "- Public Directory API: /api/directory".to_string(),
        "".to_string(),
        "## Publicly Discoverable Businesses".to_string(),
    ];

    if list.items.is_empty() {
        lines.push("- No businesses have opted into public discovery yet.".to_string());
    } else {
        for item in list.items {
            let desc = item.description.as_deref().unwrap_or("No description provided.");
            lines.push(format!(
                "- [{}](/api/agent/businesses/{}): {}",
                item.name, item.id, desc
            ));
        }
    }

    Ok((
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        lines.join("\n"),
    ))
}

/// Schema.org JSON-LD representation (`LocalBusiness` / `Organization`) for a public business.
pub async fn get_schema_org_json_ld(
    State(state): State<AppState>,
    Path(slug_or_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    state.agent_rate_limiter.check().await?;
    let profile = database::get_public_business_by_slug_or_id(&state.pool, &slug_or_id).await?;
    Ok(Json(build_schema_org_json_ld(&profile)))
}

pub fn build_schema_org_json_ld(profile: &BusinessProfileDto) -> Value {
    let offers: Vec<Value> = profile
        .services
        .iter()
        .map(|s| {
            let mut obj = serde_json::Map::new();
            obj.insert("@type".into(), json!("Offer"));
            obj.insert(
                "itemOffered".into(),
                json!({
                    "@type": "Service",
                    "name": s.name,
                    "description": s.description,
                }),
            );
            if let Some(p) = &s.pricing {
                obj.insert("price".into(), json!(p));
            }
            Value::Object(obj)
        })
        .collect();

    json!({
        "@context": "https://schema.org",
        "@type": "Organization",
        "name": profile.name,
        "url": profile.website_url,
        "description": profile.description,
        "email": profile.contact_email,
        "telephone": profile.phone,
        "sameAs": profile.social_links,
        "makesOffer": offers,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use uuid::Uuid;

    #[test]
    fn builds_valid_schema_org_json_ld() {
        let profile = BusinessProfileDto {
            id: Uuid::new_v4(),
            name: "Northwind Studio".into(),
            website_url: "https://northwind.example".into(),
            description: Some("Design agency".into()),
            industry: Some("Design".into()),
            location: Some("Portland".into()),
            contact_email: Some("hi@northwind.example".into()),
            phone: None,
            business_hours: vec![],
            social_links: vec!["https://x.com/northwind".into()],
            is_approved: true,
            is_publicly_discoverable: true,
            public_slug: Some("northwind-studio".into()),
            services: vec![],
            portfolio_items: vec![],
            faqs: vec![],
            sources: vec![],
            readiness: crate::schemas::compute_readiness(
                "Northwind Studio",
                &Some("Design agency".into()),
                &Some("Design".into()),
                &Some("Portland".into()),
                &Some("hi@northwind.example".into()),
                &None,
                &[],
                &[],
                &[],
                true,
            ),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        let ld = build_schema_org_json_ld(&profile);
        assert_eq!(ld["@context"], "https://schema.org");
        assert_eq!(ld["@type"], "Organization");
        assert_eq!(ld["name"], "Northwind Studio");
    }
}
