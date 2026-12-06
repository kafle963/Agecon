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
    schemas::{
        AgentRequestDetailDto, AgentRequestDto, AgentRequestListResponse, AgentResponseDto,
        BusinessCapabilityDto, CapabilityTemplateDto, CreateBusinessResponseRequest,
        InteractionAnalyticsDto, UpdateCapabilityRequest, UpdateRequestStatusBody,
        UpsertCapabilityRequest,
    },
    services::{agent_auth, capabilities},
};

#[derive(Debug, Deserialize, IntoParams)]
pub struct IncomingRequestsQuery {
    pub business_id: Option<Uuid>,
    pub status: Option<String>,
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct AnalyticsQuery {
    pub business_id: Option<Uuid>,
}

/// Defense-in-depth: external agents presenting an `agl_live_` API key cannot invoke
/// business-owner endpoints or impersonate business owners.
fn reject_agent_key_on_owner_endpoint(headers: &HeaderMap) -> Result<(), AppError> {
    if agent_auth::extract_api_key(headers).is_some() {
        return Err(AppError::Forbidden(
            "External agents cannot access business-owner endpoints".to_string(),
        ));
    }
    Ok(())
}

#[utoipa::path(
    get,
    path = "/api/capabilities/templates",
    responses(
        (status = 200, description = "Predefined safe capability templates", body = [CapabilityTemplateDto])
    ),
    tag = "Business Capabilities"
)]
pub async fn list_capability_templates() -> Json<Vec<CapabilityTemplateDto>> {
    let list = capabilities::list_templates()
        .into_iter()
        .map(|t| CapabilityTemplateDto {
            capability_type: t.capability_type.to_string(),
            default_name: t.default_name.to_string(),
            default_description: t.default_description.to_string(),
            default_required_fields: t
                .default_required_fields
                .iter()
                .map(|s| (*s).to_string())
                .collect(),
            default_optional_fields: t
                .default_optional_fields
                .iter()
                .map(|s| (*s).to_string())
                .collect(),
            allowed_fields: t.allowed_fields.iter().map(|s| (*s).to_string()).collect(),
        })
        .collect();
    Json(list)
}

#[utoipa::path(
    get,
    path = "/api/businesses/{business_id}/capabilities",
    params(("business_id" = Uuid, Path, description = "Business UUID")),
    responses(
        (status = 200, description = "All configured capabilities for this business", body = [BusinessCapabilityDto]),
        (status = 404, description = "Business not found")
    ),
    tag = "Business Capabilities"
)]
pub async fn list_owner_capabilities(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(business_id): Path<Uuid>,
) -> Result<Json<Vec<BusinessCapabilityDto>>, AppError> {
    reject_agent_key_on_owner_endpoint(&headers)?;
    let items = database::list_business_capabilities(&state.pool, business_id, false).await?;
    Ok(Json(items))
}

#[utoipa::path(
    post,
    path = "/api/businesses/{business_id}/capabilities",
    params(("business_id" = Uuid, Path, description = "Business UUID")),
    request_body = UpsertCapabilityRequest,
    responses(
        (status = 201, description = "Capability created or updated", body = BusinessCapabilityDto),
        (status = 400, description = "Unsupported capability type or invalid fields"),
        (status = 404, description = "Business not found")
    ),
    tag = "Business Capabilities"
)]
pub async fn upsert_owner_capability(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(business_id): Path<Uuid>,
    Json(payload): Json<UpsertCapabilityRequest>,
) -> Result<(StatusCode, Json<BusinessCapabilityDto>), AppError> {
    reject_agent_key_on_owner_endpoint(&headers)?;
    let cap = database::upsert_business_capability(&state.pool, business_id, &payload).await?;
    Ok((StatusCode::CREATED, Json(cap)))
}

