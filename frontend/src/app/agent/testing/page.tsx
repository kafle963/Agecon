"use client";

import { useEffect, useMemo, useState } from "react";
import { Play } from "lucide-react";
import { API_BASE_URL, api } from "@/lib/api";
import type { BusinessCapability, BusinessSummary } from "@/types/agentlayer";
import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { CopyButton } from "@/components/ui/CopyButton";
import { FieldLabel, Input, Select, Textarea } from "@/components/ui/Input";

interface EndpointDef {
  id: string;
  method: "GET" | "POST";
  label: string;
  needsBusiness?: boolean;
  needsRequest?: boolean;
  hasBody?: boolean;
}

const ENDPOINTS: EndpointDef[] = [
  { id: "list_businesses", method: "GET", label: "/api/agent/businesses" },
  { id: "get_business", method: "GET", label: "/api/agent/businesses/{business_id}", needsBusiness: true },
  { id: "get_services", method: "GET", label: "/api/agent/businesses/{business_id}/services", needsBusiness: true },
  { id: "get_capabilities", method: "GET", label: "/api/agent/businesses/{business_id}/capabilities", needsBusiness: true },
  { id: "submit_request", method: "POST", label: "/api/agent/requests", needsBusiness: true, hasBody: true },
  { id: "list_requests", method: "GET", label: "/api/agent/requests" },
  { id: "get_request", method: "GET", label: "/api/agent/requests/{request_id}", needsRequest: true },
  { id: "get_responses", method: "GET", label: "/api/agent/requests/{request_id}/responses", needsRequest: true },
];

