use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Database row for the `businesses` table.
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct Business {
    pub id: Uuid,
    pub name: String,
    pub website_url: String,
    pub description: Option<String>,
    pub industry: Option<String>,
    pub location: Option<String>,
    pub contact_email: Option<String>,
    pub phone: Option<String>,
    pub business_hours: sqlx::types::Json<Vec<String>>,
    pub social_links: sqlx::types::Json<Vec<String>>,
    pub is_approved: bool,
    pub is_publicly_discoverable: bool,
    pub public_slug: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Database row for the `websites` table.
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct Website {
    pub id: Uuid,
    pub business_id: Uuid,
    pub url: String,
    pub domain: String,
    pub last_scanned_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

/// Database row for `business_services`.
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct BusinessService {
    pub id: Uuid,
    pub business_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub pricing: Option<String>,
    pub source_url: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Database row for `portfolio_items`.
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct PortfolioItem {
    pub id: Uuid,
    pub business_id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub url: Option<String>,
    pub source_url: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Database row for `business_faqs`.
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct BusinessFAQ {
    pub id: Uuid,
    pub business_id: Uuid,
    pub question: String,
    pub answer: String,
    pub source_url: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Database row for `scan_jobs`.
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct ScanJob {
    pub id: Uuid,
    pub website_id: Option<Uuid>,
    pub business_id: Option<Uuid>,
    pub target_url: String,
    pub status: String,
    pub pages_scanned: i32,
    pub llm_used: bool,
    pub warning_message: Option<String>,
    pub error_message: Option<String>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

/// Database row for `extracted_sources`.
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct ExtractedSource {
    pub id: Uuid,
    pub scan_job_id: Uuid,
    pub business_id: Option<Uuid>,
    pub field_name: String,
    pub source_url: String,
    pub excerpt: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Database row for `agent_activity_logs`.
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct AgentActivityLog {
    pub id: Uuid,
    pub business_id: Option<Uuid>,
    pub agent_id: Option<Uuid>,
    pub interface_type: String,
    pub endpoint_or_tool: String,
    pub outcome: String,
    pub status_code: i32,
    pub created_at: DateTime<Utc>,
}

/// Database row for `registered_agents`.
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct RegisteredAgent {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub developer_name: String,
    pub developer_email: String,
    pub status: String,
    pub rate_limit_per_minute: i32,
    pub request_count: i64,
    pub last_used_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Database row for `agent_api_keys`. Note: `key_hash` is NEVER exposed in API DTOs.
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct AgentApiKey {
    pub id: Uuid,
    pub agent_id: Uuid,
    pub key_prefix: String,
    pub key_hash: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub last_used_at: Option<DateTime<Utc>>,
}

/// Database row for `business_agent_permissions`.
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct BusinessAgentPermission {
    pub id: Uuid,
    pub business_id: Uuid,
    pub agent_id: Uuid,
    pub is_allowed: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Database row for `business_capabilities`.
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct BusinessCapability {
    pub id: Uuid,
    pub business_id: Uuid,
    pub capability_type: String,
    pub name: String,
    pub description: String,
    pub input_schema: sqlx::types::Json<serde_json::Value>,
    pub required_fields: sqlx::types::Json<Vec<String>>,
    pub optional_fields: sqlx::types::Json<Vec<String>>,
    pub is_enabled: bool,
    pub owner_approved: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Database row for `agent_requests`.
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct AgentRequestRow {
    pub id: Uuid,
    pub agent_id: Uuid,
    pub business_id: Uuid,
    pub capability_id: Uuid,
    pub request_type: String,
    pub payload: sqlx::types::Json<serde_json::Value>,
    pub payload_hash: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Database row for `agent_responses`.
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct AgentResponseRow {
    pub id: Uuid,
    pub request_id: Uuid,
    pub business_id: Uuid,
    pub content: String,
    pub responding_user_id: String,
    pub created_at: DateTime<Utc>,
}

/// Database row for `agent_request_events`.
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct AgentRequestEventRow {
    pub id: Uuid,
    pub request_id: Uuid,
    pub actor_type: String,
    pub actor_id: String,
    pub event_type: String,
    pub metadata: sqlx::types::Json<serde_json::Value>,
    pub created_at: DateTime<Utc>,
}