#[utoipa::path(
    patch,
    path = "/api/businesses/{business_id}/capabilities/{capability_id}",
    params(
        ("business_id" = Uuid, Path, description = "Business UUID"),
        ("capability_id" = Uuid, Path, description = "Capability UUID")
    ),
    request_body = UpdateCapabilityRequest,
    responses(
        (status = 200, description = "Capability updated", body = BusinessCapabilityDto),
        (status = 400, description = "Invalid field configuration"),
        (status = 404, description = "Capability not found")
    ),
    tag = "Business Capabilities"
)]
pub async fn update_owner_capability(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((business_id, capability_id)): Path<(Uuid, Uuid)>,
    Json(payload): Json<UpdateCapabilityRequest>,
) -> Result<Json<BusinessCapabilityDto>, AppError> {
    reject_agent_key_on_owner_endpoint(&headers)?;
    let cap = database::update_business_capability(&state.pool, business_id, capability_id, &payload)
        .await?;
    Ok(Json(cap))
}

#[utoipa::path(
    get,
    path = "/api/interactions/requests",
    params(IncomingRequestsQuery),
    responses(
        (status = 200, description = "Paginated incoming agent requests", body = AgentRequestListResponse)
    ),
    tag = "Business Interactions"
)]
pub async fn list_incoming_requests(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<IncomingRequestsQuery>,
) -> Result<Json<AgentRequestListResponse>, AppError> {
    reject_agent_key_on_owner_endpoint(&headers)?;
    let res = database::list_incoming_requests(
        &state.pool,
        query.business_id,
        query.status.as_deref(),
        query.page,
        query.page_size,
    )
    .await?;
    Ok(Json(res))
}

#[utoipa::path(
    get,
    path = "/api/interactions/requests/{request_id}",
    params(("request_id" = Uuid, Path, description = "Agent Request UUID")),
    responses(
        (status = 200, description = "Full request details, responses, and event history", body = AgentRequestDetailDto),
        (status = 404, description = "Request not found")
    ),
    tag = "Business Interactions"
)]
pub async fn get_incoming_request_detail(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<Uuid>,
) -> Result<Json<AgentRequestDetailDto>, AppError> {
    reject_agent_key_on_owner_endpoint(&headers)?;
    let detail = database::get_incoming_request_detail(&state.pool, request_id).await?;
    Ok(Json(detail))
}

#[utoipa::path(
    post,
    path = "/api/interactions/requests/{request_id}/review",
    params(("request_id" = Uuid, Path, description = "Agent Request UUID")),
    request_body = UpdateRequestStatusBody,
    responses(
        (status = 200, description = "Request marked under review", body = AgentRequestDto),
        (status = 400, description = "Invalid status transition"),
        (status = 404, description = "Request not found")
    ),
    tag = "Business Interactions"
)]
pub async fn review_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<Uuid>,
    body: Option<Json<UpdateRequestStatusBody>>,
) -> Result<Json<AgentRequestDto>, AppError> {
    reject_agent_key_on_owner_endpoint(&headers)?;
    let reason = body.as_ref().and_then(|b| b.reason.as_deref());
    let updated = database::transition_request_status(
        &state.pool,
        request_id,
        "under_review",
        "business_owner",
        reason,
    )
    .await?;
    Ok(Json(updated))
}

#[utoipa::path(
    post,
    path = "/api/interactions/requests/{request_id}/accept",
    params(("request_id" = Uuid, Path, description = "Agent Request UUID")),
    request_body = UpdateRequestStatusBody,
    responses(
        (status = 200, description = "Request accepted", body = AgentRequestDto),
        (status = 400, description = "Invalid status transition"),
        (status = 404, description = "Request not found")
    ),
    tag = "Business Interactions"
)]
pub async fn accept_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<Uuid>,
    body: Option<Json<UpdateRequestStatusBody>>,
) -> Result<Json<AgentRequestDto>, AppError> {
    reject_agent_key_on_owner_endpoint(&headers)?;
    let reason = body.as_ref().and_then(|b| b.reason.as_deref());
    let updated = database::transition_request_status(
        &state.pool,
        request_id,
        "accepted",
        "business_owner",
        reason,
    )
    .await?;
    Ok(Json(updated))
}

