"use client";

import Link from "next/link";
import { useSearchParams } from "next/navigation";
import { Suspense, useEffect, useState } from "react";
import { AlertCircle, CheckCircle2, Info } from "lucide-react";
import { api } from "@/lib/api";
import type { BusinessProfile, BusinessSummary } from "@/types/agentlayer";
import { StatusBadge } from "@/components/StatusBadge";

function ReadinessContent() {
  const searchParams = useSearchParams();
  const initialId = searchParams.get("id");

  const [businesses, setBusinesses] = useState<BusinessSummary[]>([]);
  const [selectedId, setSelectedId] = useState<string>(initialId || "");
  const [profile, setProfile] = useState<BusinessProfile | null>(null);
  const [publicJson, setPublicJson] = useState<Record<string, unknown> | null>(
    null
  );
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    api
      .listBusinesses()
      .then((list) => {
        setBusinesses(list);
        if (!selectedId && list.length > 0) {
          setSelectedId(list[0].id);
        }
      })
      .finally(() => setLoading(false));
  }, [selectedId]);

  useEffect(() => {
    if (!selectedId) {
      setProfile(null);
      setPublicJson(null);
      return;
    }

    api.getBusiness(selectedId).then(async (biz) => {
      setProfile(biz);
      if (biz.is_approved) {
        try {
          const json = await api.getPublicJson(biz.id);
          setPublicJson(json);
        } catch {
          setPublicJson(null);
        }
      } else {
        setPublicJson(null);
      }
    });
  }, [selectedId]);

  return (
    <div className="space-y-6">
      <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
        <div>
          <h1 className="text-[22px] font-semibold tracking-tight text-[var(--text-primary)]">
            Agent Readiness
          </h1>
          <p className="text-[13.5px] text-[var(--text-secondary)] mt-0.5">
            Informational checklist of profile completeness and structured JSON
            availability.
          </p>
        </div>

        {businesses.length > 0 && (
          <select
            value={selectedId}
            onChange={(e) => setSelectedId(e.target.value)}
            className="mac-input px-3.5 py-2 cursor-pointer"
          >
            {businesses.map((b) => (
              <option key={b.id} value={b.id}>
                {b.name}
              </option>
            ))}
          </select>
        )}
      </div>

      {loading ? (
        <div className="py-10 text-center text-[13px] text-[var(--text-secondary)]">
          Loadingâ€¦
        </div>
      ) : !profile ? (
        <div className="mac-surface p-10 text-center">
          <p className="text-sm font-medium text-[var(--text-primary)]">
            No business profile selected
          </p>
          <p className="text-[13px] text-[var(--text-secondary)] mt-1">
            Scan a website first to evaluate its Agent Readiness.
          </p>
          <Link
            href="/scanner"
            className="mt-4 inline-block text-[13px] font-medium text-[var(--accent)] hover:underline"
          >
            Open Website Scanner
          </Link>
        </div>
      ) : (
        <>
          <div className="grid grid-cols-1 sm:grid-cols-3 gap-3.5">
            <div className="mac-surface p-5">
              <p className="text-xs font-medium text-[var(--text-secondary)]">
                Profile Completeness
              </p>
              <p className="mt-2 text-2xl font-semibold tracking-tight tabular-nums text-[var(--text-primary)]">
                {profile.readiness.completeness_percent}%
              </p>
              <div className="mt-3 h-1.5 w-full bg-[var(--bg-elevated)] border border-[var(--border-hairline)] overflow-hidden">
                <div
                  className="h-full bg-[var(--accent)]"
                  style={{ width: `${profile.readiness.completeness_percent}%` }}
                />
              </div>
            </div>

            <div className="mac-surface p-5">
              <p className="text-xs font-medium text-[var(--text-secondary)]">
                Verified vs Missing
              </p>
              <p className="mt-2 text-2xl font-semibold tracking-tight tabular-nums text-[var(--text-primary)]">
                {profile.readiness.verified_fields}{" "}
                <span className="text-xs font-normal text-[var(--text-secondary)]">
                  verified / {profile.readiness.missing_fields} missing
                </span>
              </p>
            </div>

            <div className="mac-surface p-5">
              <p className="text-xs font-medium text-[var(--text-secondary)]">
                Publication Status
              </p>
              <div className="mt-3">
                <StatusBadge
                  variant={profile.is_approved ? "success" : "warning"}
                  label={profile.readiness.publication_status}
                />
              </div>
            </div>
          </div>

          {profile.readiness.missing_field_names.length > 0 && (
            <div className="mac-surface p-5 space-y-3">
              <h2 className="text-[13.5px] font-semibold text-[var(--text-primary)]">
                Missing Fields
              </h2>
              <ul className="grid grid-cols-1 sm:grid-cols-2 gap-2 text-[13px] text-[var(--text-secondary)]">
                {profile.readiness.missing_field_names.map((name) => (
                  <li key={name} className="flex items-center gap-2">
                    <AlertCircle className="h-3.5 w-3.5 text-[var(--warning)] shrink-0" />
                    {name}
                  </li>
                ))}
              </ul>
            </div>
          )}

          <div className="mac-surface p-5 space-y-3">
            <div className="flex items-center justify-between">
              <h2 className="text-[13.5px] font-semibold text-[var(--text-primary)]">
                Structured JSON Preview
              </h2>
              <Link
                href={`/businesses/${profile.id}`}
                className="text-xs font-medium text-[var(--accent)] hover:underline"
              >
                Edit Profile
              </Link>
            </div>

            {publicJson ? (
              <pre className="infra-elevated p-4 text-xs font-mono overflow-x-auto max-h-96 text-[var(--text-primary)]">
                {JSON.stringify(publicJson, null, 2)}
              </pre>
            ) : (
              <div className="p-4 rounded-lg bg-[var(--bg-input)] text-xs text-[var(--text-secondary)] flex items-center gap-2">
                <CheckCircle2 className="h-4 w-4 text-[var(--text-tertiary)] shrink-0" />
                Approve this business profile in the editor to publish and
                preview its public JSON endpoint.
              </div>
            )}
          </div>

          <div className="mac-surface p-4 flex items-start gap-2.5 text-xs text-[var(--text-secondary)]">
            <Info className="h-4 w-4 text-[var(--text-tertiary)] shrink-0 mt-0.5" />
            <span>
              This checklist measures structured profile completeness and API
              publication status. It does not guarantee automatic discovery by
              every third-party AI agent.
            </span>
          </div>
        </>
      )}
    </div>
  );
}

export default function ReadinessPage() {
  return (
    <Suspense
      fallback={
        <div className="py-10 text-center text-[13px] text-[var(--text-secondary)]">
          Loading...
        </div>
      }
    >
      <ReadinessContent />
    </Suspense>
  );
}
