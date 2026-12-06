"use client";

import Link from "next/link";
import { useParams } from "next/navigation";
import { useCallback, useEffect, useState } from "react";
import { Ban, Check, Copy, RefreshCw, ShieldAlert } from "lucide-react";
import { api } from "@/lib/api";
import type { AgentUsage } from "@/types/agentlayer";
import { StatusBadge } from "@/components/StatusBadge";

export default function AgentDetailPage() {
  const params = useParams<{ id: string }>();
  const [usage, setUsage] = useState<AgentUsage | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [rotatedKey, setRotatedKey] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);

  const load = useCallback(() => {
    setLoading(true);
    api
      .getAgentUsage(params.id)
      .then(setUsage)
      .catch((err) => setError(err instanceof Error ? err.message : "Failed to load agent"))
      .finally(() => setLoading(false));
  }, [params.id]);

  useEffect(() => {
    load();
  }, [load]);

  const handleRotate = async () => {
    setError(null);
    setRotatedKey(null);
    try {
      const res = await api.rotateAgentKey(params.id);
      setRotatedKey(res.api_key);
      load();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Key rotation failed");
    }
  };

  const handleRevoke = async () => {
    setError(null);
    try {
      await api.revokeAgent(params.id);
      setRotatedKey(null);
      load();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Revoke failed");
    }
  };

  const copyKey = async (k: string) => {
    await navigator.clipboard.writeText(k);
    setCopied(true);
    setTimeout(() => setCopied(false), 1500);
  };

  if (loading) {
    return (
      <div className="py-12 text-center text-[13px] text-[var(--text-secondary)]">
        Loading agent detailsâ€¦
      </div>
    );
  }

  if (!usage) {
    return (
      <div className="rounded-xl border border-[var(--danger-border)] bg-[var(--danger-soft)] p-4 text-[13px] text-[var(--danger)]">
        {error || "Agent not found."}
      </div>
    );
  }

  const { agent, recent_activity, permitted_businesses } = usage;

  return (
    <div className="space-y-6">
      <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
        <div>
          <div className="flex items-center gap-2.5">
            <h1 className="text-[22px] font-semibold tracking-tight text-[var(--text-primary)]">
              {agent.name}
            </h1>
            <StatusBadge
              variant={agent.status === "active" ? "success" : "error"}
              label={agent.status}
            />
          </div>
          <p className="text-xs text-[var(--text-secondary)] mt-0.5">
            Developer: {agent.developer_name} ({agent.developer_email})
          </p>
        </div>

        <div className="flex items-center gap-2">
          <button
            type="button"
            disabled={agent.status !== "active"}
            onClick={handleRotate}
            className="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-lg bg-[var(--bg-surface)] border border-[var(--border-hairline)] text-xs font-medium text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] disabled:opacity-40 cursor-pointer"
          >
            <RefreshCw className="h-3.5 w-3.5" />
            Rotate Key
          </button>
          <button
            type="button"
            disabled={agent.status !== "active"}
            onClick={handleRevoke}
            className="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-lg bg-[var(--danger-soft)] border border-[var(--danger-border)] text-xs font-medium text-[var(--danger)] hover:opacity-90 disabled:opacity-40 cursor-pointer"
          >
            <Ban className="h-3.5 w-3.5" />
            Revoke Agent
          </button>
        </div>
      </div>

      {error && (
        <div className="rounded-xl border border-[var(--danger-border)] bg-[var(--danger-soft)] p-4 text-[13px] text-[var(--danger)]">
          {error}
        </div>
      )}

      {rotatedKey && (
        <div className="rounded-xl border border-[var(--warning-border)] bg-[var(--warning-soft)] p-5 space-y-3">
          <div className="flex items-start gap-2.5">
            <ShieldAlert className="h-5 w-5 text-[var(--warning)] shrink-0 mt-0.5" />
            <div>
              <p className="text-sm font-semibold text-[var(--text-primary)]">
                New Rotated API Key (Shown Once)
              </p>
              <p className="text-xs text-[var(--text-secondary)] mt-0.5">
                All previous keys for this agent have been revoked.
              </p>
            </div>
          </div>
          <div className="infra-elevated p-3 text-xs font-mono flex items-center justify-between gap-3">
            <span className="truncate">{rotatedKey}</span>
            <button
              type="button"
              onClick={() => copyKey(rotatedKey)}
              className="inline-flex items-center gap-1 text-xs text-[var(--text-secondary)] hover:text-[var(--text-primary)] cursor-pointer shrink-0"
            >
              {copied ? <Check className="h-3.5 w-3.5 text-[var(--color-success)]" /> : <Copy className="h-3.5 w-3.5" />}
              {copied ? "Copied" : "Copy"}
            </button>
          </div>
        </div>
      )}

      {/* Usage Stats */}
      <div className="grid grid-cols-1 sm:grid-cols-3 gap-3.5">
        <div className="mac-surface p-4">
          <p className="text-xs text-[var(--text-secondary)]">Total Requests</p>
          <p className="mt-2 text-2xl font-semibold tabular-nums text-[var(--text-primary)]">
            {agent.request_count}
          </p>
        </div>
        <div className="mac-surface p-4">
          <p className="text-xs text-[var(--text-secondary)]">Rate Limit</p>
          <p className="mt-2 text-2xl font-semibold tabular-nums text-[var(--text-primary)]">
            {agent.rate_limit_per_minute}{" "}
            <span className="text-xs font-normal text-[var(--text-secondary)]">req/min</span>
          </p>
        </div>
        <div className="mac-surface p-4">
          <p className="text-xs text-[var(--text-secondary)]">Last Used</p>
          <p className="mt-2.5 text-xs font-mono text-[var(--text-primary)]">
            {agent.last_used_at ? new Date(agent.last_used_at).toLocaleString() : "Never"}
          </p>
        </div>
      </div>

      {/* API Credentials */}
      <section className="space-y-2">
        <h2 className="text-[13px] font-semibold text-[var(--text-secondary)] px-1">
          API Credentials (Hashed at Rest)
        </h2>
        <div className="mac-surface divide-y divide-[var(--border-subtle)] text-xs">
          {agent.keys.map((k) => (
            <div key={k.id} className="px-4 py-3 flex items-center justify-between gap-4">
              <div>
                <code className="font-mono text-[var(--text-primary)]">{k.key_prefix}</code>
                <p className="text-[11px] text-[var(--text-tertiary)] mt-0.5">
                  Created {new Date(k.created_at).toLocaleString()}
                </p>
              </div>
              <StatusBadge
                variant={k.status === "active" ? "success" : "neutral"}
                label={k.status}
              />
            </div>
          ))}
        </div>
      </section>

      {/* Permitted Businesses */}
      <section className="space-y-2">
        <h2 className="text-[13px] font-semibold text-[var(--text-secondary)] px-1">
          Permitted Businesses
        </h2>
        <div className="mac-surface overflow-hidden">
          {permitted_businesses.length === 0 ? (
            <div className="p-6 text-xs text-[var(--text-secondary)]">
              No explicit restricted business permissions granted yet. You can grant access inside any Business Profile editor.
            </div>
          ) : (
            <ul className="divide-y divide-[var(--border-subtle)] text-xs">
              {permitted_businesses.map((p) => (
                <li key={p.business_id} className="px-4 py-3 flex items-center justify-between">
                  <Link
                    href={`/businesses/${p.business_id}`}
                    className="font-medium text-[var(--accent)] hover:underline"
                  >
                    {p.business_name}
                  </Link>
                  <StatusBadge variant="success" label="Allowed" />
                </li>
              ))}
            </ul>
          )}
        </div>
      </section>

      {/* Recent Usage Activity */}
      <section className="space-y-2">
        <h2 className="text-[13px] font-semibold text-[var(--text-secondary)] px-1">
          Recent Authenticated Activity
        </h2>
        <div className="mac-surface overflow-hidden">
          {recent_activity.length === 0 ? (
            <div className="p-6 text-xs text-[var(--text-secondary)]">
              No authenticated requests recorded for this agent yet.
            </div>
          ) : (
            <ul className="divide-y divide-[var(--border-subtle)] text-xs">
              {recent_activity.map((log) => (
                <li key={log.id} className="px-4 py-2.5 flex items-center justify-between gap-4">
                  <div className="flex items-center gap-2.5 min-w-0">
                    <StatusBadge
                      variant={log.outcome === "success" ? "success" : "warning"}
                      label={log.outcome}
                    />
                    <code className="font-mono text-[var(--text-primary)] truncate">
                      {log.endpoint_or_tool}
                    </code>
                  </div>
                  <span className="text-[var(--text-secondary)] shrink-0">
                    HTTP <span className="font-mono">{log.status_code}</span>
                  </span>
                </li>
              ))}
            </ul>
          )}
        </div>
      </section>
    </div>
  );
}
