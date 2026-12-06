pub mod agent_api;
pub mod agent_interactions;
pub mod agents_iam;
pub mod connectivity;
pub mod discovery;
pub mod interactions;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Html,
    Json,
};
use sqlx::PgPool;
use utoipa::OpenApi;
use uuid::Uuid;

use crate::{
    config::AppConfig,
    database,
    errors::AppError,
    schemas::{
        AgentActivityLogDto, AgentBusinessDetailDto, AgentBusinessListResponse,
        AgentBusinessSummaryDto, AgentCapabilitiesListResponse, AgentFaqsResponse,
        AgentKeySummaryDto, AgentPortfolioResponse, AgentPricingItemDto, AgentPricingResponse,
        AgentRequestDetailDto, AgentRequestDto, AgentRequestEventDto, AgentRequestListResponse,
        AgentRequestResponsesDto, AgentResponseDto, AgentServicesResponse, AgentUsageDto,
        BusinessCapabilityDto, BusinessPermissionDto, BusinessProfileDto, BusinessSummaryDto,
        CapabilityTemplateDto, CapabilityUsageStat, CreateBusinessRequest,
        CreateBusinessResponseRequest, CreateScanRequest, DailyRequestVolume, DashboardSummaryDto, ExtractedSourceDto, FaqDto,
        InteractionAnalyticsDto, PortfolioItemDto, PublicBusinessJson, PublicContactDto,
        ReadinessSummaryDto, RegisterAgentRequest, RegisterAgentResponse, RegisteredAgentDto,
        RotateKeyResponse, ScanJobResponse, ServiceDto, SettingsStatusDto,
        SubmitAgentRequestPayload, UpdateBusinessRequest, UpdateCapabilityRequest,
        UpdatePermissionRequest, UpdateRequestStatusBody, UpsertCapabilityRequest,
    },
    services::{agent_auth::PerAgentRateLimiter, rate_limiter::RateLimiter, scan_service},
};

/// Shared application state injected into every Axum handler.
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: AppConfig,
    pub rate_limiter: RateLimiter,
    pub agent_rate_limiter: RateLimiter,
    pub per_agent_rate_limiter: PerAgentRateLimiter,
}

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Agecon API",
        version = "0.4.0",
        description = "Agent Enablement Platform REST API with Agent Identity, Hashed API Keys, Business Permissions, Read-Only Connectivity, and Agent-to-Business Interaction Infrastructure."
    ),
    paths(
        create_scan,
        get_scan,
        list_businesses,
        create_business,
        get_business,
        update_business,
        get_public_business_json,
        get_dashboard,
        get_settings,
        agent_api::agent_list_businesses,
        agent_api::agent_get_business,
        agent_api::agent_get_services,
        agent_api::agent_get_pricing,
        agent_api::agent_get_portfolio,
        agent_api::agent_get_faqs,
        agents_iam::register_agent,
        agents_iam::list_agents,
        agents_iam::get_agent,
        agents_iam::get_agent_usage,
        agents_iam::rotate_agent_key,
        agents_iam::revoke_agent,
        agents_iam::list_business_permissions,
        agents_iam::update_business_permission,
        interactions::list_capability_templates,
        interactions::list_owner_capabilities,
        interactions::upsert_owner_capability,
        interactions::update_owner_capability,
        interactions::list_incoming_requests,
        interactions::get_incoming_request_detail,
        interactions::review_request,
        interactions::accept_request,
        interactions::reject_request,
        interactions::close_request,
        interactions::create_response,
        interactions::get_analytics,
        agent_interactions::agent_list_capabilities,
        agent_interactions::agent_submit_request,
        agent_interactions::agent_list_requests,
        agent_interactions::agent_get_request,
        agent_interactions::agent_get_request_responses
    ),
    components(schemas(
        CreateScanRequest,
        CreateBusinessRequest,
        ScanJobResponse,
        BusinessSummaryDto,
        BusinessProfileDto,
        UpdateBusinessRequest,
        PublicBusinessJson,
        PublicContactDto,
        ServiceDto,
        PortfolioItemDto,
        FaqDto,
        ExtractedSourceDto,
        ReadinessSummaryDto,
        DashboardSummaryDto,
        SettingsStatusDto,
        AgentBusinessSummaryDto,
        AgentBusinessListResponse,
        AgentBusinessDetailDto,
        AgentServicesResponse,
        AgentPricingItemDto,
        AgentPricingResponse,
        AgentPortfolioResponse,
        AgentFaqsResponse,
        AgentActivityLogDto,
        RegisterAgentRequest,
        RegisterAgentResponse,
        RegisteredAgentDto,
        AgentKeySummaryDto,
        RotateKeyResponse,
        BusinessPermissionDto,
        UpdatePermissionRequest,
        AgentUsageDto,
        CapabilityTemplateDto,
        BusinessCapabilityDto,
        UpsertCapabilityRequest,
        UpdateCapabilityRequest,
        AgentCapabilitiesListResponse,
        SubmitAgentRequestPayload,
        AgentRequestDto,
        AgentRequestListResponse,
        AgentResponseDto,
        AgentRequestEventDto,
        AgentRequestDetailDto,
        AgentRequestResponsesDto,
        CreateBusinessResponseRequest,
        UpdateRequestStatusBody,
        CapabilityUsageStat,
        DailyRequestVolume,
        InteractionAnalyticsDto
    ))
)]
pub struct ApiDoc;

