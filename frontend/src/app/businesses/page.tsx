"use client";

import Link from "next/link";
import { useCallback, useEffect, useMemo, useState } from "react";
import { Building2, CheckCircle2, Globe, Plus, Search, SlidersHorizontal } from "lucide-react";
import { api } from "@/lib/api";
import type { BusinessSummary } from "@/types/agentlayer";
import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { FieldLabel, Input, Select, Textarea } from "@/components/ui/Input";
import { Modal } from "@/components/ui/Modal";
import { EmptyState, ErrorBanner, LoadingState } from "@/components/ui/States";
import { useToast } from "@/components/ui/Toast";

export default function BusinessesPage() {
  const [businesses, setBusinesses] = useState<BusinessSummary[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const [statusFilter, setStatusFilter] = useState<"all" | "approved" | "public" | "draft">("all");

  // Create Business modal state
  const [createOpen, setCreateOpen] = useState(false);
  const [creating, setCreating] = useState(false);
  const [bizName, setBizName] = useState("");
  const [bizUrl, setBizUrl] = useState("");
  const [bizDesc, setBizDesc] = useState("");
  const [bizIndustry, setBizIndustry] = useState("");
  const [bizLocation, setBizLocation] = useState("");
  const [bizEmail, setBizEmail] = useState("");
  const [bizApproved, setBizApproved] = useState(true);
  const [bizPublic, setBizPublic] = useState(true);

  const { notify } = useToast();

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const list = await api.listBusinesses();
      setBusinesses(list);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load businesses");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    load();
  }, [load]);

  const handleCreate = async (e: React.FormEvent) => {
    e.preventDefault();
    setCreating(true);
    setError(null);
    try {
      await api.createBusiness({
        name: bizName,
        website_url: bizUrl,
        description: bizDesc || null,
        industry: bizIndustry || null,
        location: bizLocation || null,
        contact_email: bizEmail || null,
        is_approved: bizApproved,
        is_publicly_discoverable: bizPublic,
      });
      setCreateOpen(false);
      setBizName("");
      setBizUrl("");
      setBizDesc("");
      setBizIndustry("");
      setBizLocation("");
      setBizEmail("");
      notify("Business profile created", "success");
      await load();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to create business");
    } finally {
      setCreating(false);
    }
  };

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return businesses.filter((b) => {
      if (statusFilter === "approved" && !b.is_approved) return false;
      if (statusFilter === "public" && (!b.is_approved || !b.is_publicly_discoverable))
        return false;
      if (statusFilter === "draft" && b.is_approved) return false;
      if (!q) return true;
      return (
        b.name.toLowerCase().includes(q) ||
        b.website_url.toLowerCase().includes(q) ||
        (b.industry || "").toLowerCase().includes(q)
      );
    });
  }, [businesses, query, statusFilter]);

  return (
    <div className="space-y-5">
      <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3">
        <div>
          <h1 className="text-[18px] font-semibold tracking-tight text-[var(--text-primary)]">
            Businesses
          </h1>
          <p className="text-[13px] text-[var(--text-secondary)] mt-0.5">
            Manage extracted or manually created business profiles, approval status, and agent permissions.
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <Link
            href="/readiness"
            className="inline-flex items-center gap-1.5 h-8 px-3 rounded-md border border-[var(--border-hairline)] bg-[var(--bg-surface)] hover:border-[var(--border-strong)] text-[12.5px] font-medium text-[var(--text-primary)]"
          >
            <CheckCircle2 className="h-3.5 w-3.5 text-[var(--text-tertiary)]" />
            Readiness
          </Link>
          <Link
            href="/scanner"
            className="inline-flex items-center gap-1.5 h-8 px-3 rounded-md border border-[var(--border-hairline)] bg-[var(--bg-surface)] hover:border-[var(--border-strong)] text-[12.5px] font-medium text-[var(--text-primary)]"
          >
            <Globe className="h-3.5 w-3.5 text-[var(--text-tertiary)]" />
            Analyze Website
          </Link>
          <Button variant="primary" onClick={() => setCreateOpen(true)}>
            <Plus className="h-3.5 w-3.5" />
            Create Business
          </Button>
        </div>
      </div>

      {/* Search & Filters */}
      <div className="infra-surface p-3 flex flex-col sm:flex-row items-stretch sm:items-center gap-3">
        <div className="relative flex-1">
          <Search className="h-3.5 w-3.5 text-[var(--text-tertiary)] absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none" />
          <Input
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Search by business name, domain, or industry..."
            className="pl-8"
          />
        </div>
        <div className="w-full sm:w-52">
          <Select
            value={statusFilter}
            onChange={(e) =>
              setStatusFilter(e.target.value as "all" | "approved" | "public" | "draft")
            }
          >
            <option value="all">All Visibility ({businesses.length})</option>
            <option value="approved">Approved Only</option>
            <option value="public">Publicly Discoverable</option>
            <option value="draft">Draft / Pending</option>
          </Select>
        </div>
      </div>

      {error && <ErrorBanner message={error} onRetry={load} />}

      {loading ? (
        <LoadingState label="Loading businesses..." />
      ) : filtered.length === 0 ? (
        <EmptyState
          icon={<Building2 className="h-6 w-6" />}
          title={businesses.length === 0 ? "No businesses onboarded" : "No matching businesses"}
          description={
            businesses.length === 0
              ? "Create a business profile manually or scan a public website."
              : "Try adjusting your search query or visibility filter."
          }
          action={
            businesses.length === 0 ? (
              <Button variant="primary" onClick={() => setCreateOpen(true)}>
                <Plus className="h-3.5 w-3.5" />
                Create Business
              </Button>
            ) : undefined
          }
        />
      ) : (
        <div className="infra-surface overflow-x-auto">
          <table className="w-full text-left border-collapse">
            <thead>
              <tr className="border-b border-[var(--border-hairline)] text-[11.5px] text-[var(--text-tertiary)]">
                <th className="py-2.5 px-4 font-medium">Business</th>
                <th className="py-2.5 px-4 font-medium">Industry</th>
                <th className="py-2.5 px-4 font-medium">Approval</th>
                <th className="py-2.5 px-4 font-medium">Discoverability</th>
                <th className="py-2.5 px-4 font-medium">Updated</th>
                <th className="py-2.5 px-4 font-medium text-right">Actions</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-[var(--border-hairline)] text-[13px]">
              {filtered.map((b) => (
                <tr
                  key={b.id}
                  className="hover:bg-[var(--bg-surface-hover)] transition-colors"
                >
                  <td className="py-3 px-4">
                    <Link
                      href={`/businesses/${b.id}`}
                      className="font-medium text-[var(--text-primary)] hover:text-[var(--accent)] block"
                    >
                      {b.name || "Untitled Business"}
                    </Link>
                    <span className="text-[11.5px] font-mono text-[var(--text-tertiary)]">
                      {b.website_url}
                    </span>
                  </td>
                  <td className="py-3 px-4 text-[var(--text-secondary)]">
                    {b.industry || "â€”"}
                  </td>
                  <td className="py-3 px-4">
                    <Badge
                      variant={b.is_approved ? "success" : "warning"}
                      label={b.is_approved ? "Approved" : "Draft"}
                    />
                  </td>
                  <td className="py-3 px-4">
                    <Badge
                      variant={b.is_publicly_discoverable ? "info" : "neutral"}
                      label={b.is_publicly_discoverable ? "Public" : "Restricted"}
                    />
                  </td>
                  <td className="py-3 px-4 font-mono text-[11.5px] text-[var(--text-tertiary)] whitespace-nowrap">
                    {new Date(b.updated_at).toLocaleDateString()}
                  </td>
                  <td className="py-3 px-4 text-right whitespace-nowrap">
                    <div className="inline-flex items-center gap-3 text-[12.5px]">
                      <Link
                        href="/interactions/capabilities"
                        className="text-[var(--text-secondary)] hover:text-[var(--text-primary)] inline-flex items-center gap-1"
                        title="Configure capabilities"
                      >
                        <SlidersHorizontal className="h-3.5 w-3.5" />
                        Capabilities
                      </Link>
                      <Link
                        href={`/businesses/${b.id}`}
                        className="text-[var(--accent)] hover:underline font-medium"
                      >
                        Manage
                      </Link>
                    </div>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      {/* Create Business Modal */}
      <Modal
        open={createOpen}
        onClose={() => setCreateOpen(false)}
        title="Create Business Profile"
        description="Add your own app or business directly without relying on website scraping."
      >
        <form onSubmit={handleCreate} className="space-y-3.5">
          <div>
            <FieldLabel>Business / App Name</FieldLabel>
            <Input
              value={bizName}
              onChange={(e) => setBizName(e.target.value)}
              placeholder="e.g. My Vercel App"
              required
            />
          </div>
          <div>
            <FieldLabel>Website URL</FieldLabel>
            <Input
              value={bizUrl}
              onChange={(e) => setBizUrl(e.target.value)}
              placeholder="https://my-app.vercel.app"
              required
            />
          </div>
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <div>
              <FieldLabel>Industry</FieldLabel>
              <Input
                value={bizIndustry}
                onChange={(e) => setBizIndustry(e.target.value)}
                placeholder="Software / SaaS"
              />
            </div>
            <div>
              <FieldLabel>Contact Email</FieldLabel>
              <Input
                type="email"
                value={bizEmail}
                onChange={(e) => setBizEmail(e.target.value)}
                placeholder="hello@myapp.com"
              />
            </div>
          </div>
          <div>
            <FieldLabel>Location (Optional)</FieldLabel>
            <Input
              value={bizLocation}
              onChange={(e) => setBizLocation(e.target.value)}
              placeholder="Remote / Global"
            />
          </div>
          <div>
            <FieldLabel>Description</FieldLabel>
            <Textarea
              rows={2}
              value={bizDesc}
              onChange={(e) => setBizDesc(e.target.value)}
              placeholder="What your business or app does..."
            />
          </div>
          <div className="flex flex-wrap gap-4 pt-1 text-[12.5px] text-[var(--text-secondary)]">
            <label className="inline-flex items-center gap-2 cursor-pointer">
              <input
                type="checkbox"
                checked={bizApproved}
                onChange={(e) => setBizApproved(e.target.checked)}
              />
              Approve for agent access
            </label>
            <label className="inline-flex items-center gap-2 cursor-pointer">
              <input
                type="checkbox"
                checked={bizPublic}
                onChange={(e) => setBizPublic(e.target.checked)}
              />
              Publicly discoverable
            </label>
          </div>
          <div className="flex justify-end gap-2 pt-2">
            <Button variant="secondary" onClick={() => setCreateOpen(false)}>
              Cancel
            </Button>
            <Button type="submit" variant="primary" loading={creating}>
              Create Business
            </Button>
          </div>
        </form>
      </Modal>
    </div>
  );
}
