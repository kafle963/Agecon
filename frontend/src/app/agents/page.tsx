"use client";

import Link from "next/link";
import { useCallback, useEffect, useState } from "react";
import { KeyRound, Plus, RotateCw, ShieldAlert, Trash2 } from "lucide-react";
import { api } from "@/lib/api";
import type { RegisteredAgent } from "@/types/agentlayer";
import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { CopyButton } from "@/components/ui/CopyButton";
import { FieldLabel, Input, Textarea } from "@/components/ui/Input";
import { Modal } from "@/components/ui/Modal";
import { EmptyState, ErrorBanner, LoadingState } from "@/components/ui/States";
import { useToast } from "@/components/ui/Toast";

export default function ApiKeysPage() {
  const [agents, setAgents] = useState<RegisteredAgent[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [modalOpen, setModalOpen] = useState(false);

  const [name, setName] = useState("");
  const [description, setDescription] = useState("");
  const [developerName, setDeveloperName] = useState("");
  const [developerEmail, setDeveloperEmail] = useState("");
  const [rateLimit, setRateLimit] = useState(60);
  const [submitting, setSubmitting] = useState(false);

  const [revealedKey, setRevealedKey] = useState<{
    name: string;
    key: string;
    context: string;
  } | null>(null);

  const { notify } = useToast();

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const list = await api.listAgents();
      setAgents(list);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load registered agents");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    load();
  }, [load]);

  const handleRegister = async (e: React.FormEvent) => {
    e.preventDefault();
    setSubmitting(true);
    setError(null);
    try {
      const res = await api.registerAgent({
        name,
        description: description || null,
        developer_name: developerName,
        developer_email: developerEmail,
        rate_limit_per_minute: rateLimit,
      });
      setRevealedKey({
        name: res.agent.name,
        key: res.api_key,
        context: "Created",
      });
      setName("");
      setDescription("");
      setDeveloperName("");
      setDeveloperEmail("");
      setModalOpen(false);
      notify("Agent registered and API key issued", "success");
      await load();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Registration failed");
    } finally {
      setSubmitting(false);
    }
  };

  const handleRotate = async (agent: RegisteredAgent) => {
    setError(null);
    try {
      const res = await api.rotateAgentKey(agent.id);
      setRevealedKey({
        name: agent.name,
        key: res.api_key,
        context: "Rotated",
      });
      notify(`Rotated API key for ${agent.name}`, "success");
      await load();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Key rotation failed");
    }
  };

  const handleRevoke = async (agent: RegisteredAgent) => {
    setError(null);
    try {
      await api.revokeAgent(agent.id);
      notify(`Revoked ${agent.name}`, "info");
      await load();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Revocation failed");
    }
  };

  return (
    <div className="space-y-5">
      <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3">
        <div>
          <h1 className="text-[18px] font-semibold tracking-tight text-[var(--text-primary)]">
            API Keys & Registered Agents
          </h1>
          <p className="text-[13px] text-[var(--text-secondary)] mt-0.5">
            Issue SHA-256 hashed credentials for external agents. Secret keys are shown once at creation or rotation.
          </p>
        </div>

        <Button variant="primary" onClick={() => setModalOpen(true)}>
          <Plus className="h-3.5 w-3.5" />
          Create API Key
        </Button>
      </div>

      {error && <ErrorBanner message={error} onRetry={load} />}

      {/* One-time Secret Key Reveal */}
      {revealedKey && (
        <div className="rounded-lg border border-[var(--warning-border)] bg-[var(--warning-soft)] p-4 space-y-3">
          <div className="flex items-start justify-between gap-3">
            <div className="flex items-start gap-2.5">
              <ShieldAlert className="h-4 w-4 text-[var(--warning)] shrink-0 mt-0.5" />
              <div>
                <p className="text-[13px] font-semibold text-[var(--text-primary)]">
                  {revealedKey.context} API key for {revealedKey.name}
                </p>
                <p className="text-[12px] text-[var(--text-secondary)]">
                  Store this secret key securely now. Agecon stores only its SHA-256 hash and will never display it again.
                </p>
              </div>
            </div>
            <button
              type="button"
              onClick={() => setRevealedKey(null)}
              className="text-[12px] text-[var(--text-secondary)] hover:text-[var(--text-primary)] cursor-pointer"
            >
              Dismiss
            </button>
          </div>
          <div className="infra-elevated px-3 py-2 flex items-center justify-between gap-3">
            <code className="text-[12px] font-mono text-[var(--text-primary)] truncate">
              {revealedKey.key}
            </code>
            <CopyButton value={revealedKey.key} toastMessage="API key copied" />
          </div>
        </div>
      )}

      {loading ? (
        <LoadingState label="Loading registered agents..." />
      ) : agents.length === 0 ? (
        <EmptyState
          icon={<KeyRound className="h-6 w-6" />}
          title="No API keys issued"
          description="Register an external AI agent to generate an API key and grant business-level permissions."
          action={
            <Button variant="primary" onClick={() => setModalOpen(true)}>
              <Plus className="h-3.5 w-3.5" />
              Create API Key
            </Button>
          }
        />
      ) : (
        <div className="infra-surface overflow-x-auto">
          <table className="w-full text-left border-collapse">
            <thead>
              <tr className="border-b border-[var(--border-hairline)] text-[11.5px] text-[var(--text-tertiary)]">
                <th className="py-2.5 px-4 font-medium">Agent / Key Name</th>
                <th className="py-2.5 px-4 font-medium">Key Prefix</th>
                <th className="py-2.5 px-4 font-medium">Rate Limit</th>
                <th className="py-2.5 px-4 font-medium">Requests</th>
                <th className="py-2.5 px-4 font-medium">Last Used</th>
                <th className="py-2.5 px-4 font-medium">Status</th>
                <th className="py-2.5 px-4 font-medium text-right">Actions</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-[var(--border-hairline)] text-[12.5px]">
              {agents.map((agent) => {
                const activeKey = agent.keys.find((k) => k.status === "active");
                return (
                  <tr
                    key={agent.id}
                    className="hover:bg-[var(--bg-surface-hover)] transition-colors"
                  >
                    <td className="py-3 px-4">
                      <Link
                        href={`/agents/${agent.id}`}
                        className="font-medium text-[var(--text-primary)] hover:text-[var(--accent)] block"
                      >
                        {agent.name}
                      </Link>
                      <span className="text-[11.5px] text-[var(--text-tertiary)]">
                        {agent.developer_name} ({agent.developer_email})
                      </span>
                    </td>
                    <td className="py-3 px-4 font-mono text-[12px] text-[var(--text-secondary)]">
                      {activeKey ? activeKey.key_prefix : "â€”"}
                    </td>
                    <td className="py-3 px-4 font-mono text-[var(--text-secondary)]">
                      {agent.rate_limit_per_minute}/min
                    </td>
                    <td className="py-3 px-4 font-mono tabular-nums text-[var(--text-primary)]">
                      {agent.request_count}
                    </td>
                    <td className="py-3 px-4 font-mono text-[11.5px] text-[var(--text-tertiary)] whitespace-nowrap">
                      {agent.last_used_at
                        ? new Date(agent.last_used_at).toLocaleString()
                        : "Never"}
                    </td>
                    <td className="py-3 px-4">
                      <Badge
                        variant={agent.status === "active" ? "success" : "error"}
                        label={agent.status}
                      />
                    </td>
                    <td className="py-3 px-4 text-right whitespace-nowrap">
                      <div className="inline-flex items-center gap-1.5">
                        {agent.status === "active" && (
                          <>
                            <Button
                              variant="ghost"
                              size="sm"
                              onClick={() => handleRotate(agent)}
                              title="Rotate API key"
                            >
                              <RotateCw className="h-3 w-3" />
                              Rotate
                            </Button>
                            <Button
                              variant="ghost"
                              size="sm"
                              onClick={() => handleRevoke(agent)}
                              title="Revoke agent"
                              className="text-[var(--danger)] hover:opacity-80"
                            >
                              <Trash2 className="h-3 w-3" />
                              Revoke
                            </Button>
                          </>
                        )}
                        <Link
                          href={`/agents/${agent.id}`}
                          className="text-[12px] font-medium text-[var(--accent)] hover:underline ml-1"
                        >
                          Details
                        </Link>
                      </div>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      )}

      {/* Register Agent Modal */}
      <Modal
        open={modalOpen}
        onClose={() => setModalOpen(false)}
        title="Register External Agent"
        description="Creates an agent identity and issues a one-time API key."
      >
        <form onSubmit={handleRegister} className="space-y-3.5">
          <div>
            <FieldLabel>Agent Name</FieldLabel>
            <Input
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="e.g. Procurement Assistant"
              required
            />
          </div>
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <div>
              <FieldLabel>Developer / Organization</FieldLabel>
              <Input
                value={developerName}
                onChange={(e) => setDeveloperName(e.target.value)}
                placeholder="Acme Labs"
                required
              />
            </div>
            <div>
              <FieldLabel>Developer Email</FieldLabel>
              <Input
                type="email"
                value={developerEmail}
                onChange={(e) => setDeveloperEmail(e.target.value)}
                placeholder="dev@acme.test"
                required
              />
            </div>
          </div>
          <div>
            <FieldLabel hint="Requests per 60s window">Rate Limit</FieldLabel>
            <Input
              type="number"
              min={1}
              max={600}
              value={rateLimit}
              onChange={(e) => setRateLimit(Number(e.target.value) || 60)}
            />
          </div>
          <div>
            <FieldLabel>Description (Optional)</FieldLabel>
            <Textarea
              rows={2}
              value={description}
              onChange={(e) => setDescription(e.target.value)}
              placeholder="Purpose and scope of this agent..."
            />
          </div>
          <div className="flex justify-end gap-2 pt-2">
            <Button variant="secondary" onClick={() => setModalOpen(false)}>
              Cancel
            </Button>
            <Button type="submit" variant="primary" loading={submitting}>
              Create Key
            </Button>
          </div>
        </form>
      </Modal>
    </div>
  );
}
