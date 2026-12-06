"use client";

import Link from "next/link";
import { useCallback, useEffect, useState } from "react";
import { ArrowUpRight, Cpu, ExternalLink, KeyRound, Network, ShieldCheck } from "lucide-react";
import { API_BASE_URL, api } from "@/lib/api";
import type { ConnectivityOverview, RegisteredAgent } from "@/types/agentlayer";
import { Badge } from "@/components/ui/Badge";
import { CopyButton } from "@/components/ui/CopyButton";
import { ErrorBanner, LoadingState } from "@/components/ui/States";

export default function AgentConnectionsPage() {
  const [overview, setOverview] = useState<ConnectivityOverview | null>(null);
  const [agents, setAgents] = useState<RegisteredAgent[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const [ov, ag] = await Promise.all([
        api.getConnectivityOverview(),
        api.listAgents(),
      ]);
      setOverview(ov);
      setAgents(ag);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load connection overview");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    load();
  }, [load]);

  const activeAgents = agents.filter((a) => a.status === "active").length;
  const mcpConfigSnippet = JSON.stringify(
    {
      mcpServers: {
        Agecon: {
          command: "cargo",
          args: ["run", "--bin", "Agecon_mcp"],
        },
      },
    },
    null,
    2
  );

  if (loading) return <LoadingState label="Loading agent connection status..." />;

  return (
    <div className="space-y-6">
      <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3">
        <div>
          <h1 className="text-[18px] font-semibold tracking-tight text-[var(--text-primary)]">
            Agent Connections
          </h1>
          <p className="text-[13px] text-[var(--text-secondary)] mt-0.5">
            Connect external AI agents via authenticated REST API or Model Context Protocol (MCP).
          </p>
        </div>

        <div className="flex items-center gap-2">
          <Link
            href="/agents"
            className="inline-flex items-center gap-1.5 h-8 px-3 rounded-md border border-[var(--border-hairline)] bg-[var(--bg-surface)] hover:border-[var(--border-strong)] text-[12.5px] font-medium"
          >
            <KeyRound className="h-3.5 w-3.5 text-[var(--text-tertiary)]" />
            Manage API Keys
          </Link>
          <Link
            href="/agent/testing"
            className="inline-flex items-center gap-1.5 h-8 px-3 rounded-md bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-white text-[12.5px] font-medium"
          >
            Open Playground
          </Link>
        </div>
      </div>

      {error && <ErrorBanner message={error} onRetry={load} />}

      {/* Identity & Authorization Status Strip */}
      <div className="grid grid-cols-1 sm:grid-cols-3 gap-3">
        <div className="infra-surface p-4 space-y-1">
          <div className="flex items-center justify-between text-[12px] text-[var(--text-secondary)]">
            <span>Agent API Gateway</span>
            <Network className="h-3.5 w-3.5 text-[var(--text-tertiary)]" />
          </div>
          <div className="pt-1 flex items-center justify-between">
            <Badge
              variant={overview?.agent_api_status === "operational" ? "success" : "warning"}
              label={overview?.agent_api_status || "unknown"}
            />
            <span className="text-[11.5px] font-mono text-[var(--text-tertiary)]">
              V2 + V3 + V4
            </span>
          </div>
        </div>

        <div className="infra-surface p-4 space-y-1">
          <div className="flex items-center justify-between text-[12px] text-[var(--text-secondary)]">
            <span>Agent Identity & Auth</span>
            <ShieldCheck className="h-3.5 w-3.5 text-[var(--text-tertiary)]" />
          </div>
          <div className="pt-1 flex items-baseline justify-between">
            <span className="text-[18px] font-semibold font-mono tabular-nums">
              {activeAgents} active
            </span>
            <span className="text-[11.5px] text-[var(--text-tertiary)]">
              SHA-256 key auth
            </span>
          </div>
        </div>

        <div className="infra-surface p-4 space-y-1">
          <div className="flex items-center justify-between text-[12px] text-[var(--text-secondary)]">
            <span>Accessible Businesses</span>
            <Cpu className="h-3.5 w-3.5 text-[var(--text-tertiary)]" />
          </div>
          <div className="pt-1 flex items-baseline justify-between">
            <span className="text-[18px] font-semibold font-mono tabular-nums">
              {overview?.total_approved_businesses ?? 0} approved
            </span>
            <span className="text-[11.5px] text-[var(--text-tertiary)]">
              <span className="font-mono">{overview?.total_discoverable_businesses ?? 0}</span> public
            </span>
          </div>
        </div>
      </div>

      {/* Integration Methods: REST vs MCP */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-5">
        {/* REST Connection */}
        <div className="infra-surface p-5 space-y-4">
          <div className="flex items-center justify-between">
            <div>
              <h2 className="text-[14px] font-semibold text-[var(--text-primary)]">
                REST API Integration
              </h2>
              <p className="text-[12.5px] text-[var(--text-secondary)] mt-0.5">
                Standard JSON over HTTP with Bearer or <code className="font-mono">X-Agent-Key</code> auth.
              </p>
            </div>
            <a
              href={`${API_BASE_URL}/docs`}
              target="_blank"
              rel="noreferrer"
              className="inline-flex items-center gap-1 text-[12px] text-[var(--accent)] hover:underline"
            >
              OpenAPI <ExternalLink className="h-3 w-3" />
            </a>
          </div>

          <div className="space-y-2">
            <div className="text-[11.5px] font-medium text-[var(--text-secondary)]">
              Base URL
            </div>
            <div className="infra-elevated px-3 py-2 flex items-center justify-between gap-2">
              <code className="text-[12px] font-mono text-[var(--text-primary)] truncate">
                {API_BASE_URL}
              </code>
              <CopyButton value={API_BASE_URL} toastMessage="Base URL copied" />
            </div>
          </div>

          <div className="space-y-2">
            <div className="text-[11.5px] font-medium text-[var(--text-secondary)]">
              Example Authenticated Request
            </div>
            <div className="infra-elevated p-3 space-y-2">
              <pre className="text-[11.5px] font-mono text-[var(--text-primary)] overflow-x-auto">
{`curl -H "X-Agent-Key: agl_live_..." \\
  ${API_BASE_URL}/api/agent/requests`}
              </pre>
              <div className="flex justify-end">
                <CopyButton
                  value={`curl -H "X-Agent-Key: agl_live_..." ${API_BASE_URL}/api/agent/requests`}
                  toastMessage="cURL command copied"
                />
              </div>
            </div>
          </div>
        </div>

        {/* MCP Connection */}
        <div className="infra-surface p-5 space-y-4">
          <div className="flex items-center justify-between">
            <div>
              <h2 className="text-[14px] font-semibold text-[var(--text-primary)]">
                MCP Server (rmcp)
              </h2>
              <p className="text-[12.5px] text-[var(--text-secondary)] mt-0.5">
                Expose {overview?.mcp_tools.length ?? 10} structured tools directly to MCP-compatible AI clients.
              </p>
            </div>
            <Badge variant="info" label={overview?.mcp_transport || "stdio"} dot={false} />
          </div>

          <div className="space-y-2">
            <div className="text-[11.5px] font-medium text-[var(--text-secondary)]">
              Launch Command
            </div>
            <div className="infra-elevated px-3 py-2 flex items-center justify-between gap-2">
              <code className="text-[12px] font-mono text-[var(--text-primary)] truncate">
                {overview?.mcp_command || "cargo run --bin Agecon_mcp"}
              </code>
              <CopyButton
                value={overview?.mcp_command || "cargo run --bin Agecon_mcp"}
                toastMessage="MCP command copied"
              />
            </div>
          </div>

          <div className="space-y-2">
            <div className="text-[11.5px] font-medium text-[var(--text-secondary)]">
              Client Configuration
            </div>
            <div className="infra-elevated p-3 space-y-2">
              <pre className="text-[11.5px] font-mono text-[var(--text-primary)] overflow-x-auto">
                {mcpConfigSnippet}
              </pre>
              <div className="flex justify-end">
                <CopyButton value={mcpConfigSnippet} toastMessage="MCP config copied" />
              </div>
            </div>
          </div>
        </div>
      </div>

      {/* Recent Connection Activity */}
      <section className="space-y-2.5">
        <div className="flex items-center justify-between">
          <h2 className="text-[13px] font-semibold text-[var(--text-primary)]">
            Recent Connection Activity
          </h2>
          <Link
            href="/agent/activity"
            className="inline-flex items-center gap-1 text-[12px] text-[var(--accent)] hover:underline"
          >
            Full audit log <ArrowUpRight className="h-3 w-3" />
          </Link>
        </div>

        <div className="infra-surface overflow-x-auto">
          {!overview || overview.recent_activity.length === 0 ? (
            <div className="p-8 text-center text-[12.5px] text-[var(--text-secondary)]">
              No connection activity recorded yet.
            </div>
          ) : (
            <table className="w-full text-left border-collapse">
              <thead>
                <tr className="border-b border-[var(--border-hairline)] text-[11.5px] text-[var(--text-tertiary)]">
                  <th className="py-2.5 px-4 font-medium">Interface</th>
                  <th className="py-2.5 px-4 font-medium">Endpoint / Tool</th>
                  <th className="py-2.5 px-4 font-medium">Outcome</th>
                  <th className="py-2.5 px-4 font-medium">Status</th>
                  <th className="py-2.5 px-4 font-medium text-right">Time</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-[var(--border-hairline)] text-[12.5px]">
                {overview.recent_activity.slice(0, 8).map((log) => (
                  <tr key={log.id} className="hover:bg-[var(--bg-surface-hover)]">
                    <td className="py-2.5 px-4 text-[12px] text-[var(--text-secondary)]">
                      {log.interface_type}
                    </td>
                    <td className="py-2.5 px-4 font-mono text-[var(--text-primary)]">
                      {log.endpoint_or_tool}
                    </td>
                    <td className="py-2.5 px-4">
                      <Badge
                        variant={
                          log.outcome === "success"
                            ? "success"
                            : log.outcome === "rejected" || log.outcome === "rate_limited"
                            ? "warning"
                            : "error"
                        }
                        label={log.outcome}
                      />
                    </td>
                    <td className="py-2.5 px-4 font-mono text-[var(--text-secondary)]">
                      {log.status_code}
                    </td>
                    <td className="py-2.5 px-4 text-right font-mono text-[11.5px] text-[var(--text-tertiary)]">
                      {new Date(log.created_at).toLocaleString()}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </div>
      </section>
    </div>
  );
}
