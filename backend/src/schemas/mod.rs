use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateScanRequest {
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateBusinessRequest {
    pub name: String,
    pub website_url: String,
    pub description: Option<String>,
    pub industry: Option<String>,
    pub location: Option<String>,
    pub contact_email: Option<String>,
    pub is_approved: Option<bool>,
    pub is_publicly_discoverable: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ScanJobResponse {
    pub id: Uuid,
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

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ServiceDto {
    pub id: Option<Uuid>,
    pub name: String,
    pub description: Option<String>,
    pub pricing: Option<String>,
    pub source_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PortfolioItemDto {
    pub id: Option<Uuid>,
    pub title: String,
    pub description: Option<String>,
    pub url: Option<String>,
    pub source_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct FaqDto {
    pub id: Option<Uuid>,
    pub question: String,
    pub answer: String,
    pub source_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ExtractedSourceDto {
    pub field_name: String,
    pub source_url: String,
    pub excerpt: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BusinessSummaryDto {
    pub id: Uuid,
    pub name: String,
    pub website_url: String,
    pub industry: Option<String>,
    pub location: Option<String>,
    pub is_approved: bool,
    pub is_publicly_discoverable: bool,
    pub public_slug: Option<String>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BusinessProfileDto {
    pub id: Uuid,
    pub name: String,
    pub website_url: String,
    pub description: Option<String>,
    pub industry: Option<String>,
    pub location: Option<String>,
    pub contact_email: Option<String>,
    pub phone: Option<String>,
    pub business_hours: Vec<String>,
    pub social_links: Vec<String>,
    pub is_approved: bool,
    pub is_publicly_discoverable: bool,
    pub public_slug: Option<String>,
    pub services: Vec<ServiceDto>,
    pub portfolio_items: Vec<PortfolioItemDto>,
    pub faqs: Vec<FaqDto>,
    pub sources: Vec<ExtractedSourceDto>,
    pub readiness: ReadinessSummaryDto,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateBusinessRequest {
    pub name: String,
    pub website_url: String,
    pub description: Option<String>,
    pub industry: Option<String>,
    pub location: Option<String>,
    pub contact_email: Option<String>,
    pub phone: Option<String>,
    pub business_hours: Vec<String>,
    pub social_links: Vec<String>,
    pub is_approved: bool,
    #[serde(default)]
    pub is_publicly_discoverable: bool,
    #[serde(default)]
    pub public_slug: Option<String>,
    pub services: Vec<ServiceDto>,
    pub portfolio_items: Vec<PortfolioItemDto>,
    pub faqs: Vec<FaqDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PublicBusinessJson {
    pub schema_version: String,
    pub business_id: Uuid,
    pub name: String,
    pub website_url: String,
    pub description: Option<String>,
    pub industry: Option<String>,
    pub location: Option<String>,
    pub contact: PublicContactDto,
    pub business_hours: Vec<String>,
    pub social_links: Vec<String>,
    pub services: Vec<ServiceDto>,
    pub portfolio_items: Vec<PortfolioItemDto>,
    pub faqs: Vec<FaqDto>,
    pub approved_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PublicContactDto {
    pub email: Option<String>,
    pub phone: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ReadinessSummaryDto {
    pub completeness_percent: u8,
    pub verified_fields: usize,
    pub missing_fields: usize,
    pub missing_field_names: Vec<String>,
    pub publication_status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DashboardSummaryDto {
    pub total_websites_analyzed: i64,
    pub total_profiles_created: i64,
    pub last_analyzed_website: Option<String>,
    pub recent_scans: Vec<ScanJobResponse>,
    pub businesses: Vec<BusinessSummaryDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SettingsStatusDto {
    pub llm_configured: bool,
    pub llm_model: String,
    pub llm_base_url: String,
    pub scan_max_pages: usize,
    pub scan_timeout_seconds: u64,
    pub scan_rate_limit_per_minute: usize,
}

// --- Version 2: Standardized Agent-Facing API Schemas ---

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AgentBusinessSummaryDto {
    pub id: Uuid,
    pub slug: Option<String>,
    pub name: String,
    pub website_url: String,
    pub description: Option<String>,
    pub industry: Option<String>,
    pub location: Option<String>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AgentBusinessListResponse {
    pub items: Vec<AgentBusinessSummaryDto>,
    pub page: i64,
    pub page_size: i64,
    pub total: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AgentBusinessDetailDto {
    pub id: Uuid,
    pub slug: Option<String>,
    pub name: String,
    pub website_url: String,
    pub description: Option<String>,
    pub industry: Option<String>,
    pub location: Option<String>,
    pub contact: PublicContactDto,
    pub business_hours: Vec<String>,
    pub social_links: Vec<String>,
    pub approved_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AgentServicesResponse {
    pub business_id: Uuid,
    pub business_name: String,
    pub services: Vec<ServiceDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AgentPricingItemDto {
    pub service_name: String,
    pub pricing: String,
    pub description: Option<String>,
    pub source_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AgentPricingResponse {
    pub business_id: Uuid,
    pub business_name: String,
    pub pricing_items: Vec<AgentPricingItemDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AgentPortfolioResponse {
    pub business_id: Uuid,
    pub business_name: String,
    pub portfolio_items: Vec<PortfolioItemDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AgentFaqsResponse {
    pub business_id: Uuid,
    pub business_name: String,
    pub faqs: Vec<FaqDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AgentActivityLogDto {
    pub id: Uuid,
    pub business_id: Option<Uuid>,
    pub agent_id: Option<Uuid>,
    pub interface_type: String,
    pub endpoint_or_tool: String,
    pub outcome: String,
    pub status_code: i32,
    pub created_at: DateTime<Utc>,
}

// --- Version 3: Agent Identity, Credentials, Permissions & Usage Schemas ---

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RegisterAgentRequest {
    pub name: String,
    pub description: Option<String>,
    pub developer_name: String,
    pub developer_email: String,
    pub rate_limit_per_minute: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AgentKeySummaryDto {
    pub id: Uuid,
    pub key_prefix: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub last_used_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RegisteredAgentDto {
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
    pub keys: Vec<AgentKeySummaryDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RegisterAgentResponse {
    pub agent: RegisteredAgentDto,
    /// Plaintext API key returned ONCE upon creation. Store it securely; it cannot be retrieved again.
    pub api_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RotateKeyResponse {
    pub agent_id: Uuid,
    pub key_prefix: String,
    /// Plaintext API key returned ONCE upon rotation.
    pub api_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BusinessPermissionDto {
    pub business_id: Uuid,
    pub business_name: String,
    pub agent_id: Uuid,
    pub agent_name: String,
    pub is_allowed: bool,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdatePermissionRequest {
    pub is_allowed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AgentUsageDto {
    pub agent: RegisteredAgentDto,
    pub recent_activity: Vec<AgentActivityLogDto>,
    pub permitted_businesses: Vec<BusinessPermissionDto>,
}

// ---------- V4: Business Capabilities, Agent Requests, Responses & Events ----------

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CapabilityTemplateDto {
    pub capability_type: String,
    pub default_name: String,
    pub default_description: String,
    pub default_required_fields: Vec<String>,
    pub default_optional_fields: Vec<String>,
    pub allowed_fields: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BusinessCapabilityDto {
    pub id: Uuid,
    pub business_id: Uuid,
    pub capability_type: String,
    pub name: String,
    pub description: String,
    pub input_schema: serde_json::Value,
    pub required_fields: Vec<String>,
    pub optional_fields: Vec<String>,
    pub is_enabled: bool,
    pub owner_approved: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpsertCapabilityRequest {
    pub capability_type: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub required_fields: Option<Vec<String>>,
    pub optional_fields: Option<Vec<String>>,
    pub is_enabled: Option<bool>,
    pub owner_approved: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateCapabilityRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub required_fields: Option<Vec<String>>,
    pub optional_fields: Option<Vec<String>>,
    pub is_enabled: Option<bool>,
    pub owner_approved: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AgentCapabilitiesListResponse {
    pub business_id: Uuid,
    pub business_name: String,
    pub capabilities: Vec<BusinessCapabilityDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SubmitAgentRequestPayload {
    pub business_id: Uuid,
    pub capability_id: Uuid,
    pub payload: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AgentRequestDto {
    pub id: Uuid,
    pub agent_id: Uuid,
    pub agent_name: String,
    pub business_id: Uuid,
    pub business_name: String,
    pub capability_id: Uuid,
    pub capability_name: String,
    pub request_type: String,
    pub payload: serde_json::Value,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AgentRequestListResponse {
    pub page: i64,
    pub page_size: i64,
    pub total: i64,
    pub items: Vec<AgentRequestDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AgentResponseDto {
    pub id: Uuid,
    pub request_id: Uuid,
    pub business_id: Uuid,
    pub content: String,
    pub responding_user_id: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AgentRequestEventDto {
    pub id: Uuid,
    pub request_id: Uuid,
    pub actor_type: String,
    pub actor_id: String,
    pub event_type: String,
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AgentRequestDetailDto {
    pub request: AgentRequestDto,
    pub responses: Vec<AgentResponseDto>,
    pub events: Vec<AgentRequestEventDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AgentRequestResponsesDto {
    pub request_id: Uuid,
    pub status: String,
    pub responses: Vec<AgentResponseDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateBusinessResponseRequest {
    pub content: String,
    pub responding_user_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateRequestStatusBody {
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CapabilityUsageStat {
    pub capability_type: String,
    pub capability_name: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DailyRequestVolume {
    pub date: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct InteractionAnalyticsDto {
    pub total_requests: i64,
    pub pending_requests: i64,
    pub accepted_requests: i64,
    pub rejected_requests: i64,
    pub answered_requests: i64,
    pub closed_requests: i64,
    pub daily_volume: Vec<DailyRequestVolume>,
    pub top_capabilities: Vec<CapabilityUsageStat>,
}

/// Clamps pagination parameters to safe bounds (`page >= 1`, `1 <= page_size <= 50`).
pub fn clamp_pagination(page: Option<i64>, page_size: Option<i64>) -> (i64, i64, i64) {
    let p = page.unwrap_or(1).max(1);
    let ps = page_size.unwrap_or(20).clamp(1, 50);
    let offset = (p - 1) * ps;
    (p, ps, offset)
}

/// Strict schema used when asking the configured LLM to extract business data.
/// Missing values must remain `None` or empty `Vec`—never invented.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LlmExtractedProfile {
    pub name: Option<String>,
    pub description: Option<String>,
    pub industry: Option<String>,
    pub location: Option<String>,
    pub contact_email: Option<String>,
    pub phone: Option<String>,
    #[serde(default)]
    pub business_hours: Vec<String>,
    #[serde(default)]
    pub social_links: Vec<String>,
    #[serde(default)]
    pub services: Vec<ServiceDto>,
    #[serde(default)]
    pub portfolio_items: Vec<PortfolioItemDto>,
    #[serde(default)]
    pub faqs: Vec<FaqDto>,
    #[serde(default)]
    pub sources: Vec<ExtractedSourceDto>,
}

/// Computes Agent Readiness checklist metrics from a business profile.
pub fn compute_readiness(
    name: &str,
    description: &Option<String>,
    industry: &Option<String>,
    location: &Option<String>,
    contact_email: &Option<String>,
    phone: &Option<String>,
    business_hours: &[String],
    services: &[ServiceDto],
    faqs: &[FaqDto],
    is_approved: bool,
) -> ReadinessSummaryDto {
    let checks = [
        ("Business name", !name.trim().is_empty()),
        ("Business description", description.as_deref().is_some_and(|s| !s.trim().is_empty())),
        ("Industry", industry.as_deref().is_some_and(|s| !s.trim().is_empty())),
        ("Location", location.as_deref().is_some_and(|s| !s.trim().is_empty())),
        ("Contact email", contact_email.as_deref().is_some_and(|s| !s.trim().is_empty())),
        ("Phone number", phone.as_deref().is_some_and(|s| !s.trim().is_empty())),
        ("Public business hours", !business_hours.is_empty()),
        ("Services", !services.is_empty()),
        ("FAQs", !faqs.is_empty()),
    ];

    let total = checks.len();
    let verified_fields = checks.iter().filter(|(_, ok)| *ok).count();
    let missing_field_names: Vec<String> = checks
        .iter()
        .filter(|(_, ok)| !*ok)
        .map(|(label, _)| (*label).to_string())
        .collect();
    let missing_fields = missing_field_names.len();
    let completeness_percent = ((verified_fields * 100) / total) as u8;

    let publication_status = if is_approved {
        "Published (Approved)".to_string()
    } else {
        "Draft (Pending Approval)".to_string()
    };

    ReadinessSummaryDto {
        completeness_percent,
        verified_fields,
        missing_fields,
        missing_field_names,
        publication_status,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_readiness_completeness_accurately() {
        let readiness = compute_readiness(
            "Acme Studio",
            &Some("Web design agency".to_string()),
            &Some("Design".to_string()),
            &None,
            &Some("hi@acme.test".to_string()),
            &None,
            &[],
            &[],
            &[],
            false,
        );
        assert_eq!(readiness.verified_fields, 4);
        assert_eq!(readiness.missing_fields, 5);
        assert_eq!(readiness.completeness_percent, 44);
        assert_eq!(readiness.publication_status, "Draft (Pending Approval)");
    }

    #[test]
    fn deserializes_partial_llm_profile_safely() {
        let raw = r#"{"name": "Northwind Bakery", "services": [{"name": "Sourdough"}]}"#;
        let parsed: LlmExtractedProfile = serde_json::from_str(raw).unwrap();
        assert_eq!(parsed.name.as_deref(), Some("Northwind Bakery"));
        assert!(parsed.industry.is_none());
        assert_eq!(parsed.services.len(), 1);
    }
}
