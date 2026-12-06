"use client";

import { useEffect, useState } from "react";
import { BarChart3 } from "lucide-react";
import { api } from "@/lib/api";
import type { BusinessSummary, InteractionAnalytics } from "@/types/agentlayer";

export default function InteractionAnalyticsPage() {
  const [businesses, setBusinesses] = useState<BusinessSummary[]>([]);
  const [selectedBusinessId, setSelectedBusinessId] = useState("");
  const [stats, setStats] = useState<InteractionAnalytics | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api.listBusinesses().then(setBusinesses).catch(() => {});
  }, []);

  useEffect(() => {
    setLoading(true);
    setError(null);
    api
      .getInteractionAnalytics(selectedBusinessId || undefined)
      .then(setStats)
      .catch((err) => setError(err instanceof Error ? err.message : "Failed to load analytics"))
      .finally(() => setLoading(false));
  }, [selectedBusinessId]);

  const maxDaily = Math.max(1, ...(stats?.daily_volume.map((d) => d.count) || [1]));

  return (
    <div className="space-y-6">
      <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3">
        <div>
          <h1 className="text-[22px] font-semibold tracking-tight text-[var(--text-primary)]">
            Interaction Analytics
          </h1>
          <p className="text-[13.5px] text-[var(--text-secondary)] mt-0.5">
            Lightweight overview of incoming agent requests, response outcomes, and popular capabilities.
          </p>
        </div>

        <select
          value={selectedBusinessId}
          onChange={(e) => setSelectedBusinessId(e.target.value)}
          className="mac-input px-3 py-2 text-[13px] min-w-[220px]"
        >
          <option value="">All Businesses</option>
          {businesses.map((b) => (
            <option key={b.id} value={b.id}>
              {b.name || b.website_url}
            </option>
          ))}
        </select>
      </div>

      {error && (
        <div className="mac-surface p-4 text-[13px] text-[var(--danger)]">
          {error}
        </div>
      )}

      {loading || !stats ? (
        <div className="mac-surface p-10 text-center text-[13.5px] text-[var(--text-secondary)]">
          Loading interaction analytics...
        </div>
      ) : (
        <>
          <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-6 gap-3">
            {[
              { label: "Total", value: stats.total_requests },
              { label: "Pending", value: stats.pending_requests },
              { label: "Accepted", value: stats.accepted_requests },
              { label: "Rejected", value: stats.rejected_requests },
              { label: "Answered", value: stats.answered_requests },
              { label: "Closed", value: stats.closed_requests },
            ].map((card) => (
              <div key={card.label} className="mac-surface p-4">
                <div className="text-[11.5px] font-medium text-[var(--text-secondary)]">
                  {card.label}
                </div>
                <div className="text-[24px] font-semibold text-[var(--text-primary)] mt-1">
                  {card.value}
                </div>
              </div>
            ))}
          </div>

          <div className="grid grid-cols-1 lg:grid-cols-2 gap-5">
            {/* Daily Volume */}
            <div className="mac-surface p-5 space-y-4">
              <div className="flex items-center gap-2">
                <BarChart3 className="h-4 w-4 text-[var(--accent)]" />
                <h2 className="text-[14px] font-semibold text-[var(--text-primary)]">
                  Request Volume (Last 14 Days)
                </h2>
              </div>

              {stats.daily_volume.length === 0 ? (
                <p className="text-[13px] text-[var(--text-secondary)]">
                  No request volume recorded in the last 14 days.
                </p>
              ) : (
                <div className="space-y-2.5">
                  {stats.daily_volume.map((d) => (
                    <div key={d.date} className="flex items-center gap-3 text-[12.5px]">
                      <span className="font-mono w-24 text-[var(--text-secondary)]">
                        {d.date}
                      </span>
                      <div className="flex-1 h-2.5 rounded-full bg-[var(--bg)] border border-[var(--card-border)] overflow-hidden">
                        <div
                          className="h-full bg-[var(--accent)] rounded-full"
                          style={{ width: `${Math.round((d.count / maxDaily) * 100)}%` }}
                        />
                      </div>
                      <span className="w-8 text-right font-medium text-[var(--text-primary)]">
                        {d.count}
                      </span>
                    </div>
                  ))}
                </div>
              )}
            </div>

            {/* Top Capabilities */}
            <div className="mac-surface p-5 space-y-4">
              <h2 className="text-[14px] font-semibold text-[var(--text-primary)]">
                Most Frequently Used Capabilities
              </h2>

              {stats.top_capabilities.length === 0 ? (
                <p className="text-[13px] text-[var(--text-secondary)]">
                  No capability usage data yet.
                </p>
              ) : (
                <div className="space-y-2.5">
                  {stats.top_capabilities.map((cap) => (
                    <div
                      key={cap.capability_type}
                      className="flex items-center justify-between py-2 border-b last:border-b-0 border-[var(--border-hairline)] text-[13px]"
                    >
                      <div>
                        <div className="font-medium text-[var(--text-primary)]">
                          {cap.capability_name}
                        </div>
                        <div className="text-[11.5px] font-mono text-[var(--text-tertiary)]">
                          {cap.capability_type}
                        </div>
                      </div>
                      <span className="font-semibold text-[var(--text-primary)]">
                        {cap.count}
                      </span>
                    </div>
                  ))}
                </div>
              )}
            </div>
          </div>
        </>
      )}
    </div>
  );
}
