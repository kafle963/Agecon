"use client";

import Link from "next/link";
import { useEffect, useState } from "react";
import { ExternalLink } from "lucide-react";
import { api } from "@/lib/api";
import type { BusinessSummary } from "@/types/agentlayer";
import { StatusBadge } from "@/components/StatusBadge";

export default function AgentDiscoveryPage() {
  const [businesses, setBusinesses] = useState<BusinessSummary[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    api
      .listBusinesses()
      .then(setBusinesses)
      .finally(() => setLoading(false));
  }, []);

  return (
    <div className="space-y-6">
      <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
        <div>
          <h1 className="text-[22px] font-semibold tracking-tight text-[var(--text-primary)]">
            Business Discovery
          </h1>
          <p className="text-[13.5px] text-[var(--text-secondary)] mt-0.5">
            Control which approved business profiles appear in the public Agecon directory.
          </p>
        </div>
        <Link
          href="/directory"
          className="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-lg bg-[var(--bg-surface)] border border-[var(--border-hairline)] text-xs font-medium text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)]"
        >
          Open Public Directory <ExternalLink className="h-3.5 w-3.5" />
        </Link>
      </div>

      <div className="mac-surface overflow-hidden">
        {loading ? (
          <div className="p-10 text-center text-[13px] text-[var(--text-secondary)]">
            Loading businesses...
          </div>
        ) : businesses.length === 0 ? (
          <div className="p-10 text-center text-[13px] text-[var(--text-secondary)]">
            No businesses scanned yet.
          </div>
        ) : (
          <div className="overflow-x-auto">
            <table className="w-full text-left border-collapse">
              <thead>
                <tr className="border-b border-[var(--border-hairline)] text-[11.5px] font-medium text-[var(--text-secondary)]">
                  <th className="py-2.5 px-4">Business</th>
                  <th className="py-2.5 px-4">Approval</th>
                  <th className="py-2.5 px-4">Directory Visibility</th>
                  <th className="py-2.5 px-4 text-right">Manage</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-[var(--border-subtle)] text-[13px]">
                {businesses.map((b) => (
                  <tr key={b.id} className="hover:bg-[var(--bg-surface-hover)]">
                    <td className="py-3 px-4">
                      <p className="font-medium text-[var(--text-primary)]">
                        {b.name}
                      </p>
                      <p className="text-xs font-mono text-[var(--text-tertiary)]">
                        {b.public_slug ? `/directory/${b.public_slug}` : b.id}
                      </p>
                    </td>
                    <td className="py-3 px-4">
                      <StatusBadge
                        variant={b.is_approved ? "success" : "warning"}
                        label={b.is_approved ? "Approved" : "Draft"}
                      />
                    </td>
                    <td className="py-3 px-4">
                      <StatusBadge
                        variant={
                          b.is_approved && b.is_publicly_discoverable
                            ? "success"
                            : "neutral"
                        }
                        label={
                          b.is_approved && b.is_publicly_discoverable
                            ? "Publicly Discoverable"
                            : "Hidden"
                        }
                      />
                    </td>
                    <td className="py-3 px-4 text-right">
                      <Link
                        href={`/businesses/${b.id}`}
                        className="text-xs font-medium text-[var(--accent)] hover:underline"
                      >
                        Configure
                      </Link>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </div>
    </div>
  );
}