export default function ApiPlaygroundPage() {
  const [businesses, setBusinesses] = useState<BusinessSummary[]>([]);
  const [endpointId, setEndpointId] = useState("get_capabilities");
  const [businessId, setBusinessId] = useState("");
  const [requestId, setRequestId] = useState("");
  const [apiKey, setApiKey] = useState("");
  const [capabilities, setCapabilities] = useState<BusinessCapability[]>([]);
  const [selectedCapId, setSelectedCapId] = useState("");
  const [bodyText, setBodyText] = useState("{}");
  const [running, setRunning] = useState(false);
  const [result, setResult] = useState<{
    path: string;
    method: string;
    status: number;
    ok: boolean;
    latencyMs: number;
    body: unknown;
  } | null>(null);

  useEffect(() => {
    api.listBusinesses().then((list) => {
      setBusinesses(list);
      if (list.length > 0) setBusinessId(list[0].id);
    });
  }, []);

  const activeEndpoint = useMemo(
    () => ENDPOINTS.find((e) => e.id === endpointId) || ENDPOINTS[0],
    [endpointId]
  );

  const resolvedPath = useMemo(() => {
    switch (endpointId) {
      case "list_businesses":
        return "/api/agent/businesses";
      case "get_business":
        return `/api/agent/businesses/${businessId || "{business_id}"}`;
      case "get_services":
        return `/api/agent/businesses/${businessId || "{business_id}"}/services`;
      case "get_capabilities":
        return `/api/agent/businesses/${businessId || "{business_id}"}/capabilities`;
      case "submit_request":
        return "/api/agent/requests";
      case "list_requests":
        return "/api/agent/requests";
      case "get_request":
        return `/api/agent/requests/${requestId.trim() || "{request_id}"}`;
      case "get_responses":
        return `/api/agent/requests/${requestId.trim() || "{request_id}"}/responses`;
      default:
        return "/api/agent/businesses";
    }
  }, [endpointId, businessId, requestId]);

  const buildSampleBody = (cap: BusinessCapability) => {
    const payload: Record<string, string | number> = {};
    for (const f of cap.required_fields) {
      if (f === "quantity") payload[f] = 5;
      else if (f === "contact_email") payload[f] = "agent@example.com";
      else if (f === "preferred_date") payload[f] = "2026-12-20";
      else payload[f] = `Sample ${f.replace("_", " ")}`;
    }
    return JSON.stringify(
      {
        business_id: businessId,
        capability_id: cap.id,
        payload,
      },
      null,
      2
    );
  };

  const executeRequest = async () => {
    if (activeEndpoint.needsRequest && !requestId.trim()) {
      setResult({
        path: resolvedPath,
        method: activeEndpoint.method,
        status: 400,
        ok: false,
        latencyMs: 0,
        body: {
          error: "missing_request_id",
          message:
            "Enter a valid request_id UUID first, or run [POST] /api/agent/requests to create one.",
        },
      });
      return;
    }

    setRunning(true);
    const start = performance.now();
    try {
      let parsedBody: unknown = undefined;
      if (activeEndpoint.method === "POST") {
        try {
          parsedBody = JSON.parse(bodyText);
        } catch {
          setResult({
            path: resolvedPath,
            method: activeEndpoint.method,
            status: 400,
            ok: false,
            latencyMs: 0,
            body: { error: "invalid_json", message: "Request body must be valid JSON" },
          });
          return;
        }
      }

      const res = await api.callAgentEndpoint(
        activeEndpoint.method,
        resolvedPath,
        apiKey,
        parsedBody
      );
      const latencyMs = Math.round(performance.now() - start);
      setResult({
        path: resolvedPath,
        method: activeEndpoint.method,
        latencyMs,
        ...res,
      });

      if (
        endpointId === "get_capabilities" &&
        res.ok &&
        typeof res.body === "object" &&
        res.body !== null
      ) {
        const list = (res.body as { capabilities?: BusinessCapability[] }).capabilities || [];
        setCapabilities(list);
        if (list.length > 0) {
          setSelectedCapId(list[0].id);
          setBodyText(buildSampleBody(list[0]));
        }
      }

      if (
        endpointId === "submit_request" &&
        res.ok &&
        typeof res.body === "object" &&
        res.body !== null
      ) {
        const createdId = (res.body as { id?: string }).id;
        if (createdId) setRequestId(createdId);
      }
    } finally {
      setRunning(false);
    }
  };

  const formattedResponse = useMemo(() => {
    if (!result) return "";
    return typeof result.body === "string"
      ? result.body
      : JSON.stringify(result.body, null, 2);
  }, [result]);

  return (
    <div className="space-y-5">
      <div>
        <h1 className="text-[18px] font-semibold tracking-tight text-[var(--text-primary)]">
          API Playground
        </h1>
        <p className="text-[13px] text-[var(--text-secondary)] mt-0.5">
          Execute live HTTP requests against Agecon REST endpoints using an agent API key.
        </p>
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-5">
        {/* Request Builder */}
        <div className="infra-surface rim-ticks p-5 space-y-4">
          <div className="flex items-center justify-between">
            <h2 className="text-[13.5px] font-semibold text-[var(--text-primary)]">
              Request Builder
            </h2>
            <Badge
              variant={activeEndpoint.method === "POST" ? "info" : "neutral"}
              label={activeEndpoint.method}
              dot={false}
            />
          </div>

          <div>
            <FieldLabel>Endpoint</FieldLabel>
            <Select
              value={endpointId}
              onChange={(e) => setEndpointId(e.target.value)}
            >
              {ENDPOINTS.map((ep) => (
                <option key={ep.id} value={ep.id}>
                  [{ep.method}] {ep.label}
                </option>
              ))}
            </Select>
          </div>

          <div>
            <FieldLabel hint="Header: X-Agent-Key">Agent API Key</FieldLabel>
            <Input
              type="password"
              value={apiKey}
              onChange={(e) => setApiKey(e.target.value)}
              placeholder="agl_live_..."
              className="font-mono text-[12px]"
            />
          </div>

          {activeEndpoint.needsBusiness && (
            <div>
              <FieldLabel>Path Parameter: business_id</FieldLabel>
              <Select
                value={businessId}
                onChange={(e) => setBusinessId(e.target.value)}
              >
                {businesses.map((b) => (
                  <option key={b.id} value={b.id}>
                    {b.name || b.website_url} ({b.is_approved ? "Approved" : "Draft"})
                  </option>
                ))}
              </Select>
            </div>
          )}

          {activeEndpoint.needsRequest && (
            <div>
              <FieldLabel>Path Parameter: request_id</FieldLabel>
              <Input
                value={requestId}
                onChange={(e) => setRequestId(e.target.value)}
                placeholder="UUID (auto-filled after POST /api/agent/requests)"
                className="font-mono text-[12px]"
              />
            </div>
          )}

          {activeEndpoint.hasBody && (
            <div className="space-y-2.5">
              {capabilities.length > 0 && (
                <div>
                  <FieldLabel hint="Auto-fills JSON body">
                    Load Template from Capability
                  </FieldLabel>
                  <Select
                    value={selectedCapId}
                    onChange={(e) => {
                      const next = e.target.value;
                      setSelectedCapId(next);
                      const cap = capabilities.find((c) => c.id === next);
                      if (cap) setBodyText(buildSampleBody(cap));
                    }}
                  >
                    {capabilities.map((c) => (
                      <option key={c.id} value={c.id}>
                        {c.name} ({c.capability_type})
                      </option>
                    ))}
                  </Select>
                </div>
              )}

              <div>
                <FieldLabel>Request Body (JSON)</FieldLabel>
                <Textarea
                  rows={8}
                  value={bodyText}
                  onChange={(e) => setBodyText(e.target.value)}
                  className="font-mono text-[12px]"
                />
              </div>
            </div>
          )}

          <div className="pt-2 border-t border-[var(--border-hairline)] flex items-center justify-between gap-3">
            <div className="flex items-center gap-2 min-w-0">
              <Badge
                variant={activeEndpoint.method === "GET" ? "success" : activeEndpoint.method === "POST" ? "info" : "error"}
                label={activeEndpoint.method}
              />
              <code className="text-[11.5px] font-mono text-[var(--text-tertiary)] truncate">
                {API_BASE_URL}
                {resolvedPath}
              </code>
            </div>
            <Button variant="primary" loading={running} onClick={executeRequest}>
              <Play className="h-3.5 w-3.5" />
              Send Request
            </Button>
          </div>
        </div>

        {/* Response Viewer */}
        <div className="infra-surface p-5 space-y-3 flex flex-col">
          <div className="flex items-center justify-between gap-2">
            <h2 className="text-[13.5px] font-semibold text-[var(--text-primary)]">
              Response
            </h2>
            {result && (
              <div className="flex items-center gap-2">
                <span className="text-[11.5px] text-[var(--text-tertiary)]">
                  <span className="font-mono">{result.latencyMs}</span> ms
                </span>
                <Badge
                  variant={result.ok ? "success" : "warning"}
                  label={`HTTP ${result.status}`}
                />
                <CopyButton
                  value={formattedResponse}
                  label="Copy Response"
                  toastMessage="Response JSON copied"
                />
              </div>
            )}
          </div>

          {!result ? (
            <div className="bg-[var(--shell)] text-[var(--shell-muted)] border border-[var(--shell-border)] rounded-xl flex-1 min-h-[320px] flex items-center justify-center p-6 text-center text-[12.5px]">
              Select an endpoint and click <strong className="mx-1 text-[var(--shell-text)]">Send Request</strong> to inspect the live response.
            </div>
          ) : (
            <pre className="bg-[var(--shell)] text-[var(--shell-text)] border border-[var(--shell-border)] rounded-xl flex-1 min-h-[320px] max-h-[520px] p-4 text-[12px] font-mono overflow-auto">
              {formattedResponse}
            </pre>
          )}
        </div>
      </div>
    </div>
  );
}
