export interface ScanJob {
  id: string;
  business_id: string | null;
  target_url: string;
  status: string;
  pages_scanned: number;
  llm_used: boolean;
  warning_message: string | null;
  error_message: string | null;
  started_at: string | null;
  completed_at: string | null;
  created_at: string;
}

export interface ServiceItem {
  id?: string | null;
  name: string;
  description: string | null;
  pricing: string | null;
  source_url: string | null;
}

export interface PortfolioItem {
  id?: string | null;
  title: string;
  description: string | null;
  url: string | null;
  source_url: string | null;
}

export interface FaqItem {
  id?: string | null;
  question: string;
  answer: string;
  source_url: string | null;
}

export interface ExtractedSource {
  field_name: string;
  source_url: string;
  excerpt: string | null;
}

export interface ReadinessSummary {
  completeness_percent: number;
  verified_fields: number;
  missing_fields: number;
  missing_field_names: string[];
  publication_status: string;
}

export interface BusinessSummary {
  id: string;
  name: string;
  website_url: string;
  industry: string | null;
  location: string | null;
  is_approved: boolean;
  is_publicly_discoverable: boolean;
  public_slug: string | null;
  updated_at: string;
}

export interface BusinessProfile {
  id: string;
  name: string;
  website_url: string;
  description: string | null;
  industry: string | null;
  location: string | null;
  contact_email: string | null;
  phone: string | null;
  business_hours: string[];
  social_links: string[];
  is_approved: boolean;
  is_publicly_discoverable: boolean;
  public_slug: string | null;
  services: ServiceItem[];
  portfolio_items: PortfolioItem[];
  faqs: FaqItem[];
  sources: ExtractedSource[];
  readiness: ReadinessSummary;
  created_at: string;
  updated_at: string;
}

export interface UpdateBusinessPayload {
  name: string;
  website_url: string;
  description: string | null;
  industry: string | null;
  location: string | null;
  contact_email: string | null;
  phone: string | null;
  business_hours: string[];
  social_links: string[];
  is_approved: boolean;
  is_publicly_discoverable?: boolean;
  public_slug?: string | null;
  services: ServiceItem[];
  portfolio_items: PortfolioItem[];
  faqs: FaqItem[];
}

export interface DashboardSummary {
  total_websites_analyzed: number;
  total_profiles_created: number;
  last_analyzed_website: string | null;
  recent_scans: ScanJob[];
  businesses: BusinessSummary[];
}

export interface SettingsStatus {
  llm_configured: boolean;
  llm_model: string;
  llm_base_url: string;
  scan_max_pages: number;
  scan_timeout_seconds: number;
  scan_rate_limit_per_minute: number;
}

export interface AgentActivityLog {
  id: string;
  business_id: string | null;
  agent_id: string | null;
  interface_type: string;
  endpoint_or_tool: string;
  outcome: string;
  status_code: number;
  created_at: string;
}

export interface AgentKeySummary {
  id: string;
  key_prefix: string;
  status: string;
  created_at: string;
  revoked_at: string | null;
  last_used_at: string | null;
}

export interface RegisteredAgent {
  id: string;
  name: string;
  description: string | null;
  developer_name: string;
  developer_email: string;
  status: string;
  rate_limit_per_minute: number;
  request_count: number;
  last_used_at: string | null;
  created_at: string;
  updated_at: string;
  keys: AgentKeySummary[];
}

export interface RegisterAgentPayload {
  name: string;
  description?: string | null;
  developer_name: string;
  developer_email: string;
  rate_limit_per_minute?: number;
}

export interface RegisterAgentResponse {
  agent: RegisteredAgent;
  api_key: string;
}

export interface RotateKeyResponse {
  agent_id: string;
  key_prefix: string;
  api_key: string;
}

export interface BusinessPermission {
  business_id: string;
  business_name: string;
  agent_id: string;
  agent_name: string;
  is_allowed: boolean;
  updated_at: string;
}

export interface AgentUsage {
  agent: RegisteredAgent;
  recent_activity: AgentActivityLog[];
  permitted_businesses: BusinessPermission[];
}

export interface McpToolInfo {
  name: string;
  description: string;
  read_only: boolean;
}

export interface ConnectivityOverview {
  agent_api_status: string;
  mcp_transport: string;
  mcp_command: string;
  mcp_tools: McpToolInfo[];
  total_approved_businesses: number;
  total_discoverable_businesses: number;
  recent_activity: AgentActivityLog[];
}

export interface AgentBusinessSummary {
  id: string;
  slug: string | null;
  name: string;
  website_url: string;
  description: string | null;
  industry: string | null;
  location: string | null;
  updated_at: string;
}

export interface AgentBusinessListResponse {
  items: AgentBusinessSummary[];
  page: number;
  page_size: number;
  total: number;
}

export interface CapabilityTemplate {
  capability_type: string;
  default_name: string;
  default_description: string;
  default_required_fields: string[];
  default_optional_fields: string[];
  allowed_fields: string[];
}

export interface BusinessCapability {
  id: string;
  business_id: string;
  capability_type: string;
  name: string;
  description: string;
  input_schema: Record<string, unknown>;
  required_fields: string[];
  optional_fields: string[];
  is_enabled: boolean;
  owner_approved: boolean;
  created_at: string;
  updated_at: string;
}

export interface AgentRequestItem {
  id: string;
  agent_id: string;
  agent_name: string;
  business_id: string;
  business_name: string;
  capability_id: string;
  capability_name: string;
  request_type: string;
  payload: Record<string, unknown>;
  status: "submitted" | "under_review" | "accepted" | "rejected" | "answered" | "closed";
  created_at: string;
  updated_at: string;
}

export interface AgentRequestListResponse {
  page: number;
  page_size: number;
  total: number;
  items: AgentRequestItem[];
}

export interface AgentResponseItem {
  id: string;
  request_id: string;
  business_id: string;
  content: string;
  responding_user_id: string;
  created_at: string;
}

export interface AgentRequestEventItem {
  id: string;
  request_id: string;
  actor_type: string;
  actor_id: string;
  event_type: string;
  metadata: Record<string, unknown>;
  created_at: string;
}

export interface AgentRequestDetail {
  request: AgentRequestItem;
  responses: AgentResponseItem[];
  events: AgentRequestEventItem[];
}

export interface InteractionAnalytics {
  total_requests: number;
  pending_requests: number;
  accepted_requests: number;
  rejected_requests: number;
  answered_requests: number;
  closed_requests: number;
  daily_volume: { date: string; count: number }[];
  top_capabilities: {
    capability_type: string;
    capability_name: string;
    count: number;
  }[];
}