#[utoipa::path(
    post,
    path = "/api/scans",
    request_body = CreateScanRequest,
    responses(
        (status = 201, description = "Website scan completed", body = ScanJobResponse),
        (status = 400, description = "Invalid URL"),
        (status = 403, description = "Blocked unsafe URL"),
        (status = 429, description = "Rate limit exceeded")
    ),
    tag = "Scans"
)]
pub async fn create_scan(
    State(state): State<AppState>,
    Json(payload): Json<CreateScanRequest>,
) -> Result<(StatusCode, Json<ScanJobResponse>), AppError> {
    let job = scan_service::run_website_scan(
        &state.pool,
        &state.config,
        &state.rate_limiter,
        &payload.url,
    )
    .await?;

    Ok((StatusCode::CREATED, Json(job)))
}

#[utoipa::path(
    get,
    path = "/api/scans/{scan_id}",
    params(("scan_id" = Uuid, Path, description = "Scan job UUID")),
    responses(
        (status = 200, description = "Scan job details", body = ScanJobResponse),
        (status = 404, description = "Scan job not found")
    ),
    tag = "Scans"
)]
pub async fn get_scan(
    State(state): State<AppState>,
    Path(scan_id): Path<Uuid>,
) -> Result<Json<ScanJobResponse>, AppError> {
    let job = database::get_scan_job(&state.pool, scan_id).await?;
    Ok(Json(job))
}

#[utoipa::path(
    get,
    path = "/api/businesses",
    responses(
        (status = 200, description = "List of business profiles", body = [BusinessSummaryDto])
    ),
    tag = "Businesses"
)]
pub async fn list_businesses(
    State(state): State<AppState>,
) -> Result<Json<Vec<BusinessSummaryDto>>, AppError> {
    let items = database::list_businesses(&state.pool).await?;
    Ok(Json(items))
}

#[utoipa::path(
    post,
    path = "/api/businesses",
    request_body = CreateBusinessRequest,
    responses(
        (status = 201, description = "Business profile created manually", body = BusinessProfileDto),
        (status = 400, description = "Invalid business fields")
    ),
    tag = "Businesses"
)]
pub async fn create_business(
    State(state): State<AppState>,
    Json(payload): Json<CreateBusinessRequest>,
) -> Result<(StatusCode, Json<BusinessProfileDto>), AppError> {
    let created = database::create_business_manual(&state.pool, &payload).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

#[utoipa::path(
    get,
    path = "/api/businesses/{business_id}",
    params(("business_id" = Uuid, Path, description = "Business profile UUID")),
    responses(
        (status = 200, description = "Full business profile", body = BusinessProfileDto),
        (status = 404, description = "Business not found")
    ),
    tag = "Businesses"
)]
pub async fn get_business(
    State(state): State<AppState>,
    Path(business_id): Path<Uuid>,
) -> Result<Json<BusinessProfileDto>, AppError> {
    let profile = database::get_business_detail(&state.pool, business_id).await?;
    Ok(Json(profile))
}

#[utoipa::path(
    patch,
    path = "/api/businesses/{business_id}",
    params(("business_id" = Uuid, Path, description = "Business profile UUID")),
    request_body = UpdateBusinessRequest,
    responses(
        (status = 200, description = "Updated business profile", body = BusinessProfileDto),
        (status = 404, description = "Business not found")
    ),
    tag = "Businesses"
)]
pub async fn update_business(
    State(state): State<AppState>,
    Path(business_id): Path<Uuid>,
    Json(payload): Json<UpdateBusinessRequest>,
) -> Result<Json<BusinessProfileDto>, AppError> {
    if payload.name.trim().is_empty() {
        return Err(AppError::BadRequest("Business name cannot be empty".to_string()));
    }
    let updated = database::update_business(&state.pool, business_id, &payload).await?;
    Ok(Json(updated))
}

