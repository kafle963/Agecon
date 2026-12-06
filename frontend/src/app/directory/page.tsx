"use client";

import Link from "next/link";
import { useCallback, useEffect, useState } from "react";
import { ChevronRight, Globe, Search } from "lucide-react";
import { api } from "@/lib/api";
import type { AgentBusinessListResponse } from "@/types/agentlayer";

export default function DirectoryPage() {
  const [data, setData] = useState<AgentBusinessListResponse | null>(null);
  const [q, setQ] = useState("");
  const [industry, setIndustry] = useState("");
  const [service, setService] = useState("");
  const [page, setPage] = useState(1);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const res = await api.getDirectory({
        page,
        page_size: 12,
        q: q || undefined,
        industry: industry || undefined,
        service: service || undefined,
      });
      setData(res);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load directory");
    } finally {
      setLoading(false);
    }
  }, [page, q, industry, service]);

  useEffect(() => {
    load();
  }, [load]);

  const totalPages = data ? Math.max(1, Math.ceil(data.total / data.page_size)) : 1;

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-[22px] font-semibold tracking-tight text-[var(--text-primary)]">
          Public Business Directory
        </h1>
        <p className="text-[13.5px] text-[var(--text-secondary)] mt-0.5">
          Approved businesses that explicitly opted into public AI agent discovery.
        </p>
      </div>

      {/* Filters */}
      <form
        onSubmit={(e) => {
          e.preventDefault();
          setPage(1);
          load();
        }}
        className="mac-surface p-4 grid grid-cols-1 sm:grid-cols-4 gap-3"
      >
        <div className="relative sm:col-span-2">
          <Search className="h-3.5 w-3.5 text-[var(--text-tertiary)] absolute left-3 top-1/2 -translate-y-1/2" />
          <input
            placeholder="Search business name or description..."
            value={q}
            onChange={(e) => setQ(e.target.value)}
            className="mac-input w-full pl-8 pr-3 py-2"
          />
        </div>
        <input
          placeholder="Filter by industry"
          value={industry}
          onChange={(e) => setIndustry(e.target.value)}
          className="mac-input px-3 py-2"
        />
        <input
          placeholder="Filter by service"
          value={service}
          onChange={(e) => setService(e.target.value)}
          className="mac-input px-3 py-2"
        />
      </form>

      {error && (
        <div className="rounded-xl border border-[var(--danger-border)] bg-[var(--danger-soft)] p-4 text-[13px] text-[var(--danger)]">
          {error}
        </div>
      )}

      {/* Results */}
      {loading ? (
        <div className="dusk-panel p-10 text-center text-[13px] text-[var(--text-secondary)]">
          Loading directory...
        </div>
      ) : !data || data.items.length === 0 ? (
        <div className="dusk-panel p-10 text-center">
          <p className="text-sm font-medium text-[var(--text-primary)]">
            No publicly discoverable businesses found
          </p>
          <p className="text-xs text-[var(--text-secondary)] mt-1">
            Businesses appear here only when both approved and marked publicly discoverable.
          </p>
        </div>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
          {data.items.map((biz) => {
            const initials = (biz.name || "B")
              .split(/\s+/)
              .slice(0, 2)
              .map((w) => w[0]?.toUpperCase() || "")
              .join("");
            return (
              <Link
                key={biz.id}
                href={`/directory/${biz.slug || biz.id}`}
                className="dusk-panel dusk-panel-interactive p-5 flex flex-col justify-between gap-4"
              >
                <div className="space-y-2.5">
                  <div className="flex items-start justify-between gap-3">
                    <div className="flex items-center gap-3 min-w-0">
                      <span className="dusk-initial">{initials}</span>
                      <div className="min-w-0">
                        <div className="text-[14px] font-semibold text-[var(--text-primary)] truncate">
                          {biz.name}
                        </div>
                        {biz.industry && (
                          <span className="inline-block mt-0.5 text-[11px] px-2 py-0.5 rounded-full bg-[var(--primary-soft)] text-[var(--primary)] font-medium">
                            {biz.industry}
                          </span>
                        )}
                      </div>
                    </div>
                    <span className="shrink-0 text-[11px] px-2 py-0.5 rounded-full bg-[var(--success-soft)] text-[var(--success)] border border-[var(--success-border)] font-medium">
                      Verified
                    </span>
                  </div>
                  {biz.description && (
                    <p className="text-xs text-[var(--text-secondary)] line-clamp-2">
                      {biz.description}
                    </p>
                  )}
                </div>

                <div className="pt-3 border-t border-[var(--card-border)] flex items-center justify-between gap-2">
                  <p className="text-[11px] font-mono text-[var(--text-tertiary)] flex items-center gap-1 truncate">
                    <Globe className="h-3 w-3 shrink-0" />
                    <span className="truncate">{biz.website_url}</span>
                  </p>
                  <ChevronRight className="h-4 w-4 text-[var(--text-tertiary)] shrink-0" />
                </div>
              </Link>
            );
          })}
        </div>
      )}

      {/* Pagination */}
      {data && data.total > 0 && (
        <div className="flex items-center justify-between text-xs text-[var(--text-secondary)]">
          <span>
            Page {data.page} of {totalPages} ({data.total} total)
          </span>
          <div className="flex items-center gap-2">
            <button
              type="button"
              disabled={page <= 1}
              onClick={() => setPage((p) => Math.max(1, p - 1))}
              className="px-3 py-1.5 rounded-lg bg-[var(--bg-surface)] border border-[var(--border-hairline)] disabled:opacity-40 cursor-pointer"
            >
              Previous
            </button>
            <button
              type="button"
              disabled={page >= totalPages}
              onClick={() => setPage((p) => p + 1)}
              className="px-3 py-1.5 rounded-lg bg-[var(--bg-surface)] border border-[var(--border-hairline)] disabled:opacity-40 cursor-pointer"
            >
              Next
            </button>
          </div>
        </div>
      )}
    </div>
  );
}