#[utoipa::path(
    post,
    path = "/api/interactions/requests/{request_id}/reject",
    params(("request_id" = Uuid, Path, description = "Agent Request UUID")),
    request_body = UpdateRequestStatusBody,
    responses(
        (status = 200, description = "Request rejected", body = AgentRequestDto),
        (status = 400, description = "Invalid status transition"),
        (status = 404, description = "Request not found")
    ),
    tag = "Business Interactions"
)]
pub async fn reject_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<Uuid>,
    body: Option<Json<UpdateRequestStatusBody>>,
) -> Result<Json<AgentRequestDto>, AppError> {
    reject_agent_key_on_owner_endpoint(&headers)?;
    let reason = body.as_ref().and_then(|b| b.reason.as_deref());
    let updated = database::transition_request_status(
        &state.pool,
        request_id,
        "rejected",
        "business_owner",
        reason,
    )
    .await?;
    Ok(Json(updated))
}

#[utoipa::path(
    post,
    path = "/api/interactions/requests/{request_id}/close",
    params(("request_id" = Uuid, Path, description = "Agent Request UUID")),
    request_body = UpdateRequestStatusBody,
    responses(
        (status = 200, description = "Request closed", body = AgentRequestDto),
        (status = 400, description = "Invalid status transition"),
        (status = 404, description = "Request not found")
    ),
    tag = "Business Interactions"
)]
pub async fn close_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<Uuid>,
    body: Option<Json<UpdateRequestStatusBody>>,
) -> Result<Json<AgentRequestDto>, AppError> {
    reject_agent_key_on_owner_endpoint(&headers)?;
    let reason = body.as_ref().and_then(|b| b.reason.as_deref());
    let updated = database::transition_request_status(
        &state.pool,
        request_id,
        "closed",
        "business_owner",
        reason,
    )
    .await?;
    Ok(Json(updated))
}

#[utoipa::path(
    post,
    path = "/api/interactions/requests/{request_id}/responses",
    params(("request_id" = Uuid, Path, description = "Agent Request UUID")),
    request_body = CreateBusinessResponseRequest,
    responses(
        (status = 201, description = "Business response created", body = AgentResponseDto),
        (status = 400, description = "Empty response or invalid request state"),
        (status = 404, description = "Request not found")
    ),
    tag = "Business Interactions"
)]
pub async fn create_response(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<Uuid>,
    Json(payload): Json<CreateBusinessResponseRequest>,
) -> Result<(StatusCode, Json<AgentResponseDto>), AppError> {
    reject_agent_key_on_owner_endpoint(&headers)?;
    let actor = payload
        .responding_user_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("business_owner");
    let resp =
        database::create_business_response(&state.pool, request_id, &payload.content, actor)
            .await?;
    Ok((StatusCode::CREATED, Json(resp)))
}

#[utoipa::path(
    get,
    path = "/api/interactions/analytics",
    params(AnalyticsQuery),
    responses(
        (status = 200, description = "Interaction analytics summary", body = InteractionAnalyticsDto)
    ),
    tag = "Business Interactions"
)]
pub async fn get_analytics(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AnalyticsQuery>,
) -> Result<Json<InteractionAnalyticsDto>, AppError> {
    reject_agent_key_on_owner_endpoint(&headers)?;
    let stats = database::get_interaction_analytics(&state.pool, query.business_id).await?;
    Ok(Json(stats))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_external_agent_keys_on_owner_endpoints() {
        let mut headers = HeaderMap::new();
        assert!(reject_agent_key_on_owner_endpoint(&headers).is_ok());

        headers.insert("x-agent-key", "agl_live_fakekey".parse().unwrap());
        let err = reject_agent_key_on_owner_endpoint(&headers).unwrap_err();
        assert!(matches!(err, AppError::Forbidden(_)));
    }
}
