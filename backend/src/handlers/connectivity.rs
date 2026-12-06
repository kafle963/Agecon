use axum::{extract::State, Json};
use serde::Serialize;

use crate::{
    database,
    errors::AppError,
    handlers::AppState,
    schemas::AgentActivityLogDto,
};

#[derive(Debug, Serialize)]
pub struct McpToolInfo {
    pub name: &'static str,
    pub description: &'static str,
    pub read_only: bool,
}

#[derive(Debug, Serialize)]
pub struct ConnectivityOverviewDto {
    pub agent_api_status: &'static str,
    pub mcp_transport: &'static str,
    pub mcp_command: &'static str,
    pub mcp_tools: Vec<McpToolInfo>,
    pub total_approved_businesses: i64,
    pub total_discoverable_businesses: i64,
    pub recent_activity: Vec<AgentActivityLogDto>,
}

pub async fn get_connectivity_overview(
    State(state): State<AppState>,
) -> Result<Json<ConnectivityOverviewDto>, AppError> {
    let (total_approved,): (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM businesses WHERE is_approved = TRUE")
            .fetch_one(&state.pool)
            .await?;

    let (total_discoverable,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM businesses WHERE is_approved = TRUE AND is_publicly_discoverable = TRUE",
    )
    .fetch_one(&state.pool)
    .await?;

    let recent_activity = database::list_agent_activity(&state.pool, 15).await?;

    Ok(Json(ConnectivityOverviewDto {
        agent_api_status: "operational",
        mcp_transport: "stdio (rmcp 3.12)",
        mcp_command: "cargo run --bin Agecon_mcp",
        mcp_tools: vec![
            McpToolInfo {
                name: "get_business_info",
                description: "Retrieve approved business profile metadata, contact, hours, and social links.",
                read_only: true,
            },
            McpToolInfo {
                name: "get_business_services",
                description: "Retrieve approved services offered by a business.",
                read_only: true,
            },
            McpToolInfo {
                name: "get_business_pricing",
                description: "Retrieve publicly approved pricing items.",
                read_only: true,
            },
            McpToolInfo {
                name: "get_business_portfolio",
                description: "Retrieve approved portfolio entries.",
                read_only: true,
            },
            McpToolInfo {
                name: "get_business_faqs",
                description: "Retrieve approved FAQs.",
                read_only: true,
            },
            McpToolInfo {
                name: "search_businesses",
                description: "Search publicly discoverable, approved businesses by query, industry, or service.",
                read_only: true,
            },
            McpToolInfo {
                name: "list_business_capabilities",
                description: "List enabled and owner-approved interaction capabilities for a business.",
                read_only: true,
            },
            McpToolInfo {
                name: "submit_business_request",
                description: "Submit a structured interaction request to an authorized business.",
                read_only: false,
            },
            McpToolInfo {
                name: "get_request_status",
                description: "Retrieve the current status and details of an agent's submitted request.",
                read_only: true,
            },
            McpToolInfo {
                name: "get_request_responses",
                description: "Retrieve business owner responses for an agent's submitted request.",
                read_only: true,
            },
        ],
        total_approved_businesses: total_approved,
        total_discoverable_businesses: total_discoverable,
        recent_activity,
    }))
}

pub async fn get_connectivity_activity(
    State(state): State<AppState>,
) -> Result<Json<Vec<AgentActivityLogDto>>, AppError> {
    let logs = database::list_agent_activity(&state.pool, 100).await?;
    Ok(Json(logs))
}
