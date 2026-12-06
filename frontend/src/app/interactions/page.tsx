"use client";

import Link from "next/link";
import { useCallback, useEffect, useState } from "react";
import { ChevronLeft, ChevronRight, Inbox, RefreshCw } from "lucide-react";
import { api } from "@/lib/api";
import type { AgentRequestItem, BusinessSummary } from "@/types/agentlayer";
import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { Select } from "@/components/ui/Input";
import { EmptyState, ErrorBanner, LoadingState } from "@/components/ui/States";
import { Tabs } from "@/components/ui/Tabs";
import { requestStatusVariant } from "@/components/StatusBadge";

const STATUS_TABS = [
  { value: "", label: "All" },
  { value: "submitted", label: "Submitted" },
  { value: "under_review", label: "Under Review" },
  { value: "accepted", label: "Accepted" },
  { value: "answered", label: "Answered" },
  { value: "rejected", label: "Rejected" },
  { value: "closed", label: "Closed" },
];

export default function IncomingRequestsPage() {
  const [requests, setRequests] = useState<AgentRequestItem[]>([]);
  const [businesses, setBusinesses] = useState<BusinessSummary[]>([]);
  const [statusFilter, setStatusFilter] = useState("");
  const [businessFilter, setBusinessFilter] = useState("");
  const [page, setPage] = useState(1);
  const [total, setTotal] = useState(0);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const pageSize = 15;

  const load = useCallback(async () => {
    setError(null);
    try {
      const res = await api.listIncomingRequests({
        status: statusFilter || undefined,
        business_id: businessFilter || undefined,
        page,
        page_size: pageSize,
      });
      setRequests(res.items);
      setTotal(res.total);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load incoming requests");
    } finally {
      setLoading(false);
    }
  }, [statusFilter, businessFilter, page]);

  useEffect(() => {
    api.listBusinesses().then(setBusinesses).catch(() => {});
  }, []);

  useEffect(() => {
    setLoading(true);
    load();
    const timer = setInterval(load, 15000);
    return () => clearInterval(timer);
  }, [load]);

  const totalPages = Math.max(1, Math.ceil(total / pageSize));

  return (
    <div className="space-y-5">
      <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3">
        <div>
          <h1 className="text-[18px] font-semibold tracking-tight text-[var(--text-primary)]">
            Incoming Requests
          </h1>
          <p className="text-[13px] text-[var(--text-secondary)] mt-0.5">
            Review, approve, reject, and respond to structured requests from authorized external agents.
          </p>
        </div>

        <div className="flex items-center gap-2">
          <div className="w-52">
            <Select
              value={businessFilter}
              onChange={(e) => {
                setBusinessFilter(e.target.value);
                setPage(1);
              }}
            >
              <option value="">All Businesses</option>
              {businesses.map((b) => (
                <option key={b.id} value={b.id}>
                  {b.name || b.website_url}
                </option>
              ))}
            </Select>
          </div>
          <Button variant="secondary" size="sm" onClick={load} loading={loading}>
            {!loading && <RefreshCw className="h-3.5 w-3.5" />}
            Refresh
          </Button>
        </div>
      </div>

      <Tabs
        options={STATUS_TABS}
        value={statusFilter}
        onChange={(v) => {
          setStatusFilter(v);
          setPage(1);
        }}
      />

      {error && <ErrorBanner message={error} onRetry={load} />}

      {loading ? (
        <LoadingState label="Loading incoming requests..." />
      ) : requests.length === 0 ? (
        <EmptyState
          icon={<Inbox className="h-6 w-6" />}
          title="No incoming requests"
          description="Structured requests submitted by external agents to your enabled capabilities will appear here."
          action={
            <Link
              href="/agent/testing"
              className="inline-flex items-center justify-center gap-1.5 py-2 px-4 leading-none rounded-full bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-[var(--accent-ink)] text-[12.5px] font-medium"
            >
              Test in API Playground
            </Link>
          }
        />
      ) : (
        <div className="infra-surface overflow-hidden">
          <div className="overflow-x-auto">
            <table className="w-full text-left border-collapse">
              <thead>
                <tr className="border-b border-[var(--border-hairline)] text-[11.5px] text-[var(--text-tertiary)]">
                  <th className="py-2.5 px-4 font-medium">Status</th>
                  <th className="py-2.5 px-4 font-medium">Request Type</th>
                  <th className="py-2.5 px-4 font-medium">Requesting Agent</th>
                  <th className="py-2.5 px-4 font-medium">Business</th>
                  <th className="py-2.5 px-4 font-medium">Submitted</th>
                  <th className="py-2.5 px-4 font-medium text-right">Action</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-[var(--border-hairline)] text-[12.5px]">
                {requests.map((req) => (
                  <tr
                    key={req.id}
                    className="hover:bg-[var(--bg-surface-hover)] transition-colors"
                  >
                    <td className="py-3 px-4">
                      <Badge
                        variant={requestStatusVariant(req.status)}
                        label={req.status.replace("_", " ")}
                      />
                    </td>
                    <td className="py-3 px-4">
                      <div className="font-medium text-[var(--text-primary)]">
                        {req.capability_name}
                      </div>
                      <div className="text-[11px] font-mono text-[var(--text-tertiary)]">
                        {req.request_type}
                      </div>
                    </td>
                    <td className="py-3 px-4 text-[var(--text-secondary)]">
                      {req.agent_name}
                    </td>
                    <td className="py-3 px-4 text-[var(--text-secondary)]">
                      {req.business_name}
                    </td>
                    <td className="py-3 px-4 font-mono text-[11.5px] text-[var(--text-tertiary)] whitespace-nowrap">
                      {new Date(req.created_at).toLocaleString()}
                    </td>
                    <td className="py-3 px-4 text-right">
                      <Link
                        href={`/interactions/${req.id}`}
                        className="text-[12.5px] font-medium text-[var(--accent)] hover:underline"
                      >
                        Review
                      </Link>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>

          {total > pageSize && (
            <div className="flex items-center justify-between px-4 py-2.5 border-t border-[var(--border-hairline)] text-[12px] text-[var(--text-secondary)]">
              <span className="font-mono">
                Page {page} of {totalPages} ({total} total)
              </span>
              <div className="flex items-center gap-1.5">
                <Button
                  variant="secondary"
                  size="sm"
                  disabled={page <= 1}
                  onClick={() => setPage((p) => Math.max(1, p - 1))}
                >
                  <ChevronLeft className="h-3.5 w-3.5" />
                </Button>
                <Button
                  variant="secondary"
                  size="sm"
                  disabled={page >= totalPages}
                  onClick={() => setPage((p) => Math.min(totalPages, p + 1))}
                >
                  <ChevronRight className="h-3.5 w-3.5" />
                </Button>
              </div>
            </div>
          )}
        </div>
      )}
    </div>
  );
}
