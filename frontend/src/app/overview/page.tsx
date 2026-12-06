"use client";

import Link from "next/link";
import { useCallback, useEffect, useState } from "react";
import {
  ArrowRight,
  ArrowUpRight,
  Check,
  Clock,
  Globe,
  Inbox,
  RefreshCw,
} from "lucide-react";
import { api } from "@/lib/api";
import type {
  AgentActivityLog,
  AgentRequestItem,
  DashboardSummary,
  InteractionAnalytics,
  RegisteredAgent,
} from "@/types/agentlayer";
import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { EmptyState, ErrorBanner, LoadingState } from "@/components/ui/States";
import { requestStatusVariant } from "@/components/StatusBadge";

export default function OverviewPage() {
  const [dashboard, setDashboard] = useState<DashboardSummary | null>(null);
  const [agents, setAgents] = useState<RegisteredAgent[]>([]);
  const [analytics, setAnalytics] = useState<InteractionAnalytics | null>(null);
  const [recentRequests, setRecentRequests] = useState<AgentRequestItem[]>([]);
  const [activity, setActivity] = useState<AgentActivityLog[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const [dash, agentList, stats, reqList, logs] = await Promise.all([
        api.getDashboard(),
        api.listAgents(),
        api.getInteractionAnalytics(),
        api.listIncomingRequests({ page: 1, page_size: 6 }),
        api.getConnectivityActivity(),
      ]);
      setDashboard(dash);
      setAgents(agentList);
      setAnalytics(stats);
      setRecentRequests(reqList.items);
      setActivity(logs.slice(0, 6));
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load overview");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    load();
  }, [load]);

  const activeAgents = agents.filter((a) => a.status === "active").length;
  const totalApiCalls = agents.reduce((acc, a) => acc + (a.request_count || 0), 0);
  const approvedBusinesses =
    dashboard?.businesses.filter((b) => b.is_approved).length ?? 0;
  const pendingCount = analytics?.pending_requests ?? 0;

  return (
    <div className="space-y-8">
      {/* Calm Dusk Header */}
      <div className="flex flex-col sm:flex-row sm:items-end sm:justify-between gap-4">
        <div className="space-y-1">
          <h1 className="text-[24px] sm:text-[28px] font-medium tracking-tight text-[var(--text-primary)]">
            Agent-ready operations, in one place.
          </h1>
          <p className="text-[14px] text-[var(--text-secondary)]">
            Verified business profiles, active agent credentials, and incoming requests awaiting review.
          </p>
        </div>

        <div className="flex items-center gap-2.5 shrink-0">
          <Button variant="secondary" size="sm" onClick={load} loading={loading}>
            {!loading && <RefreshCw className="h-3.5 w-3.5" />}
            Refresh
          </Button>
          <Link
            href="/agent/testing"
            className="inline-flex items-center justify-center gap-1.5 py-2 px-4 leading-none rounded-full bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-[var(--accent-ink)] text-[12.5px] font-medium transition-colors shadow-[inset_0_1px_0_oklch(100%_0_0_/_0.30)]"
          >
            Open Playground
          </Link>
        </div>
      </div>

      {error && <ErrorBanner message={error} onRetry={load} />}

      {/* Dusk Ruled Tally (one white card with thin dividers, first card highlighted with --primary-soft) */}
      <div className="dusk-panel overflow-hidden grid grid-cols-2 lg:grid-cols-4 divide-y lg:divide-y-0 lg:divide-x divide-[var(--card-border)]">
        <Link
          href="/businesses"
          className="p-4 sm:p-5 bg-[var(--primary-soft)] hover:opacity-90 transition-opacity block"
        >
          <div className="text-[12.5px] font-medium text-[var(--primary)]">Businesses</div>
          <div className="mt-1.5 flex items-baseline gap-2">
            <span className="text-[26px] font-medium tabular-nums text-[var(--text-primary)]">
              {loading ? "â€”" : dashboard?.total_profiles_created ?? 0}
            </span>
            <span className="text-[12px] text-[var(--text-secondary)]">
              {approvedBusinesses} approved
            </span>
          </div>
        </Link>

        <Link
          href="/agents"
          className="p-4 sm:p-5 hover:bg-[var(--bg-surface-hover)] transition-colors block"
        >
          <div className="text-[12.5px] text-[var(--text-tertiary)]">Connected agents</div>
          <div className="mt-1.5 flex items-baseline gap-2">
            <span className="text-[26px] font-medium tabular-nums text-[var(--text-primary)]">
              {loading ? "â€”" : activeAgents}
            </span>
            <span className="text-[12px] text-[var(--text-secondary)]">
              {agents.length} registered
            </span>
          </div>
        </Link>

        <Link
          href="/interactions"
          className="p-4 sm:p-5 hover:bg-[var(--bg-surface-hover)] transition-colors block"
        >
          <div className="text-[12.5px] text-[var(--text-tertiary)]">Incoming requests</div>
          <div className="mt-1.5 flex items-baseline gap-2">
            <span className="text-[26px] font-medium tabular-nums text-[var(--text-primary)]">
              {loading ? "â€”" : analytics?.total_requests ?? 0}
            </span>
            <span className="text-[12px] text-[var(--accent-2)] font-medium">
              {pendingCount} open
            </span>
          </div>
        </Link>

        <Link
          href="/agent/activity"
          className="p-4 sm:p-5 hover:bg-[var(--bg-surface-hover)] transition-colors block"
        >
          <div className="text-[12.5px] text-[var(--text-tertiary)]">Authenticated calls</div>
          <div className="mt-1.5 flex items-baseline gap-2">
            <span className="text-[26px] font-medium tabular-nums text-[var(--text-primary)]">
              {loading ? "â€”" : totalApiCalls}
            </span>
            <span className="text-[12px] text-[var(--text-secondary)]">
              {dashboard?.total_websites_analyzed ?? 0} scanned
            </span>
          </div>
        </Link>
      </div>

      {/* Main Dusk Panel: Recent Agent Requests (matching "Last night's run" in dusk.jpg) */}
      <section className="dusk-panel p-5 sm:p-6 space-y-4">
        <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-2">
          <div>
            <h2 className="text-[16px] font-medium text-[var(--text-primary)]">
              Recent agent interactions
            </h2>
            <p className="text-[12.5px] text-[var(--text-tertiary)]">
              Structured requests routed through REST and MCP
            </p>
          </div>
          <Link
            href="/interactions"
            className="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-[var(--accent-soft)] text-[var(--accent)] text-[12px] font-medium self-start sm:self-auto"
          >
            <span>{analytics?.total_requests ?? 0} total requests</span>
            <ArrowUpRight className="h-3 w-3" />
          </Link>
        </div>

        {loading ? (
          <LoadingState label="Loading recent requestsâ€¦" />
        ) : recentRequests.length === 0 ? (
          <EmptyState
            icon={<Inbox className="h-6 w-6" />}
            title="No interaction requests yet"
            description="Enable a capability on an approved business and send a test request from API Playground."
            action={
              <Link
                href="/agent/testing"
                className="inline-flex items-center justify-center gap-1.5 py-2 px-4 leading-none rounded-full bg-[var(--accent)] text-[var(--accent-ink)] text-[12.5px] font-medium"
              >
                Open Playground
              </Link>
            }
          />
        ) : (
          <div className="divide-y divide-[var(--border-hairline)]">
            {recentRequests.map((req) => {
              const isOpen = req.status === "submitted" || req.status === "under_review";
              const isDone = req.status === "accepted" || req.status === "answered";
              const initial = (req.business_name || req.agent_name || "A")
                .charAt(0)
                .toUpperCase();

              return (
                <Link
                  key={req.id}
                  href={`/interactions/${req.id}`}
                  className="py-3 flex items-center justify-between gap-4 hover:bg-[var(--bg-surface-hover)] -mx-2 px-2 rounded-lg transition-colors"
                >
                  <div className="flex items-center gap-3 min-w-0">
                    <span className="dusk-initial">{initial}</span>
                    <div className="min-w-0">
                      <div className="text-[13.5px] font-medium text-[var(--text-primary)] truncate">
                        {req.business_name}: {req.capability_name}
                      </div>
                      <div className="text-[12px] text-[var(--text-tertiary)] truncate">
                        via {req.agent_name}
                      </div>
                    </div>
                  </div>

                  <div className="flex items-center gap-4 shrink-0">
                    {isDone ? (
                      <span className="inline-flex items-center gap-1 text-[12.5px] text-[var(--accent)] font-medium">
                        <Check className="h-3.5 w-3.5" />
                        {req.status === "answered" ? "Answered" : "Accepted"}
                      </span>
                    ) : isOpen ? (
                      <span className="inline-flex items-center gap-1.5 text-[12.5px] text-[var(--accent-2)] font-medium">
                        <Clock className="h-3.5 w-3.5" />
                        {req.status === "under_review" ? "Under review" : "Open"}
                      </span>
                    ) : (
                      <Badge
                        variant={requestStatusVariant(req.status)}
                        label={req.status}
                      />
                    )}
                    <span className="hidden sm:inline text-[12.5px] tabular-nums text-[var(--text-tertiary)]">
                      {new Date(req.created_at).toLocaleDateString()}
                    </span>
                  </div>
                </Link>
              );
            })}
          </div>
        )}

        {/* Dusk Apricot Action Strip for Pending Requests */}
        {pendingCount > 0 && (
          <Link
            href="/interactions"
            className="dusk-apricot-strip px-4 py-2.5 flex items-center justify-between gap-3 text-[13px] font-medium hover:opacity-90 transition-opacity"
          >
            <span>
              {pendingCount} pending request{pendingCount === 1 ? "" : "s"} awaiting business review
            </span>
            <span className="inline-flex items-center gap-1 shrink-0">
              Review <ArrowRight className="h-3.5 w-3.5" />
            </span>
          </Link>
        )}
      </section>

      {/* Two-Column Ruled Section (matching "Matched by morning" in dusk.jpg) */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
        {/* Left: Ruled Business List */}
        <section className="space-y-3">
          <div className="flex items-center justify-between">
            <h2 className="text-[15px] font-medium text-[var(--text-primary)]">
              Verified businesses
            </h2>
            <Link
              href="/businesses"
              className="text-[12.5px] text-[var(--accent)] hover:underline"
            >
              Manage all
            </Link>
          </div>

          <div className="dusk-panel divide-y divide-[var(--border-hairline)]">
            {!dashboard || dashboard.businesses.length === 0 ? (
              <div className="p-6 text-center space-y-2">
                <Globe className="h-5 w-5 mx-auto text-[var(--text-tertiary)]" />
                <p className="text-[13px] text-[var(--text-secondary)]">
                  No businesses onboarded yet.
                </p>
              </div>
            ) : (
              dashboard.businesses.slice(0, 5).map((b) => (
                <Link
                  key={b.id}
                  href={`/businesses/${b.id}`}
                  className="px-4 py-3 flex items-center justify-between gap-3 hover:bg-[var(--bg-surface-hover)] transition-colors"
                >
                  <div className="flex items-center gap-3 min-w-0">
                    <span className="dusk-initial">
                      {(b.name || b.website_url).charAt(0).toUpperCase()}
                    </span>
                    <div className="min-w-0">
                      <div className="text-[13.5px] font-medium text-[var(--text-primary)] truncate">
                        {b.name || b.website_url}
                      </div>
                      <div className="text-[12px] text-[var(--text-tertiary)] truncate">
                        {b.industry || b.website_url}
                      </div>
                    </div>
                  </div>
                  <Badge
                    variant={b.is_approved ? "info" : "warning"}
                    label={b.is_approved ? "Approved" : "Draft"}
                  />
                </Link>
              ))
            )}
          </div>
        </section>

        {/* Right: Recent API / MCP Activity Panel */}
        <section className="space-y-3">
          <div className="flex items-center justify-between">
            <h2 className="text-[15px] font-medium text-[var(--text-primary)]">
              Recent REST & MCP activity
            </h2>
            <Link
              href="/agent/activity"
              className="text-[12.5px] text-[var(--accent)] hover:underline"
            >
              View logs
            </Link>
          </div>

          <div className="dusk-panel divide-y divide-[var(--border-hairline)]">
            {activity.length === 0 ? (
              <div className="p-6 text-center text-[13px] text-[var(--text-secondary)]">
                No REST or MCP activity recorded yet.
              </div>
            ) : (
              activity.map((log) => (
                <div
                  key={log.id}
                  className="px-4 py-3 flex items-center justify-between gap-3 text-[12.5px]"
                >
                  <div className="min-w-0">
                    <div className="font-mono text-[var(--text-primary)] truncate">
                      {log.endpoint_or_tool}
                    </div>
                    <div className="text-[11.5px] text-[var(--text-tertiary)] mt-0.5">
                      {log.interface_type} Â· {new Date(log.created_at).toLocaleTimeString()}
                    </div>
                  </div>
                  <Badge
                    variant={
                      log.status_code >= 200 && log.status_code < 300
                        ? "success"
                        : log.status_code === 401 || log.status_code === 403 || log.status_code === 429
                        ? "warning"
                        : "error"
                    }
                    label={`HTTP ${log.status_code}`}
                  />
                </div>
              ))
            )}
          </div>
        </section>
      </div>
    </div>
  );
}