#[utoipa::path(
    get,
    path = "/api/businesses/{business_id}/public.json",
    params(("business_id" = Uuid, Path, description = "Business profile UUID")),
    responses(
        (status = 200, description = "Approved public JSON profile for AI agents", body = PublicBusinessJson),
        (status = 403, description = "Profile is not approved for public access"),
        (status = 404, description = "Business not found")
    ),
    tag = "Public Agent JSON"
)]
pub async fn get_public_business_json(
    State(state): State<AppState>,
    Path(business_id): Path<Uuid>,
) -> Result<Json<PublicBusinessJson>, AppError> {
    let profile = database::get_business_detail(&state.pool, business_id).await?;
    if !profile.is_approved {
        return Err(AppError::UnsafeUrl(
            "Business profile is not approved for public agent access yet".to_string(),
        ));
    }

    Ok(Json(PublicBusinessJson {
        schema_version: "0.1".to_string(),
        business_id: profile.id,
        name: profile.name,
        website_url: profile.website_url,
        description: profile.description,
        industry: profile.industry,
        location: profile.location,
        contact: PublicContactDto {
            email: profile.contact_email,
            phone: profile.phone,
        },
        business_hours: profile.business_hours,
        social_links: profile.social_links,
        services: profile.services,
        portfolio_items: profile.portfolio_items,
        faqs: profile.faqs,
        approved_at: profile.updated_at,
    }))
}

#[utoipa::path(
    get,
    path = "/api/dashboard",
    responses(
        (status = 200, description = "Dashboard overview metrics", body = DashboardSummaryDto)
    ),
    tag = "Dashboard"
)]
pub async fn get_dashboard(
    State(state): State<AppState>,
) -> Result<Json<DashboardSummaryDto>, AppError> {
    let summary = database::get_dashboard_summary(&state.pool).await?;
    Ok(Json(summary))
}

#[utoipa::path(
    get,
    path = "/api/settings",
    responses(
        (status = 200, description = "Application settings status", body = SettingsStatusDto)
    ),
    tag = "Settings"
)]
pub async fn get_settings(State(state): State<AppState>) -> Json<SettingsStatusDto> {
    Json(SettingsStatusDto {
        llm_configured: state.config.is_llm_configured(),
        llm_model: state.config.llm_model.clone(),
        llm_base_url: state.config.llm_base_url.clone(),
        scan_max_pages: state.config.scan_max_pages,
        scan_timeout_seconds: state.config.scan_timeout_seconds,
        scan_rate_limit_per_minute: state.config.scan_rate_limit_per_minute,
    })
}

pub async fn openapi_json() -> Json<utoipa::openapi::OpenApi> {
    Json(ApiDoc::openapi())
}

pub async fn docs_html() -> Html<&'static str> {
    Html(
        r#"<!doctype html>
<html>
<head>
  <title>Agecon API Docs</title>
  <link rel="stylesheet" href="https://unpkg.com/swagger-ui-dist@5/swagger-ui.css" />
</head>
<body>
  <div id="swagger-ui"></div>
  <script src="https://unpkg.com/swagger-ui-dist@5/swagger-ui-bundle.js"></script>
  <script>
    SwaggerUIBundle({ url: '/api/openapi.json', dom_id: '#swagger-ui' });
  </script>
</body>
</html>"#,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn openapi_spec_contains_all_core_endpoints() {
        let doc = ApiDoc::openapi();
        let json = serde_json::to_value(&doc).unwrap();
        let paths = json["paths"].as_object().unwrap();
        assert!(paths.contains_key("/api/scans"));
        assert!(paths.contains_key("/api/scans/{scan_id}"));
        assert!(paths.contains_key("/api/businesses"));
        assert!(paths.contains_key("/api/businesses/{business_id}"));
        assert!(paths.contains_key("/api/businesses/{business_id}/public.json"));
        assert!(paths.contains_key("/api/agent/businesses"));
        assert!(paths.contains_key("/api/agent/businesses/{business_id}"));
        assert!(paths.contains_key("/api/agent/businesses/{business_id}/services"));
        assert!(paths.contains_key("/api/agent/businesses/{business_id}/pricing"));
        assert!(paths.contains_key("/api/agent/businesses/{business_id}/portfolio"));
        assert!(paths.contains_key("/api/agent/businesses/{business_id}/faqs"));
        assert!(paths.contains_key("/api/agents"));
        assert!(paths.contains_key("/api/agents/{agent_id}/rotate-key"));
        assert!(paths.contains_key("/api/businesses/{business_id}/permissions"));
        assert!(paths.contains_key("/api/agent/businesses/{business_id}/capabilities"));
        assert!(paths.contains_key("/api/agent/requests"));
        assert!(paths.contains_key("/api/agent/requests/{request_id}"));
        assert!(paths.contains_key("/api/agent/requests/{request_id}/responses"));
        assert!(paths.contains_key("/api/interactions/requests"));
        assert!(paths.contains_key("/api/interactions/analytics"));
    }
}
