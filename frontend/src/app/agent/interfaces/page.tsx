"use client";

import { useEffect, useState } from "react";
import { ExternalLink } from "lucide-react";
import { API_BASE_URL, api } from "@/lib/api";
import type { ConnectivityOverview } from "@/types/agentlayer";
import { Badge } from "@/components/ui/Badge";
import { CopyButton } from "@/components/ui/CopyButton";
import { Tabs } from "@/components/ui/Tabs";

const REST_ENDPOINTS = [
  { method: "GET", path: "/api/agent/businesses", desc: "List publicly discoverable approved businesses" },
  { method: "GET", path: "/api/agent/businesses/{business_id}", desc: "Get approved business profile" },
  { method: "GET", path: "/api/agent/businesses/{business_id}/services", desc: "Get business services" },
  { method: "GET", path: "/api/agent/businesses/{business_id}/pricing", desc: "Get public pricing" },
  { method: "GET", path: "/api/agent/businesses/{business_id}/portfolio", desc: "Get portfolio items" },
  { method: "GET", path: "/api/agent/businesses/{business_id}/faqs", desc: "Get FAQs" },
  { method: "GET", path: "/api/agent/businesses/{business_id}/capabilities", desc: "List enabled interaction capabilities" },
  { method: "POST", path: "/api/agent/requests", desc: "Submit a structured interaction request" },
  { method: "GET", path: "/api/agent/requests", desc: "List requests belonging to the authenticated agent" },
  { method: "GET", path: "/api/agent/requests/{request_id}", desc: "Get request status and details" },
  { method: "GET", path: "/api/agent/requests/{request_id}/responses", desc: "Get business responses for a request" },
];

export default function McpAndInterfacesPage() {
  const [overview, setOverview] = useState<ConnectivityOverview | null>(null);
  const [tab, setTab] = useState("mcp");

  useEffect(() => {
    api.getConnectivityOverview().then(setOverview).catch(() => {});
  }, []);

  return (
    <div className="space-y-5 max-w-4xl">
      <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3">
        <div>
          <h1 className="text-[18px] font-semibold tracking-tight text-[var(--text-primary)]">
            MCP Integration & REST Interfaces
          </h1>
          <p className="text-[13px] text-[var(--text-secondary)] mt-0.5">
            Standardized Model Context Protocol tools and HTTP endpoints for external AI agents.
          </p>
        </div>

        <a
          href={`${API_BASE_URL}/docs`}
          target="_blank"
          rel="noreferrer"
          className="inline-flex items-center gap-1.5 h-8 px-3 rounded-md border border-[var(--border-hairline)] bg-[var(--bg-surface)] hover:border-[var(--border-strong)] text-[12.5px] font-medium text-[var(--text-primary)] self-start"
        >
          OpenAPI Swagger UI
          <ExternalLink className="h-3.5 w-3.5 text-[var(--text-tertiary)]" />
        </a>
      </div>

      <Tabs
        value={tab}
        onChange={setTab}
        options={[
          { value: "mcp", label: "MCP Tools", count: overview?.mcp_tools.length ?? 10 },
          { value: "rest", label: "REST Endpoints", count: REST_ENDPOINTS.length },
        ]}
      />

      {tab === "mcp" ? (
        <div className="space-y-4">
          <div className="infra-surface p-4 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
            <div>
              <div className="text-[13px] font-semibold text-[var(--text-primary)]">
                stdio Transport ({overview?.mcp_transport || "rmcp 3.12"})
              </div>
              <p className="text-[12px] text-[var(--text-secondary)] mt-0.5">
                Run locally with your MCP client using the command on the right.
              </p>
            </div>
            <div className="flex items-center gap-2">
              <code className="bg-[var(--shell)] text-[var(--shell-text)] border border-[var(--shell-border)] rounded-lg px-3 py-1.5 text-[12px] font-mono">
                {overview?.mcp_command || "cargo run --bin Agecon_mcp"}
              </code>
              <CopyButton
                value={overview?.mcp_command || "cargo run --bin Agecon_mcp"}
                toastMessage="MCP command copied"
              />
            </div>
          </div>

          <div className="infra-surface divide-y divide-[var(--border-hairline)]">
            {(overview?.mcp_tools || []).map((tool) => (
              <div
                key={tool.name}
                className="px-4 py-3 flex items-start justify-between gap-4"
              >
                <div className="space-y-0.5">
                  <div className="flex items-center gap-2">
                    <code className="text-[13px] font-mono font-medium text-[var(--text-primary)]">
                      {tool.name}
                    </code>
                    <Badge
                      variant={tool.read_only ? "neutral" : "info"}
                      label={tool.read_only ? "read-only" : "interaction"}
                      dot={false}
                    />
                  </div>
                  <p className="text-[12.5px] text-[var(--text-secondary)]">
                    {tool.description}
                  </p>
                </div>
                <CopyButton value={tool.name} toastMessage={`Copied ${tool.name}`} />
              </div>
            ))}
          </div>
        </div>
      ) : (
        <div className="infra-surface divide-y divide-[var(--border-hairline)]">
          {REST_ENDPOINTS.map((ep) => {
            const full = `${API_BASE_URL}${ep.path}`;
            return (
              <div
                key={`${ep.method}-${ep.path}`}
                className="px-4 py-3 flex flex-col sm:flex-row sm:items-center justify-between gap-3"
              >
                <div className="space-y-0.5 min-w-0">
                  <div className="flex items-center gap-2">
                    <Badge
                      variant={
                        ep.method === "GET"
                          ? "success"
                          : ep.method === "POST"
                            ? "info"
                            : "error"
                      }
                      label={ep.method}
                      dot={false}
                    />
                    <code className="text-[12.5px] font-mono text-[var(--text-primary)] truncate">
                      {ep.path}
                    </code>
                  </div>
                  <p className="text-[12px] text-[var(--text-secondary)]">{ep.desc}</p>
                </div>
                <CopyButton value={full} toastMessage="Endpoint URL copied" />
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}
