"use client";

import { useParams } from "next/navigation";
import { useEffect, useState } from "react";
import { ExternalLink, Globe, Mail, MapPin, Phone } from "lucide-react";
import { API_BASE_URL, api } from "@/lib/api";
import type { BusinessProfile } from "@/types/agentlayer";

export default function PublicDirectoryDetailPage() {
  const params = useParams<{ id: string }>();
  const [profile, setProfile] = useState<BusinessProfile | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    api
      .getDirectoryBusiness(params.id)
      .then(setProfile)
      .catch((err) =>
        setError(
          err instanceof Error ? err.message : "Public profile unavailable"
        )
      )
      .finally(() => setLoading(false));
  }, [params.id]);

  if (loading) {
    return (
      <div className="py-12 text-center text-[13px] text-[var(--text-secondary)]">
        Loading public profile...
      </div>
    );
  }

  if (!profile) {
    return (
      <div className="rounded-xl border border-[var(--danger-border)] bg-[var(--danger-soft)] p-4 text-[13px] text-[var(--danger)]">
        {error || "This business is not publicly discoverable."}
      </div>
    );
  }

  return (
    <div className="space-y-6">
      <div className="flex flex-col sm:flex-row sm:items-start justify-between gap-4">
        <div>
          <h1 className="text-[24px] font-semibold tracking-tight text-[var(--text-primary)]">
            {profile.name}
          </h1>
          <div className="flex flex-wrap items-center gap-3 mt-1.5 text-xs text-[var(--text-secondary)]">
            <a
              href={profile.website_url}
              target="_blank"
              rel="noreferrer"
              className="font-mono text-[var(--accent)] hover:underline inline-flex items-center gap-1"
            >
              <Globe className="h-3.5 w-3.5" />
              {profile.website_url}
            </a>
            {profile.industry && <span>â€¢ {profile.industry}</span>}
            {profile.location && (
              <span className="inline-flex items-center gap-1">
                â€¢ <MapPin className="h-3 w-3" /> {profile.location}
              </span>
            )}
          </div>
        </div>

        <div className="flex items-center gap-2">
          <a
            href={`${API_BASE_URL}/api/agent/businesses/${profile.id}`}
            target="_blank"
            rel="noreferrer"
            className="inline-flex items-center gap-1 px-3 py-1.5 rounded-lg bg-[var(--bg-surface)] border border-[var(--border-hairline)] text-xs font-medium text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)]"
          >
            Agent JSON <ExternalLink className="h-3 w-3" />
          </a>
          <a
            href={`${API_BASE_URL}/api/directory/${profile.id}/schema.json`}
            target="_blank"
            rel="noreferrer"
            className="inline-flex items-center gap-1 px-3 py-1.5 rounded-lg bg-[var(--bg-surface)] border border-[var(--border-hairline)] text-xs font-medium text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)]"
          >
            Schema.org <ExternalLink className="h-3 w-3" />
          </a>
        </div>
      </div>

      {profile.description && (
        <div className="mac-surface p-5 text-[13.5px] leading-relaxed text-[var(--text-primary)]">
          {profile.description}
        </div>
      )}

      {(profile.contact_email || profile.phone) && (
        <div className="mac-surface p-4 flex flex-wrap gap-6 text-xs text-[var(--text-secondary)]">
          {profile.contact_email && (
            <span className="inline-flex items-center gap-1.5">
              <Mail className="h-3.5 w-3.5" /> {profile.contact_email}
            </span>
          )}
          {profile.phone && (
            <span className="inline-flex items-center gap-1.5">
              <Phone className="h-3.5 w-3.5" /> {profile.phone}
            </span>
          )}
        </div>
      )}

      {profile.services.length > 0 && (
        <section className="space-y-2">
          <h2 className="text-[13px] font-semibold text-[var(--text-secondary)] px-1">
            Services & Pricing
          </h2>
          <div className="mac-surface divide-y divide-[var(--border-subtle)]">
            {profile.services.map((s, idx) => (
              <div key={idx} className="p-4 flex items-start justify-between gap-4">
                <div>
                  <p className="text-[13.5px] font-medium text-[var(--text-primary)]">
                    {s.name}
                  </p>
                  {s.description && (
                    <p className="text-xs text-[var(--text-secondary)] mt-0.5">
                      {s.description}
                    </p>
                  )}
                </div>
                {s.pricing && (
                  <span className="text-xs font-mono px-2.5 py-1 rounded-md bg-[var(--primary-soft)] text-[var(--primary)] shrink-0">
                    {s.pricing}
                  </span>
                )}
              </div>
            ))}
          </div>
        </section>
      )}

      {profile.faqs.length > 0 && (
        <section className="space-y-2">
          <h2 className="text-[13px] font-semibold text-[var(--text-secondary)] px-1">
            FAQs
          </h2>
          <div className="mac-surface divide-y divide-[var(--border-subtle)]">
            {profile.faqs.map((f, idx) => (
              <div key={idx} className="p-4 space-y-1">
                <p className="text-[13.5px] font-medium text-[var(--text-primary)]">
                  {f.question}
                </p>
                <p className="text-xs text-[var(--text-secondary)]">{f.answer}</p>
              </div>
            ))}
          </div>
        </section>
      )}
    </div>
  );
}
