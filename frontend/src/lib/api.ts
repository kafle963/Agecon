import type {
  AgentActivityLog,
  AgentBusinessListResponse,
  AgentRequestDetail,
  AgentRequestItem,
  AgentRequestListResponse,
  AgentResponseItem,
  AgentUsage,
  BusinessCapability,
  BusinessPermission,
  BusinessProfile,
  BusinessSummary,
  CapabilityTemplate,
  ConnectivityOverview,
  DashboardSummary,
  InteractionAnalytics,
  RegisterAgentPayload,
  RegisterAgentResponse,
  RegisteredAgent,
  RotateKeyResponse,
  ScanJob,
  SettingsStatus,
  UpdateBusinessPayload,
} from "@/types/agentlayer";

export const API_BASE_URL =
  process.env.NEXT_PUBLIC_API_URL || "http://127.0.0.1:8000";

function resolveEndpointUrl(path: string): { url: string; isConsole: boolean } {
  const isPublic =
    path.startsWith("/api/directory") || path.endsWith("/public.json");
  if (isPublic) {
    return { url: `${API_BASE_URL}${path}`, isConsole: false };
  }
  const suffix = path.replace(/^\/api/, "");
  return { url: `/api/console${suffix}`, isConsole: true };
}

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const { url, isConsole } = resolveEndpointUrl(path);
  const res = await fetch(url, {
    ...init,
    headers: {
      "Content-Type": "application/json",
      ...(init?.headers || {}),
    },
    cache: "no-store",
  });

  if (!res.ok) {
    if (res.status === 401 && isConsole && typeof window !== "undefined") {
      const p = window.location.pathname;
      if (p !== "/login" && p !== "/signup") {
        window.location.href = "/login";
      }
    }
    let message = `Request failed (${res.status})`;
    try {
      const body = await res.json();
      if (body?.message) message = body.message;
    } catch {
      // Ignore non-JSON error body
    }
    throw new Error(message);
  }

  return res.json() as Promise<T>;
}

