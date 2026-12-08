use axum::{
    extract::DefaultBodyLimit,
    middleware as axum_middleware,
    routing::{get, patch, post, put},
    Json, Router,
};
use serde::Serialize;

use crate::{
    handlers::{
        agent_api, agent_interactions, agents_iam, connectivity, create_business, create_scan,
        discovery, docs_html, get_business, get_dashboard, get_public_business_json, get_scan,
        get_settings, interactions, list_businesses, openapi_json, update_business, AppState,
    },
    middleware::admin_auth::{require_admin_auth, security_headers},
};

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    service: &'static str,
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        service: "Agecon-backend",
    })
}

/// Builds the Axum `Router` with all API, OpenAPI, and health routes.
pub fn create_router(state: AppState) -> Router {
    // Tier 1: Public health & read-only discovery endpoints
    let public_routes = Router::new()
        .route("/health", get(health))
        .route("/llms.txt", get(discovery::get_llms_txt))
        .route("/api/directory", get(discovery::list_public_directory))
        .route(
            "/api/directory/:slug_or_id",
            get(discovery::get_public_directory_business),
        )
        .route(
            "/api/directory/:slug_or_id/schema.json",
            get(discovery::get_schema_org_json_ld),
        )
        .route(
            "/api/businesses/:business_id/public.json",
            get(get_public_business_json),
        );

    // Tier 2: External Agent API (X-Agent-Key / Bearer + per-agent rate limiter)
    let agent_routes = Router::new()
        .route("/api/agent/query", post(agent_api::agent_query))
        .route("/api/agent/businesses", get(agent_api::agent_list_businesses))
        .route(
            "/api/agent/businesses/:business_id",
            get(agent_api::agent_get_business),
        )
        .route(
            "/api/agent/businesses/:business_id/services",
            get(agent_api::agent_get_services),
        )
        .route(
            "/api/agent/businesses/:business_id/pricing",
            get(agent_api::agent_get_pricing),
        )
        .route(
            "/api/agent/businesses/:business_id/portfolio",
            get(agent_api::agent_get_portfolio),
        )
        .route(
            "/api/agent/businesses/:business_id/faqs",
            get(agent_api::agent_get_faqs),
        )
        .route(
            "/api/agent/businesses/:business_id/capabilities",
            get(agent_interactions::agent_list_capabilities),
        )
        .route(
            "/api/agent/requests",
            post(agent_interactions::agent_submit_request),
        )
        .route(
            "/api/agent/requests",
            get(agent_interactions::agent_list_requests),
        )
        .route(
            "/api/agent/requests/:request_id",
            get(agent_interactions::agent_get_request),
        )
        .route(
            "/api/agent/requests/:request_id/responses",
            get(agent_interactions::agent_get_request_responses),
        );

    // Tier 3: Owner / Admin Control Plane (protected by ADMIN_API_KEY)
    let admin_routes = Router::new()
        .route("/docs", get(docs_html))
        .route("/api/openapi.json", get(openapi_json))
        .route("/api/dashboard", get(get_dashboard))
        .route("/api/settings", get(get_settings))
        .route("/api/scans", post(create_scan))
        .route("/api/scans/:scan_id", get(get_scan))
        .route("/api/businesses", get(list_businesses))
        .route("/api/businesses", post(create_business))
        .route("/api/businesses/:business_id", get(get_business))
        .route("/api/businesses/:business_id", patch(update_business))
        .route(
            "/api/connectivity/overview",
            get(connectivity::get_connectivity_overview),
        )
        .route(
            "/api/connectivity/activity",
            get(connectivity::get_connectivity_activity),
        )
        .route("/api/agents", post(agents_iam::register_agent))
        .route("/api/agents", get(agents_iam::list_agents))
        .route("/api/agents/:agent_id", get(agents_iam::get_agent))
        .route(
            "/api/agents/:agent_id/usage",
            get(agents_iam::get_agent_usage),
        )
        .route(
            "/api/agents/:agent_id/rotate-key",
            post(agents_iam::rotate_agent_key),
        )
        .route(
            "/api/agents/:agent_id/revoke",
            post(agents_iam::revoke_agent),
        )
        .route(
            "/api/businesses/:business_id/permissions",
            get(agents_iam::list_business_permissions),
        )
        .route(
            "/api/businesses/:business_id/permissions/:agent_id",
            put(agents_iam::update_business_permission),
        )
        .route(
            "/api/capabilities/templates",
            get(interactions::list_capability_templates),
        )
        .route(
            "/api/businesses/:business_id/capabilities",
            get(interactions::list_owner_capabilities),
        )
        .route(
            "/api/businesses/:business_id/capabilities",
            post(interactions::upsert_owner_capability),
        )
        .route(
            "/api/businesses/:business_id/capabilities/:capability_id",
            patch(interactions::update_owner_capability),
        )
        .route(
            "/api/interactions/requests",
            get(interactions::list_incoming_requests),
        )
        .route(
            "/api/interactions/requests/:request_id",
            get(interactions::get_incoming_request_detail),
        )
        .route(
            "/api/interactions/requests/:request_id/review",
            post(interactions::review_request),
        )
        .route(
            "/api/interactions/requests/:request_id/accept",
            post(interactions::accept_request),
        )
        .route(
            "/api/interactions/requests/:request_id/reject",
            post(interactions::reject_request),
        )
        .route(
            "/api/interactions/requests/:request_id/close",
            post(interactions::close_request),
        )
        .route(
            "/api/interactions/requests/:request_id/responses",
            post(interactions::create_response),
        )
        .route(
            "/api/interactions/analytics",
            get(interactions::get_analytics),
        )
        .layer(axum_middleware::from_fn_with_state(
            state.clone(),
            require_admin_auth,
        ));

    Router::new()
        .merge(public_routes)
        .merge(agent_routes)
        .merge(admin_routes)
        .layer(axum_middleware::from_fn(security_headers))
        .layer(DefaultBodyLimit::max(1024 * 1024))
        .with_state(state)
}
