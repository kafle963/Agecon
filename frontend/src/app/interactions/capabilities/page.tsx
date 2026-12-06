"use client";

import { useCallback, useEffect, useMemo, useState } from "react";
import { Save } from "lucide-react";
import { api } from "@/lib/api";
import type {
  BusinessCapability,
  BusinessSummary,
  CapabilityTemplate,
} from "@/types/agentlayer";
import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { CopyButton } from "@/components/ui/CopyButton";
import { FieldLabel, Input, Select, Textarea } from "@/components/ui/Input";
import { ErrorBanner, LoadingState } from "@/components/ui/States";
import { useToast } from "@/components/ui/Toast";

export default function CapabilityManagementPage() {
  const [businesses, setBusinesses] = useState<BusinessSummary[]>([]);
  const [selectedBusinessId, setSelectedBusinessId] = useState("");
  const [templates, setTemplates] = useState<CapabilityTemplate[]>([]);
  const [capabilities, setCapabilities] = useState<BusinessCapability[]>([]);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const [selectedType, setSelectedType] = useState("submit_enquiry");
  const [name, setName] = useState("");
  const [description, setDescription] = useState("");
  const [requiredFields, setRequiredFields] = useState<string[]>([]);
  const [optionalFields, setOptionalFields] = useState<string[]>([]);

  const { notify } = useToast();

  const activeTemplate = useMemo(
    () => templates.find((t) => t.capability_type === selectedType) || null,
    [templates, selectedType]
  );

  const loadCapabilities = useCallback(async (businessId: string) => {
    if (!businessId) return;
    setLoading(true);
    setError(null);
    try {
      const list = await api.listBusinessCapabilities(businessId);
      setCapabilities(list);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load capabilities");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    Promise.all([api.listBusinesses(), api.listCapabilityTemplates()])
      .then(([bizList, tplList]) => {
        setBusinesses(bizList);
        setTemplates(tplList);
        if (bizList.length > 0) {
          setSelectedBusinessId(bizList[0].id);
        } else {
          setLoading(false);
        }
        if (tplList.length > 0) {
          const first = tplList[0];
          setSelectedType(first.capability_type);
          setName(first.default_name);
          setDescription(first.default_description);
          setRequiredFields(first.default_required_fields);
          setOptionalFields(first.default_optional_fields);
        }
      })
      .catch((err) => {
        setError(err instanceof Error ? err.message : "Failed to initialize");
        setLoading(false);
      });
  }, []);

  useEffect(() => {
    if (selectedBusinessId) {
      loadCapabilities(selectedBusinessId);
    }
  }, [selectedBusinessId, loadCapabilities]);

  const handleTemplateChange = (capType: string) => {
    setSelectedType(capType);
    const existing = capabilities.find((c) => c.capability_type === capType);
    if (existing) {
      setName(existing.name);
      setDescription(existing.description);
      setRequiredFields(existing.required_fields);
      setOptionalFields(existing.optional_fields);
      return;
    }
    const tpl = templates.find((t) => t.capability_type === capType);
    if (tpl) {
      setName(tpl.default_name);
      setDescription(tpl.default_description);
      setRequiredFields(tpl.default_required_fields);
      setOptionalFields(tpl.default_optional_fields);
    }
  };

  const toggleFieldMode = (field: string, target: "required" | "optional" | "none") => {
    setRequiredFields((prev) => prev.filter((f) => f !== field));
    setOptionalFields((prev) => prev.filter((f) => f !== field));
    if (target === "required") {
      setRequiredFields((prev) => [...prev, field]);
    } else if (target === "optional") {
      setOptionalFields((prev) => [...prev, field]);
    }
  };

  const handleSaveCapability = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!selectedBusinessId) return;
    setSaving(true);
    setError(null);
    try {
      await api.upsertBusinessCapability(selectedBusinessId, {
        capability_type: selectedType,
        name,
        description,
        required_fields: requiredFields,
        optional_fields: optionalFields,
        is_enabled: true,
        owner_approved: true,
      });
      notify("Capability saved and enabled", "success");
      await loadCapabilities(selectedBusinessId);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to save capability");
    } finally {
      setSaving(false);
    }
  };

  const handleToggleEnabled = async (cap: BusinessCapability) => {
    setError(null);
    try {
      await api.updateBusinessCapability(selectedBusinessId, cap.id, {
        is_enabled: !cap.is_enabled,
      });
      notify(
        `${cap.name} ${cap.is_enabled ? "disabled" : "enabled"}`,
        "info"
      );
      await loadCapabilities(selectedBusinessId);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to toggle capability");
    }
  };

  const samplePayloadPreview = useMemo(() => {
    const obj: Record<string, string | number> = {};
    for (const f of [...requiredFields, ...optionalFields]) {
      if (f === "quantity") obj[f] = 10;
      else if (f === "contact_email") obj[f] = "agent@example.com";
      else if (f === "preferred_date") obj[f] = "2026-12-15";
      else obj[f] = `<${f}>`;
    }
    return JSON.stringify(obj, null, 2);
  }, [requiredFields, optionalFields]);

  return (
    <div className="space-y-6">
      <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3">
        <div>
          <h1 className="text-[18px] font-semibold tracking-tight text-[var(--text-primary)]">
            Capability Management
          </h1>
          <p className="text-[13px] text-[var(--text-secondary)] mt-0.5">
            Configure predefined, schema-validated interactions accepted from external agents.
          </p>
        </div>

        <div className="w-full sm:w-64">
          <Select
            value={selectedBusinessId}
            onChange={(e) => setSelectedBusinessId(e.target.value)}
          >
            {businesses.map((b) => (
              <option key={b.id} value={b.id}>
                {b.name || b.website_url}
              </option>
            ))}
          </Select>
        </div>
      </div>

      {error && <ErrorBanner message={error} />}

      {/* Configured Capabilities */}
      <section className="space-y-2.5">
        <h2 className="text-[13px] font-semibold text-[var(--text-primary)]">
          Configured Capabilities
        </h2>
        {loading ? (
          <LoadingState label="Loading capabilities..." />
        ) : capabilities.length === 0 ? (
          <div className="infra-surface p-6 text-[13px] text-[var(--text-secondary)]">
            No capabilities configured for this business yet. Save a capability below to enable agent interactions.
          </div>
        ) : (
          <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
            {capabilities.map((cap) => (
              <div
                key={cap.id}
                className="infra-surface p-4 flex flex-col justify-between gap-3"
              >
                <div className="space-y-1.5">
                  <div className="flex items-start justify-between gap-2">
                    <div>
                      <div className="text-[13.5px] font-semibold text-[var(--text-primary)]">
                        {cap.name}
                      </div>
                      <div className="text-[11px] font-mono text-[var(--text-tertiary)]">
                        {cap.capability_type}
                      </div>
                    </div>
                    <Badge
                      variant={cap.is_enabled ? "success" : "neutral"}
                      label={cap.is_enabled ? "Enabled" : "Disabled"}
                    />
                  </div>
                  <p className="text-[12.5px] text-[var(--text-secondary)]">{cap.description}</p>
                  <div className="text-[11.5px] font-mono text-[var(--text-tertiary)]">
                    Required: {cap.required_fields.join(", ") || "none"}
                  </div>
                </div>

                <div className="flex items-center gap-2 pt-2 border-t border-[var(--border-hairline)]">
                  <Button
                    variant="secondary"
                    size="sm"
                    onClick={() => handleToggleEnabled(cap)}
                  >
                    {cap.is_enabled ? "Disable" : "Enable"}
                  </Button>
                  <Button
                    variant="ghost"
                    size="sm"
                    onClick={() => handleTemplateChange(cap.capability_type)}
                  >
                    Edit Schema
                  </Button>
                </div>
              </div>
            ))}
          </div>
        )}
      </section>

      {/* Editor + Live Schema Preview */}
      <div className="grid grid-cols-1 lg:grid-cols-3 gap-5">
        <form onSubmit={handleSaveCapability} className="infra-surface p-5 space-y-4 lg:col-span-2">
          <h2 className="text-[14px] font-semibold text-[var(--text-primary)]">
            Configure Capability
          </h2>

          <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
            <div>
              <FieldLabel>Capability Type</FieldLabel>
              <Select
                value={selectedType}
                onChange={(e) => handleTemplateChange(e.target.value)}
              >
                {templates.map((t) => (
                  <option key={t.capability_type} value={t.capability_type}>
                    {t.default_name} ({t.capability_type})
                  </option>
                ))}
              </Select>
            </div>
            <div>
              <FieldLabel>Display Name</FieldLabel>
              <Input value={name} onChange={(e) => setName(e.target.value)} required />
            </div>
          </div>

          <div>
            <FieldLabel>Description</FieldLabel>
            <Textarea
              rows={2}
              value={description}
              onChange={(e) => setDescription(e.target.value)}
              required
            />
          </div>

          {activeTemplate && (
            <div className="space-y-2">
              <FieldLabel hint="Strict allowlist per capability">
                Allowed Schema Fields
              </FieldLabel>
              <div className="grid grid-cols-1 sm:grid-cols-2 gap-2">
                {activeTemplate.allowed_fields.map((field) => {
                  const mode = requiredFields.includes(field)
                    ? "required"
                    : optionalFields.includes(field)
                    ? "optional"
                    : "none";
                  return (
                    <div
                      key={field}
                      className="infra-elevated px-3 py-2 flex items-center justify-between gap-2 text-[12.5px]"
                    >
                      <span className="font-mono text-[var(--text-primary)]">{field}</span>
                      <select
                        value={mode}
                        onChange={(e) =>
                          toggleFieldMode(
                            field,
                            e.target.value as "required" | "optional" | "none"
                          )
                        }
                        className="infra-input h-7 px-2 text-[12px]"
                      >
                        <option value="required">Required</option>
                        <option value="optional">Optional</option>
                        <option value="none">Disabled</option>
                      </select>
                    </div>
                  );
                })}
              </div>
            </div>
          )}

          <div className="flex justify-end pt-1">
            <Button
              type="submit"
              variant="primary"
              loading={saving}
              disabled={!selectedBusinessId}
            >
              <Save className="h-3.5 w-3.5" />
              Save Capability
            </Button>
          </div>
        </form>

        <div className="infra-surface p-5 space-y-3 h-fit">
          <div className="flex items-center justify-between">
            <h2 className="text-[13.5px] font-semibold text-[var(--text-primary)]">
              Agent Payload Preview
            </h2>
            <CopyButton value={samplePayloadPreview} toastMessage="Sample payload copied" />
          </div>
          <p className="text-[12px] text-[var(--text-secondary)]">
            External agents must match this strict JSON object shape when submitting requests.
          </p>
          <pre className="infra-elevated p-3 text-[12px] font-mono overflow-x-auto text-[var(--text-primary)]">
            {samplePayloadPreview}
          </pre>
        </div>
      </div>
    </div>
  );
}