export const api = {
  getDashboard: () => request<DashboardSummary>("/api/dashboard"),
  getSettings: () => request<SettingsStatus>("/api/settings"),
  createScan: (url: string) =>
    request<ScanJob>("/api/scans", {
      method: "POST",
      body: JSON.stringify({ url }),
    }),
  getScan: (scanId: string) => request<ScanJob>(`/api/scans/${scanId}`),
  listBusinesses: () => request<BusinessSummary[]>("/api/businesses"),
  createBusiness: (payload: {
    name: string;
    website_url: string;
    description?: string | null;
    industry?: string | null;
    location?: string | null;
    contact_email?: string | null;
    is_approved?: boolean;
    is_publicly_discoverable?: boolean;
  }) =>
    request<BusinessProfile>("/api/businesses", {
      method: "POST",
      body: JSON.stringify(payload),
    }),
  getBusiness: (id: string) => request<BusinessProfile>(`/api/businesses/${id}`),
  updateBusiness: (id: string, payload: UpdateBusinessPayload) =>
    request<BusinessProfile>(`/api/businesses/${id}`, {
      method: "PATCH",
      body: JSON.stringify(payload),
    }),
  getPublicJson: (id: string) =>
    request<Record<string, unknown>>(`/api/businesses/${id}/public.json`),
  getConnectivityOverview: () =>
    request<ConnectivityOverview>("/api/connectivity/overview"),
  getConnectivityActivity: () =>
    request<AgentActivityLog[]>("/api/connectivity/activity"),
  getDirectory: (params: {
    page?: number;
    page_size?: number;
    q?: string;
    industry?: string;
    service?: string;
  }) => {
    const qs = new URLSearchParams();
    if (params.page) qs.set("page", String(params.page));
    if (params.page_size) qs.set("page_size", String(params.page_size));
    if (params.q) qs.set("q", params.q);
    if (params.industry) qs.set("industry", params.industry);
    if (params.service) qs.set("service", params.service);
    return request<AgentBusinessListResponse>(`/api/directory?${qs.toString()}`);
  },
  getDirectoryBusiness: (slugOrId: string) =>
    request<BusinessProfile>(`/api/directory/${encodeURIComponent(slugOrId)}`),
  probeEndpoint: async (path: string, apiKey?: string) => {
    const headers: Record<string, string> = {};
    if (apiKey && apiKey.trim()) {
      headers["X-Agent-Key"] = apiKey.trim();
    }
    const res = await fetch(`${API_BASE_URL}${path}`, {
      cache: "no-store",
      headers,
    });
    const text = await res.text();
    let parsed: unknown = text;
    try {
      parsed = JSON.parse(text);
    } catch {
      // keep raw text if non-JSON
    }
    return { status: res.status, ok: res.ok, body: parsed };
  },
  listAgents: () => request<RegisteredAgent[]>("/api/agents"),
  registerAgent: (payload: RegisterAgentPayload) =>
    request<RegisterAgentResponse>("/api/agents", {
      method: "POST",
      body: JSON.stringify(payload),
    }),
  getAgent: (id: string) => request<RegisteredAgent>(`/api/agents/${id}`),
  getAgentUsage: (id: string) => request<AgentUsage>(`/api/agents/${id}/usage`),
  rotateAgentKey: (id: string) =>
    request<RotateKeyResponse>(`/api/agents/${id}/rotate-key`, {
      method: "POST",
    }),
  revokeAgent: (id: string) =>
    request<RegisteredAgent>(`/api/agents/${id}/revoke`, {
      method: "POST",
    }),
  listBusinessPermissions: (businessId: string) =>
    request<BusinessPermission[]>(`/api/businesses/${businessId}/permissions`),
  updateBusinessPermission: (
    businessId: string,
    agentId: string,
    is_allowed: boolean
  ) =>
    request<BusinessPermission>(
      `/api/businesses/${businessId}/permissions/${agentId}`,
      {
        method: "PUT",
        body: JSON.stringify({ is_allowed }),
      }
    ),
  // V4: Capabilities & Business Interactions
  listCapabilityTemplates: () =>
    request<CapabilityTemplate[]>("/api/capabilities/templates"),
  listBusinessCapabilities: (businessId: string) =>
    request<BusinessCapability[]>(`/api/businesses/${businessId}/capabilities`),
  upsertBusinessCapability: (
    businessId: string,
    payload: {
      capability_type: string;
      name?: string;
      description?: string;
      required_fields?: string[];
      optional_fields?: string[];
      is_enabled?: boolean;
      owner_approved?: boolean;
    }
  ) =>
    request<BusinessCapability>(`/api/businesses/${businessId}/capabilities`, {
      method: "POST",
      body: JSON.stringify(payload),
    }),
  updateBusinessCapability: (
    businessId: string,
    capabilityId: string,
    payload: {
      name?: string;
      description?: string;
      required_fields?: string[];
      optional_fields?: string[];
      is_enabled?: boolean;
      owner_approved?: boolean;
    }
  ) =>
    request<BusinessCapability>(
      `/api/businesses/${businessId}/capabilities/${capabilityId}`,
      {
        method: "PATCH",
        body: JSON.stringify(payload),
      }
    ),
  listIncomingRequests: (params?: {
    business_id?: string;
    status?: string;
    page?: number;
    page_size?: number;
  }) => {
    const qs = new URLSearchParams();
    if (params?.business_id) qs.set("business_id", params.business_id);
    if (params?.status) qs.set("status", params.status);
    if (params?.page) qs.set("page", String(params.page));
    if (params?.page_size) qs.set("page_size", String(params.page_size));
    const suffix = qs.toString() ? `?${qs.toString()}` : "";
    return request<AgentRequestListResponse>(`/api/interactions/requests${suffix}`);
  },
  getIncomingRequestDetail: (requestId: string) =>
    request<AgentRequestDetail>(`/api/interactions/requests/${requestId}`),
  transitionRequestStatus: (
    requestId: string,
    action: "review" | "accept" | "reject" | "close",
    reason?: string
  ) =>
    request<AgentRequestItem>(`/api/interactions/requests/${requestId}/${action}`, {
      method: "POST",
      body: JSON.stringify({ reason: reason || null }),
    }),
  createBusinessResponse: (requestId: string, content: string) =>
    request<AgentResponseItem>(`/api/interactions/requests/${requestId}/responses`, {
      method: "POST",
      body: JSON.stringify({ content }),
    }),
  getInteractionAnalytics: (businessId?: string) => {
    const qs = businessId ? `?business_id=${encodeURIComponent(businessId)}` : "";
    return request<InteractionAnalytics>(`/api/interactions/analytics${qs}`);
  },
  callAgentEndpoint: async (
    method: "GET" | "POST",
    path: string,
    apiKey: string,
    body?: unknown
  ) => {
    const headers: Record<string, string> = {
      "Content-Type": "application/json",
    };
    if (apiKey.trim()) {
      headers["X-Agent-Key"] = apiKey.trim();
    }
    const res = await fetch(`${API_BASE_URL}${path}`, {
      method,
      headers,
      body: method === "POST" ? JSON.stringify(body ?? {}) : undefined,
      cache: "no-store",
    });
    const text = await res.text();
    let parsed: unknown = text;
    try {
      parsed = JSON.parse(text);
    } catch {
      // keep raw text
    }
    return { status: res.status, ok: res.ok, body: parsed };
  },
};
