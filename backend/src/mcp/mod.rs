use rmcp::{
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{
        CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerConfig,
    },
    schemars, tool, tool_handler, tool_router,
    transport::stdio,
    ErrorData as McpError, ServerHandler, ServiceExt,
};
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    database,
    errors::AppError,
    handlers::agent_api::extract_public_pricing,
    models::RegisteredAgent,
    schemas::{
        AgentBusinessDetailDto, AgentCapabilitiesListResponse, AgentFaqsResponse,
        AgentPortfolioResponse, AgentPricingResponse, AgentServicesResponse, PublicContactDto,
    },
    services::{
        agent_auth::{self, PerAgentRateLimiter},
        capabilities,
        rate_limiter::RateLimiter,
    },
};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct BusinessIdParam {
    /// UUID of the approved business profile
    pub business_id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SearchBusinessesParam {
    /// Optional text query matching business name, description, or industry
    pub query: Option<String>,
    /// Optional industry filter
    pub industry: Option<String>,
    /// Optional service name or description filter
    pub service: Option<String>,
    /// Page number (1-indexed, default 1)
    pub page: Option<i64>,
    /// Results per page (1..=50, default 20)
    pub page_size: Option<i64>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ListCapabilitiesParam {
    /// UUID of the target business
    pub business_id: String,
    /// Registered Agent API key (agl_live_...)
    pub agent_api_key: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SubmitBusinessRequestParam {
    /// UUID of the target business
    pub business_id: String,
    /// UUID of the enabled business capability
    pub capability_id: String,
    /// Structured JSON payload matching the capability's required and optional fields
    pub payload: serde_json::Value,
    /// Registered Agent API key (agl_live_...)
    pub agent_api_key: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct RequestStatusParam {
    /// UUID of the submitted agent request
    pub request_id: String,
    /// Registered Agent API key (agl_live_...)
    pub agent_api_key: String,
}

/// MCP Server for Agecon (V2 read-only tools + V4 interaction tools).
/// Reuses the existing PostgreSQL database layer and V3/V4 authorization rules.
#[derive(Clone)]
pub struct AgeconMcpServer {
    pool: Option<PgPool>,
    rate_limiter: RateLimiter,
    per_agent_rate_limiter: PerAgentRateLimiter,
    tool_router: ToolRouter<Self>,
}

impl AgeconMcpServer {
    pub fn new(pool: PgPool, rate_limiter: RateLimiter) -> Self {
        Self {
            pool: Some(pool),
            rate_limiter,
            per_agent_rate_limiter: PerAgentRateLimiter::new(),
            tool_router: Self::tool_router(),
        }
    }

    /// Creates an offline instance (used in unit/protocol tests without a live Postgres DB).
    pub fn new_without_db(rate_limiter: RateLimiter) -> Self {
        Self {
            pool: None,
            rate_limiter,
            per_agent_rate_limiter: PerAgentRateLimiter::new(),
            tool_router: Self::tool_router(),
        }
    }

    fn require_pool(&self) -> Result<&PgPool, McpError> {
        self.pool.as_ref().ok_or_else(|| {
            McpError::internal_error("Database pool is not initialized", None)
        })
    }

    fn parse_uuid(raw: &str) -> Result<Uuid, McpError> {
        Self::parse_named_uuid("business_id", raw)
    }

    fn parse_named_uuid(label: &str, raw: &str) -> Result<Uuid, McpError> {
        Uuid::parse_str(raw.trim()).map_err(|_| {
            McpError::invalid_params(format!("Invalid {label} UUID: '{raw}'"), None)
        })
    }

    async fn authenticate_agent(
        &self,
        pool: &PgPool,
        raw_key: &str,
    ) -> Result<RegisteredAgent, McpError> {
        let trimmed = raw_key.trim();
        if trimmed.is_empty() {
            return Err(McpError::invalid_params(
                "agent_api_key is required for this tool",
                None,
            ));
        }
        let agent = database::authenticate_agent_by_key(pool, trimmed)
            .await
            .map_err(Self::map_app_err)?;
        self.per_agent_rate_limiter
            .check(agent.id, agent.rate_limit_per_minute)
            .await
            .map_err(Self::map_app_err)?;
        let key_hash = agent_auth::hash_api_key(trimmed);
        database::increment_agent_usage(pool, agent.id, &key_hash).await;
        Ok(agent)
    }

    async fn verify_business_access(
        pool: &PgPool,
        agent_id: Uuid,
        business_id: Uuid,
    ) -> Result<String, AppError> {
        let profile = database::get_business_detail(pool, business_id).await?;
        if !profile.is_approved {
            return Err(AppError::Forbidden(
                "Business profile is not approved for agent interactions".to_string(),
            ));
        }
        if !profile.is_publicly_discoverable {
            let allowed =
                database::is_agent_permitted_for_business(pool, business_id, agent_id).await?;
            if !allowed {
                return Err(AppError::Forbidden(
                    "Agent is not permitted to interact with this business".to_string(),
                ));
            }
        }
        Ok(profile.name)
    }

    fn map_app_err(err: AppError) -> McpError {
        match err {
            AppError::NotFound(msg) => McpError::resource_not_found(msg, None),
            AppError::Unauthorized(msg) => McpError::invalid_request(msg, None),
            AppError::Forbidden(msg) | AppError::UnsafeUrl(msg) => {
                McpError::invalid_request(msg, None)
            }
            AppError::BadRequest(msg)
            | AppError::InvalidUrl(msg)
            | AppError::Conflict(msg)
            | AppError::PayloadTooLarge(msg) => McpError::invalid_params(msg, None),
            AppError::RateLimited => McpError::invalid_request(
                "Rate limit exceeded. Please wait before retrying.",
                None,
            ),
            other => McpError::internal_error(other.to_string(), None),
        }
    }

    fn json_result<T: serde::Serialize>(value: &T) -> Result<CallToolResult, McpError> {
        let json = serde_json::to_string_pretty(value)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        Ok(CallToolResult::success(vec![ContentBlock::text(json)]))
    }
}

#[tool_router]
impl AgeconMcpServer {
    #[tool(
        description = "Retrieve the approved business profile (name, website, description, industry, location, contact, hours, social links).",
        annotations(read_only_hint = true)
    )]
    async fn get_business_info(
        &self,
        Parameters(params): Parameters<BusinessIdParam>,
    ) -> Result<CallToolResult, McpError> {
        let id = Self::parse_uuid(&params.business_id)?;
        self.rate_limiter.check().await.map_err(Self::map_app_err)?;
        let pool = self.require_pool()?;

        match database::get_approved_agent_business(pool, id).await {
            Ok(p) => {
                database::record_agent_activity(pool, Some(id), "mcp", "get_business_info", "success", 200).await;
                let dto = AgentBusinessDetailDto {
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
                };
                Self::json_result(&dto)
            }
            Err(err) => {
                database::record_agent_activity(pool, Some(id), "mcp", "get_business_info", "rejected", 403).await;
                Err(Self::map_app_err(err))
            }
        }
    }

    #[tool(
        description = "Retrieve the approved services offered by a business.",
        annotations(read_only_hint = true)
    )]
    async fn get_business_services(
        &self,
        Parameters(params): Parameters<BusinessIdParam>,
    ) -> Result<CallToolResult, McpError> {
        let id = Self::parse_uuid(&params.business_id)?;
        self.rate_limiter.check().await.map_err(Self::map_app_err)?;
        let pool = self.require_pool()?;

        match database::get_approved_agent_business(pool, id).await {
            Ok(p) => {
                database::record_agent_activity(pool, Some(id), "mcp", "get_business_services", "success", 200).await;
                let dto = AgentServicesResponse {
                    business_id: p.id,
                    business_name: p.name,
                    services: p.services,
                };
                Self::json_result(&dto)
            }
            Err(err) => {
                database::record_agent_activity(pool, Some(id), "mcp", "get_business_services", "rejected", 403).await;
                Err(Self::map_app_err(err))
            }
        }
    }

    #[tool(
        description = "Retrieve publicly approved pricing for a business's services.",
        annotations(read_only_hint = true)
    )]
    async fn get_business_pricing(
        &self,
        Parameters(params): Parameters<BusinessIdParam>,
    ) -> Result<CallToolResult, McpError> {
        let id = Self::parse_uuid(&params.business_id)?;
        self.rate_limiter.check().await.map_err(Self::map_app_err)?;
        let pool = self.require_pool()?;

        match database::get_approved_agent_business(pool, id).await {
            Ok(p) => {
                database::record_agent_activity(pool, Some(id), "mcp", "get_business_pricing", "success", 200).await;
                let dto = AgentPricingResponse {
                    business_id: p.id,
                    business_name: p.name,
                    pricing_items: extract_public_pricing(&p.services),
                };
                Self::json_result(&dto)
            }
            Err(err) => {
                database::record_agent_activity(pool, Some(id), "mcp", "get_business_pricing", "rejected", 403).await;
                Err(Self::map_app_err(err))
            }
        }
    }

    #[tool(
        description = "Retrieve approved portfolio items for a business.",
        annotations(read_only_hint = true)
    )]
    async fn get_business_portfolio(
        &self,
        Parameters(params): Parameters<BusinessIdParam>,
    ) -> Result<CallToolResult, McpError> {
        let id = Self::parse_uuid(&params.business_id)?;
        self.rate_limiter.check().await.map_err(Self::map_app_err)?;
        let pool = self.require_pool()?;

        match database::get_approved_agent_business(pool, id).await {
            Ok(p) => {
                database::record_agent_activity(pool, Some(id), "mcp", "get_business_portfolio", "success", 200).await;
                let dto = AgentPortfolioResponse {
                    business_id: p.id,
                    business_name: p.name,
                    portfolio_items: p.portfolio_items,
                };
                Self::json_result(&dto)
            }
            Err(err) => {
                database::record_agent_activity(pool, Some(id), "mcp", "get_business_portfolio", "rejected", 403).await;
                Err(Self::map_app_err(err))
            }
        }
    }

    #[tool(
        description = "Retrieve approved frequently asked questions (FAQs) for a business.",
        annotations(read_only_hint = true)
    )]
    async fn get_business_faqs(
        &self,
        Parameters(params): Parameters<BusinessIdParam>,
    ) -> Result<CallToolResult, McpError> {
        let id = Self::parse_uuid(&params.business_id)?;
        self.rate_limiter.check().await.map_err(Self::map_app_err)?;
        let pool = self.require_pool()?;

        match database::get_approved_agent_business(pool, id).await {
            Ok(p) => {
                database::record_agent_activity(pool, Some(id), "mcp", "get_business_faqs", "success", 200).await;
                let dto = AgentFaqsResponse {
                    business_id: p.id,
                    business_name: p.name,
                    faqs: p.faqs,
                };
                Self::json_result(&dto)
            }
            Err(err) => {
                database::record_agent_activity(pool, Some(id), "mcp", "get_business_faqs", "rejected", 403).await;
                Err(Self::map_app_err(err))
            }
        }
    }

    #[tool(
        description = "Search publicly discoverable, approved Agecon businesses by query, industry, or service.",
        annotations(read_only_hint = true)
    )]
    async fn search_businesses(
        &self,
        Parameters(params): Parameters<SearchBusinessesParam>,
    ) -> Result<CallToolResult, McpError> {
        self.rate_limiter.check().await.map_err(Self::map_app_err)?;
        let pool = self.require_pool()?;

        let res = database::list_public_agent_businesses(
            pool,
            params.page,
            params.page_size,
            params.query.as_deref(),
            params.industry.as_deref(),
            params.service.as_deref(),
        )
        .await
        .map_err(Self::map_app_err)?;

        database::record_agent_activity(pool, None, "mcp", "search_businesses", "success", 200).await;
        Self::json_result(&res)
    }

    #[tool(
        description = "List enabled and owner-approved interaction capabilities for a business (requires agent_api_key).",
        annotations(read_only_hint = true)
    )]
    async fn list_business_capabilities(
        &self,
        Parameters(params): Parameters<ListCapabilitiesParam>,
    ) -> Result<CallToolResult, McpError> {
        let business_id = Self::parse_named_uuid("business_id", &params.business_id)?;
        let pool = self.require_pool()?;
        let agent = self.authenticate_agent(pool, &params.agent_api_key).await?;

        let business_name = match Self::verify_business_access(pool, agent.id, business_id).await {
            Ok(name) => name,
            Err(err) => {
                database::record_agent_activity_with_agent(
                    pool,
                    Some(business_id),
                    Some(agent.id),
                    "mcp",
                    "list_business_capabilities",
                    "rejected",
                    403,
                )
                .await;
                return Err(Self::map_app_err(err));
            }
        };

        let caps = database::list_business_capabilities(pool, business_id, true)
            .await
            .map_err(Self::map_app_err)?;

        database::record_agent_activity_with_agent(
            pool,
            Some(business_id),
            Some(agent.id),
            "mcp",
            "list_business_capabilities",
            "success",
            200,
        )
        .await;

        Self::json_result(&AgentCapabilitiesListResponse {
            business_id,
            business_name,
            capabilities: caps,
        })
    }

    #[tool(
        description = "Submit a structured interaction request (enquiry, quotation, question, appointment, or info request) to an authorized business."
    )]
    async fn submit_business_request(
        &self,
        Parameters(params): Parameters<SubmitBusinessRequestParam>,
    ) -> Result<CallToolResult, McpError> {
        let business_id = Self::parse_named_uuid("business_id", &params.business_id)?;
        let capability_id = Self::parse_named_uuid("capability_id", &params.capability_id)?;
        let pool = self.require_pool()?;
        let agent = self.authenticate_agent(pool, &params.agent_api_key).await?;

        if let Err(err) = Self::verify_business_access(pool, agent.id, business_id).await {
            database::record_agent_activity_with_agent(
                pool,
                Some(business_id),
                Some(agent.id),
                "mcp",
                "submit_business_request",
                "rejected",
                403,
            )
            .await;
            return Err(Self::map_app_err(err));
        }

        let cap = database::get_business_capability(pool, business_id, capability_id)
            .await
            .map_err(Self::map_app_err)?;

        if !cap.is_enabled || !cap.owner_approved {
            database::record_agent_activity_with_agent(
                pool,
                Some(business_id),
                Some(agent.id),
                "mcp",
                "submit_business_request",
                "rejected",
                403,
            )
            .await;
            return Err(McpError::invalid_request(
                "Requested capability is currently disabled or awaiting owner approval",
                None,
            ));
        }

        let (sanitized_payload, payload_hash) = capabilities::validate_and_sanitize_payload(
            &cap.required_fields,
            &cap.optional_fields,
            &params.payload,
        )
        .map_err(Self::map_app_err)?;

        let created = database::submit_agent_request(
            pool,
            agent.id,
            business_id,
            cap.id,
            &cap.capability_type,
            sanitized_payload,
            &payload_hash,
        )
        .await
        .map_err(Self::map_app_err)?;

        database::record_agent_activity_with_agent(
            pool,
            Some(business_id),
            Some(agent.id),
            "mcp",
            "submit_business_request",
            "success",
            201,
        )
        .await;

        Self::json_result(&created)
    }

    #[tool(
        description = "Retrieve the current status and details of an agent's own submitted request.",
        annotations(read_only_hint = true)
    )]
    async fn get_request_status(
        &self,
        Parameters(params): Parameters<RequestStatusParam>,
    ) -> Result<CallToolResult, McpError> {
        let request_id = Self::parse_named_uuid("request_id", &params.request_id)?;
        let pool = self.require_pool()?;
        let agent = self.authenticate_agent(pool, &params.agent_api_key).await?;

        let dto = database::get_agent_request_for_agent(pool, agent.id, request_id)
            .await
            .map_err(Self::map_app_err)?;

        database::record_agent_activity_with_agent(
            pool,
            Some(dto.business_id),
            Some(agent.id),
            "mcp",
            "get_request_status",
            "success",
            200,
        )
        .await;

        Self::json_result(&dto)
    }

    #[tool(
        description = "Retrieve business owner responses for an agent's own submitted request.",
        annotations(read_only_hint = true)
    )]
    async fn get_request_responses(
        &self,
        Parameters(params): Parameters<RequestStatusParam>,
    ) -> Result<CallToolResult, McpError> {
        let request_id = Self::parse_named_uuid("request_id", &params.request_id)?;
        let pool = self.require_pool()?;
        let agent = self.authenticate_agent(pool, &params.agent_api_key).await?;

        let dto = database::get_agent_request_responses_for_agent(pool, agent.id, request_id)
            .await
            .map_err(Self::map_app_err)?;

        database::record_agent_activity_with_agent(
            pool,
            None,
            Some(agent.id),
            "mcp",
            "get_request_responses",
            "success",
            200,
        )
        .await;

        Self::json_result(&dto)
    }
}

