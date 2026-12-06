"use client";

import { useCallback, useEffect, useMemo, useState } from "react";
import { Activity, RefreshCw } from "lucide-react";
import { api } from "@/lib/api";
import type { AgentActivityLog } from "@/types/agentlayer";
import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { Select } from "@/components/ui/Input";
import { EmptyState, LoadingState } from "@/components/ui/States";

export default function ActivityLogsPage() {
  const [logs, setLogs] = useState<AgentActivityLog[]>([]);
  const [loading, setLoading] = useState(true);
  const [iface, setIface] = useState<"all" | "rest" | "mcp">("all");

  const load = useCallback(() => {
    setLoading(true);
    api
      .getConnectivityActivity()
      .then(setLogs)
      .finally(() => setLoading(false));
  }, []);

  useEffect(() => {
    load();
  }, [load]);

  const filtered = useMemo(
    () => (iface === "all" ? logs : logs.filter((l) => l.interface_type === iface)),
    [logs, iface]
  );

  return (
    <div className="space-y-5">
      <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3">
        <div>
          <h1 className="text-[18px] font-semibold tracking-tight text-[var(--text-primary)]">
            Activity Logs
          </h1>
          <p className="text-[13px] text-[var(--text-secondary)] mt-0.5">
            Audit stream of external REST API and MCP tool invocations.
          </p>
        </div>

        <div className="flex items-center gap-2">
          <div className="w-36">
            <Select
              value={iface}
              onChange={(e) => setIface(e.target.value as "all" | "rest" | "mcp")}
            >
              <option value="all">All Interfaces</option>
              <option value="rest">REST Only</option>
              <option value="mcp">MCP Only</option>
            </Select>
          </div>
          <Button variant="secondary" size="sm" onClick={load} loading={loading}>
            {!loading && <RefreshCw className="h-3.5 w-3.5" />}
            Refresh
          </Button>
        </div>
      </div>

      {loading ? (
        <LoadingState label="Loading activity logs..." />
      ) : filtered.length === 0 ? (
        <EmptyState
          icon={<Activity className="h-6 w-6" />}
          title="No activity recorded"
          description="External agent REST and MCP requests will appear here with status codes and outcomes."
        />
      ) : (
        <div className="infra-surface overflow-x-auto">
          <table className="w-full text-left border-collapse">
            <thead>
              <tr className="border-b border-[var(--border-hairline)] text-[11.5px] text-[var(--text-tertiary)]">
                <th className="py-2.5 px-4 font-medium">Interface</th>
                <th className="py-2.5 px-4 font-medium">Endpoint / Tool</th>
                <th className="py-2.5 px-4 font-medium">Outcome</th>
                <th className="py-2.5 px-4 font-medium">Status</th>
                <th className="py-2.5 px-4 font-medium text-right">Timestamp</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-[var(--border-hairline)] text-[12.5px]">
              {filtered.map((log) => (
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
                  <td className="py-2.5 px-4 text-right font-mono text-[11.5px] text-[var(--text-tertiary)] tabular-nums">
                    {new Date(log.created_at).toLocaleString()}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
