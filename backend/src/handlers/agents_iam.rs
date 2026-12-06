use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;

use crate::{
    database,
    errors::AppError,
    handlers::AppState,
    schemas::{
        AgentUsageDto, BusinessPermissionDto, RegisterAgentRequest, RegisterAgentResponse,
        RegisteredAgentDto, RotateKeyResponse, UpdatePermissionRequest,
    },
};

#[utoipa::path(
    post,
    path = "/api/agents",
    request_body = RegisterAgentRequest,
    responses(
        (status = 201, description = "Agent registered with one-time API key", body = RegisterAgentResponse),
        (status = 400, description = "Invalid agent registration fields")
    ),
    tag = "Agent IAM"
)]
pub async fn register_agent(
    State(state): State<AppState>,
    Json(payload): Json<RegisterAgentRequest>,
) -> Result<(StatusCode, Json<RegisterAgentResponse>), AppError> {
    if payload.name.trim().is_empty() {
        return Err(AppError::BadRequest("Agent name cannot be empty".to_string()));
    }
    if payload.developer_name.trim().is_empty() {
        return Err(AppError::BadRequest("Developer name cannot be empty".to_string()));
    }
    if !payload.developer_email.contains('@') {
        return Err(AppError::BadRequest("Valid developer email is required".to_string()));
    }

    let created = database::register_agent(&state.pool, &payload).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

#[utoipa::path(
    get,
    path = "/api/agents",
    responses(
        (status = 200, description = "List of registered external agents", body = [RegisteredAgentDto])
    ),
    tag = "Agent IAM"
)]
pub async fn list_agents(
    State(state): State<AppState>,
) -> Result<Json<Vec<RegisteredAgentDto>>, AppError> {
    let items = database::list_registered_agents(&state.pool).await?;
    Ok(Json(items))
}

#[utoipa::path(
    get,
    path = "/api/agents/{agent_id}",
    params(("agent_id" = Uuid, Path, description = "Registered Agent UUID")),
    responses(
        (status = 200, description = "Registered agent details", body = RegisteredAgentDto),
        (status = 404, description = "Agent not found")
    ),
    tag = "Agent IAM"
)]
pub async fn get_agent(
    State(state): State<AppState>,
    Path(agent_id): Path<Uuid>,
) -> Result<Json<RegisteredAgentDto>, AppError> {
    let agent = database::get_registered_agent(&state.pool, agent_id).await?;
    Ok(Json(agent))
}

#[utoipa::path(
    get,
    path = "/api/agents/{agent_id}/usage",
    params(("agent_id" = Uuid, Path, description = "Registered Agent UUID")),
    responses(
        (status = 200, description = "Agent usage statistics and permitted businesses", body = AgentUsageDto),
        (status = 404, description = "Agent not found")
    ),
    tag = "Agent IAM"
)]
pub async fn get_agent_usage(
    State(state): State<AppState>,
    Path(agent_id): Path<Uuid>,
) -> Result<Json<AgentUsageDto>, AppError> {
    let usage = database::get_agent_usage(&state.pool, agent_id).await?;
    Ok(Json(usage))
}

#[utoipa::path(
    post,
    path = "/api/agents/{agent_id}/rotate-key",
    params(("agent_id" = Uuid, Path, description = "Registered Agent UUID")),
    responses(
        (status = 200, description = "New one-time API key generated; previous keys revoked", body = RotateKeyResponse),
        (status = 400, description = "Agent is revoked"),
        (status = 404, description = "Agent not found")
    ),
    tag = "Agent IAM"
)]
pub async fn rotate_agent_key(
    State(state): State<AppState>,
    Path(agent_id): Path<Uuid>,
) -> Result<Json<RotateKeyResponse>, AppError> {
    let rotated = database::rotate_agent_key(&state.pool, agent_id).await?;
    Ok(Json(rotated))
}

#[utoipa::path(
    post,
    path = "/api/agents/{agent_id}/revoke",
    params(("agent_id" = Uuid, Path, description = "Registered Agent UUID")),
    responses(
        (status = 200, description = "Agent and all active keys revoked", body = RegisteredAgentDto),
        (status = 404, description = "Agent not found")
    ),
    tag = "Agent IAM"
)]
pub async fn revoke_agent(
    State(state): State<AppState>,
    Path(agent_id): Path<Uuid>,
) -> Result<Json<RegisteredAgentDto>, AppError> {
    let revoked = database::revoke_agent(&state.pool, agent_id).await?;
    Ok(Json(revoked))
}

#[utoipa::path(
    get,
    path = "/api/businesses/{business_id}/permissions",
    params(("business_id" = Uuid, Path, description = "Business UUID")),
    responses(
        (status = 200, description = "Agent access permissions for this business", body = [BusinessPermissionDto]),
        (status = 404, description = "Business not found")
    ),
    tag = "Agent IAM"
)]
pub async fn list_business_permissions(
    State(state): State<AppState>,
    Path(business_id): Path<Uuid>,
) -> Result<Json<Vec<BusinessPermissionDto>>, AppError> {
    let perms = database::list_business_permissions(&state.pool, business_id).await?;
    Ok(Json(perms))
}

#[utoipa::path(
    put,
    path = "/api/businesses/{business_id}/permissions/{agent_id}",
    params(
        ("business_id" = Uuid, Path, description = "Business UUID"),
        ("agent_id" = Uuid, Path, description = "Agent UUID")
    ),
    request_body = UpdatePermissionRequest,
    responses(
        (status = 200, description = "Updated business-agent permission", body = BusinessPermissionDto),
        (status = 404, description = "Business or agent not found")
    ),
    tag = "Agent IAM"
)]
pub async fn update_business_permission(
    State(state): State<AppState>,
    Path((business_id, agent_id)): Path<(Uuid, Uuid)>,
    Json(payload): Json<UpdatePermissionRequest>,
) -> Result<Json<BusinessPermissionDto>, AppError> {
    let updated = database::set_business_agent_permission(
        &state.pool,
        business_id,
        agent_id,
        payload.is_allowed,
    )
    .await?;
    Ok(Json(updated))
}