#[tool_handler]
impl ServerHandler for AgeconMcpServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("Agecon-mcp", "0.4.0"))
            .with_instructions(
                "MCP server for retrieving approved Agecon business profiles and executing permission-controlled business interactions.",
            )
    }
}

/// Runs the Agecon MCP server over standard input/output (stdio) transport.
/// Additional transports (such as Streamable HTTP) can reuse `AgeconMcpServer` directly.
pub async fn run_stdio_server(pool: PgPool, rate_limiter: RateLimiter) -> anyhow::Result<()> {
    let server = AgeconMcpServer::new(pool, rate_limiter);
    let running = server.serve(stdio()).await?;
    running.waiting().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rmcp::model::CallToolRequestParams;

    #[tokio::test]
    async fn mcp_client_lists_all_six_tools_and_validates_invalid_uuid() {
        let (server_io, client_io) = tokio::io::duplex(8192);
        let server = AgeconMcpServer::new_without_db(RateLimiter::new(60, 60));

        let server_task = tokio::spawn(async move {
            let running = server.serve(server_io).await.unwrap();
            let _ = running.waiting().await;
        });

        let client = ().serve(client_io).await.unwrap();
        let tools = client.list_all_tools().await.unwrap();
        let names: Vec<String> = tools.into_iter().map(|t| t.name.to_string()).collect();

        assert!(names.contains(&"get_business_info".to_string()));
        assert!(names.contains(&"get_business_services".to_string()));
        assert!(names.contains(&"get_business_pricing".to_string()));
        assert!(names.contains(&"get_business_portfolio".to_string()));
        assert!(names.contains(&"get_business_faqs".to_string()));
        assert!(names.contains(&"search_businesses".to_string()));
        assert!(names.contains(&"list_business_capabilities".to_string()));
        assert!(names.contains(&"submit_business_request".to_string()));
        assert!(names.contains(&"get_request_status".to_string()));
        assert!(names.contains(&"get_request_responses".to_string()));
        assert_eq!(names.len(), 10);

        // Calling get_business_info with a malformed UUID must return an MCP invalid_params error
        let mut args = serde_json::Map::new();
        args.insert("business_id".into(), serde_json::json!("not-a-valid-uuid"));
        let err = client
            .call_tool(CallToolRequestParams::new("get_business_info").with_arguments(args))
            .await;
        assert!(err.is_err());

        // Calling submit_business_request with a malformed UUID must return an MCP invalid_params error
        let mut req_args = serde_json::Map::new();
        req_args.insert("business_id".into(), serde_json::json!("bad-uuid"));
        req_args.insert("capability_id".into(), serde_json::json!("bad-uuid"));
        req_args.insert("payload".into(), serde_json::json!({}));
        req_args.insert("agent_api_key".into(), serde_json::json!("agl_live_test"));
        let req_err = client
            .call_tool(
                CallToolRequestParams::new("submit_business_request").with_arguments(req_args),
            )
            .await;
        assert!(req_err.is_err());

        drop(client);
        server_task.abort();
    }
}
