"use client";

import Link from "next/link";
import { useParams } from "next/navigation";
import { useEffect, useState } from "react";
import { motion } from "framer-motion";
import {
  CheckCircle2,
  ExternalLink,
  Loader2,
  Plus,
  Save,
  Trash2,
} from "lucide-react";
import { API_BASE_URL, api } from "@/lib/api";
import type { BusinessPermission, BusinessProfile } from "@/types/agentlayer";
import { StatusBadge } from "@/components/StatusBadge";

export default function BusinessProfilePage() {
  const params = useParams<{ id: string }>();
  const businessId = params.id;

  const [profile, setProfile] = useState<BusinessProfile | null>(null);
  const [permissions, setPermissions] = useState<BusinessPermission[]>([]);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [savedNotice, setSavedNotice] = useState<string | null>(null);

  useEffect(() => {
    const load = async () => {
      setLoading(true);
      setError(null);
      try {
        const [res, perms] = await Promise.all([
          api.getBusiness(businessId),
          api.listBusinessPermissions(businessId).catch(() => []),
        ]);
        setProfile(res);
        setPermissions(perms);
      } catch (err) {
        setError(err instanceof Error ? err.message : "Failed to load profile");
      } finally {
        setLoading(false);
      }
    };
    load();
  }, [businessId]);

  const handleSave = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!profile) return;
    setSaving(true);
    setError(null);
    setSavedNotice(null);
    try {
      const updated = await api.updateBusiness(profile.id, {
        name: profile.name,
        website_url: profile.website_url,
        description: profile.description,
        industry: profile.industry,
        location: profile.location,
        contact_email: profile.contact_email,
        phone: profile.phone,
        business_hours: profile.business_hours.filter((h) => h.trim() !== ""),
        social_links: profile.social_links.filter((s) => s.trim() !== ""),
        is_approved: profile.is_approved,
        is_publicly_discoverable: profile.is_publicly_discoverable,
        public_slug: profile.public_slug,
        services: profile.services,
        portfolio_items: profile.portfolio_items,
        faqs: profile.faqs,
      });
      setProfile(updated);
      setSavedNotice("Business profile saved.");
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to save profile");
    } finally {
      setSaving(false);
    }
  };

  if (loading) {
    return (
      <div className="py-12 text-center text-[13px] text-[var(--text-secondary)]">
        Loading business profile...
      </div>
    );
  }

  if (!profile) {
    return (
      <div className="rounded-xl border border-[var(--danger-border)] bg-[var(--danger-soft)] p-4 text-[13px] text-[var(--danger)]">
        {error || "Business profile not found."}
      </div>
    );
  }

  return (
    <form onSubmit={handleSave} className="space-y-6">
      {/* Header */}
      <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
        <div>
          <div className="flex items-center gap-2.5">
            <h1 className="text-[22px] font-semibold tracking-tight text-[var(--text-primary)]">
              {profile.name || "Untitled Business"}
            </h1>
            <StatusBadge
              variant={profile.is_approved ? "success" : "warning"}
              label={profile.is_approved ? "Approved & Public" : "Draft"}
            />
          </div>
          <p className="text-xs font-mono text-[var(--text-secondary)] mt-0.5">
            {profile.website_url}
          </p>
        </div>

        <div className="flex items-center gap-2.5">
          <Link
            href={`/readiness?id=${profile.id}`}
            className="px-3.5 py-2 rounded-lg bg-[var(--bg-surface)] border border-[var(--border-hairline)] text-xs font-medium text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] transition-colors"
          >
            Readiness ({profile.readiness.completeness_percent}%)
          </Link>
          <motion.button
            type="submit"
            disabled={saving}
            whileTap={{ scale: 0.985 }}
            className="inline-flex items-center gap-1.5 px-4 py-2 rounded-lg bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-white text-xs font-medium disabled:opacity-50 transition-colors cursor-pointer shadow-sm"
          >
            {saving ? (
              <Loader2 className="h-3.5 w-3.5 animate-spin" />
            ) : (
              <Save className="h-3.5 w-3.5" />
            )}
            Save Profile
          </motion.button>
        </div>
      </div>

      {error && (
        <div className="rounded-xl border border-[var(--danger-border)] bg-[var(--danger-soft)] p-3.5 text-[13px] text-[var(--danger)]">
          {error}
        </div>
      )}

      {savedNotice && (
        <div className="rounded-xl border border-[var(--success-border)] bg-[var(--success-soft)] p-3.5 flex items-center justify-between text-[13px] text-[var(--success)]">
          <span className="flex items-center gap-2">
            <CheckCircle2 className="h-4 w-4" />
            {savedNotice}
          </span>
          {profile.is_approved && (
            <a
              href={`${API_BASE_URL}/api/businesses/${profile.id}/public.json`}
              target="_blank"
              rel="noreferrer"
              className="inline-flex items-center gap-1 text-xs font-medium underline"
            >
              View public.json
              <ExternalLink className="h-3 w-3" />
            </a>
          )}
        </div>
      )}

      {/* macOS-style Approval & Public Discovery Switches */}
      <div className="mac-surface divide-y divide-[var(--border-subtle)]">
        <div className="p-4 flex items-center justify-between gap-4">
          <div>
            <p className="text-[13.5px] font-semibold text-[var(--text-primary)]">
              Approve for Public Agent Access
            </p>
            <p className="text-xs text-[var(--text-secondary)] mt-0.5">
              Only approved profiles are exposed at{" "}
              <code className="font-mono text-[var(--text-primary)]">
                /api/businesses/{profile.id}/public.json
              </code>{" "}
              and <code className="font-mono text-[var(--text-primary)]">/api/agent/*</code>.
            </p>
          </div>
          <button
            type="button"
            role="switch"
            aria-checked={profile.is_approved}
            onClick={() =>
              setProfile({ ...profile, is_approved: !profile.is_approved })
            }
            className={`relative inline-flex h-6 w-11 shrink-0 cursor-pointer rounded-full border-2 border-transparent transition-colors duration-200 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--accent)] ${
              profile.is_approved
                ? "bg-[var(--primary)]"
                : "bg-[var(--border-strong)]"
            }`}
          >
            <span
              className={`pointer-events-none inline-block h-5 w-5 transform rounded-full bg-white shadow transition duration-200 ${
                profile.is_approved ? "translate-x-5" : "translate-x-0"
              }`}
            />
          </button>
        </div>

        <div className="p-4 flex items-center justify-between gap-4">
          <div>
            <p className="text-[13.5px] font-semibold text-[var(--text-primary)]">
              Publicly Discoverable in Directory
            </p>
            <p className="text-xs text-[var(--text-secondary)] mt-0.5">
              Opt in to appear in{" "}
              <code className="font-mono text-[var(--text-primary)]">
                GET /api/agent/businesses
              </code>{" "}
              and the public Agecon directory.
            </p>
          </div>
          <button
            type="button"
            role="switch"
            aria-checked={profile.is_publicly_discoverable}
            onClick={() =>
              setProfile({
                ...profile,
                is_publicly_discoverable: !profile.is_publicly_discoverable,
              })
            }
            className={`relative inline-flex h-6 w-11 shrink-0 cursor-pointer rounded-full border-2 border-transparent transition-colors duration-200 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--accent)] ${
              profile.is_publicly_discoverable
                ? "bg-[var(--primary)]"
                : "bg-[var(--border-strong)]"
            }`}
          >
            <span
              className={`pointer-events-none inline-block h-5 w-5 transform rounded-full bg-white shadow transition duration-200 ${
                profile.is_publicly_discoverable
                  ? "translate-x-5"
                  : "translate-x-0"
              }`}
            />
          </button>
        </div>
      </div>

      {/* Core Business Info */}
      <section className="space-y-2">
        <h2 className="text-[13px] font-semibold text-[var(--text-secondary)] px-1">
          Business Information
        </h2>
        <div className="mac-surface p-5 space-y-4">
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
            <Field
              label="Business Name"
              value={profile.name}
              onChange={(v) => setProfile({ ...profile, name: v })}
              required
            />
            <Field
              label="Website URL"
              value={profile.website_url}
              onChange={(v) => setProfile({ ...profile, website_url: v })}
              required
            />
            <Field
              label="Industry"
              value={profile.industry || ""}
              onChange={(v) => setProfile({ ...profile, industry: v || null })}
            />
            <Field
              label="Location"
              value={profile.location || ""}
              onChange={(v) => setProfile({ ...profile, location: v || null })}
            />
            <Field
              label="Contact Email"
              value={profile.contact_email || ""}
              onChange={(v) =>
                setProfile({ ...profile, contact_email: v || null })
              }
            />
            <Field
              label="Phone Number"
              value={profile.phone || ""}
              onChange={(v) => setProfile({ ...profile, phone: v || null })}
            />
          </div>
          <div>
            <label className="block text-xs font-medium text-[var(--text-secondary)] mb-1.5">
              Business Description
            </label>
            <textarea
              rows={3}
              value={profile.description || ""}
              onChange={(e) =>
                setProfile({ ...profile, description: e.target.value || null })
              }
              className="mac-input w-full px-3 py-2"
            />
          </div>
        </div>
      </section>

      {/* Services */}
      <section className="space-y-2">
        <div className="flex items-center justify-between px-1">
          <h2 className="text-[13px] font-semibold text-[var(--text-secondary)]">
            Services & Pricing
          </h2>
          <button
            type="button"
            onClick={() =>
              setProfile({
                ...profile,
                services: [
                  ...profile.services,
                  { name: "", description: null, pricing: null, source_url: null },
                ],
              })
            }
            className="inline-flex items-center gap-1 text-xs font-medium text-[var(--accent)] hover:underline cursor-pointer"
          >
            <Plus className="h-3.5 w-3.5" />
            Add Service
          </button>
        </div>

        <div className="mac-surface p-5">
          {profile.services.length === 0 ? (
            <p className="text-xs text-[var(--text-secondary)]">
              No services extracted yet.
            </p>
          ) : (
            <div className="space-y-3">
              {profile.services.map((svc, idx) => (
                <div
                  key={idx}
                  className="p-3.5 rounded-lg border border-[var(--border-hairline)] space-y-2.5"
                >
                  <div className="flex items-center justify-between gap-2">
                    <input
                      placeholder="Service name"
                      value={svc.name}
                      onChange={(e) => {
                        const next = [...profile.services];
                        next[idx] = { ...svc, name: e.target.value };
                        setProfile({ ...profile, services: next });
                      }}
                      className="mac-input flex-1 px-3 py-1.5"
                    />
                    <input
                      placeholder="Pricing (if public)"
                      value={svc.pricing || ""}
                      onChange={(e) => {
                        const next = [...profile.services];
                        next[idx] = { ...svc, pricing: e.target.value || null };
                        setProfile({ ...profile, services: next });
                      }}
                      className="mac-input w-40 px-3 py-1.5"
                    />
                    <button
                      type="button"
                      onClick={() =>
                        setProfile({
                          ...profile,
                          services: profile.services.filter((_, i) => i !== idx),
                        })
                      }
                      className="p-1.5 text-[var(--text-tertiary)] hover:text-[var(--danger)] cursor-pointer"
                    >
                      <Trash2 className="h-4 w-4" />
                    </button>
                  </div>
                  <textarea
                    rows={2}
                    placeholder="Service description"
                    value={svc.description || ""}
                    onChange={(e) => {
                      const next = [...profile.services];
                      next[idx] = {
                        ...svc,
                        description: e.target.value || null,
                      };
                      setProfile({ ...profile, services: next });
                    }}
                    className="mac-input w-full px-3 py-1.5"
                  />
                  {svc.source_url && (
                    <p className="text-[11px] font-mono text-[var(--text-tertiary)]">
                      Source: {svc.source_url}
                    </p>
                  )}
                </div>
              ))}
            </div>
          )}
        </div>
      </section>

      {/* Hours & Social Links */}
      <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
        <section className="space-y-2">
          <h2 className="text-[13px] font-semibold text-[var(--text-secondary)] px-1">
            Public Business Hours
          </h2>
          <div className="mac-surface p-4">
            <textarea
              rows={3}
              placeholder="One entry per line (e.g. Mon-Fri: 9am - 5pm)"
              value={profile.business_hours.join("\n")}
              onChange={(e) =>
                setProfile({
                  ...profile,
                  business_hours: e.target.value.split("\n"),
                })
              }
              className="mac-input w-full px-3 py-2"
            />
          </div>
        </section>

        <section className="space-y-2">
          <h2 className="text-[13px] font-semibold text-[var(--text-secondary)] px-1">
            Social Media Links
          </h2>
          <div className="mac-surface p-4">
            <textarea
              rows={3}
              placeholder="One URL per line"
              value={profile.social_links.join("\n")}
              onChange={(e) =>
                setProfile({
                  ...profile,
                  social_links: e.target.value.split("\n"),
                })
              }
              className="mac-input w-full px-3 py-2 font-mono text-xs"
            />
          </div>
        </section>
      </div>

      {/* FAQs */}
      <section className="space-y-2">
        <div className="flex items-center justify-between px-1">
          <h2 className="text-[13px] font-semibold text-[var(--text-secondary)]">
            Frequently Asked Questions
          </h2>
          <button
            type="button"
            onClick={() =>
              setProfile({
                ...profile,
                faqs: [
                  ...profile.faqs,
                  { question: "", answer: "", source_url: null },
                ],
              })
            }
            className="inline-flex items-center gap-1 text-xs font-medium text-[var(--accent)] hover:underline cursor-pointer"
          >
            <Plus className="h-3.5 w-3.5" />
            Add FAQ
          </button>
        </div>

        <div className="mac-surface p-5">
          {profile.faqs.length === 0 ? (
            <p className="text-xs text-[var(--text-secondary)]">
              No FAQs extracted yet.
            </p>
          ) : (
            <div className="space-y-3">
              {profile.faqs.map((faq, idx) => (
                <div
                  key={idx}
                  className="p-3.5 rounded-lg border border-[var(--border-hairline)] space-y-2"
                >
                  <div className="flex items-center gap-2">
                    <input
                      placeholder="Question"
                      value={faq.question}
                      onChange={(e) => {
                        const next = [...profile.faqs];
                        next[idx] = { ...faq, question: e.target.value };
                        setProfile({ ...profile, faqs: next });
                      }}
                      className="mac-input flex-1 px-3 py-1.5"
                    />
                    <button
                      type="button"
                      onClick={() =>
                        setProfile({
                          ...profile,
                          faqs: profile.faqs.filter((_, i) => i !== idx),
                        })
                      }
                      className="p-1.5 text-[var(--text-tertiary)] hover:text-[var(--danger)] cursor-pointer"
                    >
                      <Trash2 className="h-4 w-4" />
                    </button>
                  </div>
                  <textarea
                    rows={2}
                    placeholder="Answer"
                    value={faq.answer}
                    onChange={(e) => {
                      const next = [...profile.faqs];
                      next[idx] = { ...faq, answer: e.target.value };
                      setProfile({ ...profile, faqs: next });
                    }}
                    className="mac-input w-full px-3 py-1.5"
                  />
                </div>
              ))}
            </div>
          )}
        </div>
      </section>

      {/* Portfolio Items */}
      <section className="space-y-2">
        <div className="flex items-center justify-between px-1">
          <h2 className="text-[13px] font-semibold text-[var(--text-secondary)]">
            Portfolio Items
          </h2>
          <button
            type="button"
            onClick={() =>
              setProfile({
                ...profile,
                portfolio_items: [
                  ...profile.portfolio_items,
                  { title: "", description: null, url: null, source_url: null },
                ],
              })
            }
            className="inline-flex items-center gap-1 text-xs font-medium text-[var(--accent)] hover:underline cursor-pointer"
          >
            <Plus className="h-3.5 w-3.5" />
            Add Item
          </button>
        </div>

        <div className="mac-surface p-5">
          {profile.portfolio_items.length === 0 ? (
            <p className="text-xs text-[var(--text-secondary)]">
              No portfolio items extracted yet.
            </p>
          ) : (
            <div className="space-y-3">
              {profile.portfolio_items.map((item, idx) => (
                <div
                  key={idx}
                  className="p-3.5 rounded-lg border border-[var(--border-hairline)] space-y-2"
                >
                  <div className="flex items-center gap-2">
                    <input
                      placeholder="Project title"
                      value={item.title}
                      onChange={(e) => {
                        const next = [...profile.portfolio_items];
                        next[idx] = { ...item, title: e.target.value };
                        setProfile({ ...profile, portfolio_items: next });
                      }}
                      className="mac-input flex-1 px-3 py-1.5"
                    />
                    <button
                      type="button"
                      onClick={() =>
                        setProfile({
                          ...profile,
                          portfolio_items: profile.portfolio_items.filter(
                            (_, i) => i !== idx
                          ),
                        })
                      }
                      className="p-1.5 text-[var(--text-tertiary)] hover:text-[var(--danger)] cursor-pointer"
                    >
                      <Trash2 className="h-4 w-4" />
                    </button>
                  </div>
                  <textarea
                    rows={2}
                    placeholder="Description"
                    value={item.description || ""}
                    onChange={(e) => {
                      const next = [...profile.portfolio_items];
                      next[idx] = {
                        ...item,
                        description: e.target.value || null,
                      };
                      setProfile({ ...profile, portfolio_items: next });
                    }}
                    className="mac-input w-full px-3 py-1.5"
                  />
                </div>
              ))}
            </div>
          )}
        </div>
      </section>

      {/* Extracted Sources */}
      {profile.sources.length > 0 && (
        <section className="space-y-2">
          <h2 className="text-[13px] font-semibold text-[var(--text-secondary)] px-1">
            Extracted Source References
          </h2>
          <div className="mac-surface overflow-hidden">
            <ul className="divide-y divide-[var(--border-subtle)] text-xs">
              {profile.sources.map((src, idx) => (
                <li
                  key={idx}
                  className="px-4 py-2.5 flex flex-col sm:flex-row sm:items-center justify-between gap-2"
                >
                  <span className="font-medium text-[var(--text-primary)]">
                    {src.field_name}
                  </span>
                  <a
                    href={src.source_url}
                    target="_blank"
                    rel="noreferrer"
                    className="font-mono text-[var(--accent)] hover:underline truncate"
                  >
                    {src.source_url}
                  </a>
                </li>
              ))}
            </ul>
          </div>
        </section>
      )}

      {/* V3: Agent Access Permissions */}
      <section className="space-y-2">
        <div className="flex items-center justify-between px-1">
          <h2 className="text-[13px] font-semibold text-[var(--text-secondary)]">
            Agent Access Permissions
          </h2>
          <Link
            href="/agents"
            className="text-xs font-medium text-[var(--accent)] hover:underline"
          >
            Manage Registered Agents
          </Link>
        </div>
        <div className="mac-surface overflow-hidden">
          {permissions.length === 0 ? (
            <div className="p-4 text-xs text-[var(--text-secondary)]">
              No registered agents yet. Register an external agent in Registered Agents to grant restricted business access.
            </div>
          ) : (
            <ul className="divide-y divide-[var(--border-subtle)]">
              {permissions.map((perm) => (
                <li
                  key={perm.agent_id}
                  className="px-4 py-3 flex items-center justify-between gap-4 text-xs"
                >
                  <div>
                    <p className="font-medium text-[var(--text-primary)]">
                      {perm.agent_name}
                    </p>
                    <p className="text-[11px] text-[var(--text-tertiary)]">
                      {perm.is_allowed
                        ? "Permitted to access this approved business"
                        : "Not permitted for restricted access"}
                    </p>
                  </div>
                  <button
                    type="button"
                    role="switch"
                    aria-checked={perm.is_allowed}
                    onClick={async () => {
                      const updated = await api.updateBusinessPermission(
                        profile.id,
                        perm.agent_id,
                        !perm.is_allowed
                      );
                      setPermissions((prev) =>
                        prev.map((p) =>
                          p.agent_id === perm.agent_id ? updated : p
                        )
                      );
                    }}
                    className={`relative inline-flex h-6 w-11 shrink-0 cursor-pointer rounded-full border-2 border-transparent transition-colors duration-200 ${
                      perm.is_allowed
                        ? "bg-[var(--accent)]"
                        : "bg-[var(--border-strong)]"
                    }`}
                  >
                    <span
                      className={`pointer-events-none inline-block h-5 w-5 transform rounded-full bg-white shadow transition duration-200 ${
                        perm.is_allowed ? "translate-x-5" : "translate-x-0"
                      }`}
                    />
                  </button>
                </li>
              ))}
            </ul>
          )}
        </div>
      </section>
    </form>
  );
}

function Field({
  label,
  value,
  onChange,
  required = false,
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
  required?: boolean;
}) {
  return (
    <div>
      <label className="block text-xs font-medium text-[var(--text-secondary)] mb-1.5">
        {label}
      </label>
      <input
        type="text"
        required={required}
        value={value}
        onChange={(e) => onChange(e.target.value)}
        className="mac-input w-full px-3 py-2"
      />
    </div>
  );
}
