"use client";

import Link from "next/link";
import { useParams } from "next/navigation";
import { useCallback, useEffect, useState } from "react";
import { CheckCircle2, Clock, Lock, Send, XCircle } from "lucide-react";
import { api } from "@/lib/api";
import type { AgentRequestDetail } from "@/types/agentlayer";
import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { CopyButton } from "@/components/ui/CopyButton";
import { Textarea } from "@/components/ui/Input";
import { ErrorBanner, LoadingState } from "@/components/ui/States";
import { useToast } from "@/components/ui/Toast";
import { requestStatusVariant } from "@/components/StatusBadge";

export default function RequestDetailPage() {
  const params = useParams<{ id: string }>();
  const requestId = params.id;

  const [detail, setDetail] = useState<AgentRequestDetail | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [actionBusy, setActionBusy] = useState(false);
  const [responseText, setResponseText] = useState("");
  const [showRawJson, setShowRawJson] = useState(false);
  const { notify } = useToast();

  const load = useCallback(async () => {
    setError(null);
    try {
      const data = await api.getIncomingRequestDetail(requestId);
      setDetail(data);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load request");
    } finally {
      setLoading(false);
    }
  }, [requestId]);

  useEffect(() => {
    load();
  }, [load]);

  const handleTransition = async (action: "review" | "accept" | "reject" | "close") => {
    setActionBusy(true);
    setError(null);
    try {
      await api.transitionRequestStatus(requestId, action);
      notify(`Request marked as ${action}`, "success");
      await load();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to update request status");
    } finally {
      setActionBusy(false);
    }
  };

  const handleSendResponse = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!responseText.trim()) return;
    setActionBusy(true);
    setError(null);
    try {
      await api.createBusinessResponse(requestId, responseText.trim());
      setResponseText("");
      notify("Business response recorded", "success");
      await load();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to submit response");
    } finally {
      setActionBusy(false);
    }
  };

  if (loading) return <LoadingState label="Loading request details..." />;
  if (!detail) {
    return (
      <div className="space-y-4">
        <ErrorBanner message={error || "Request not found"} onRetry={load} />
        <Link href="/interactions" className="text-[13px] text-[var(--accent)] hover:underline">
          Back to Incoming Requests
        </Link>
      </div>
    );
  }

  const { request, responses, events } = detail;
  const canReview = request.status === "submitted";
  const canAcceptOrReject =
    request.status === "submitted" || request.status === "under_review";
  const canRespond = request.status !== "closed" && request.status !== "rejected";
  const canClose = request.status !== "closed";

  return (
    <div className="space-y-6 max-w-5xl">
      {/* Header */}
      <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3">
        <div>
          <div className="flex items-center gap-2.5 flex-wrap">
            <h1 className="text-[18px] font-semibold tracking-tight text-[var(--text-primary)]">
              {request.capability_name}
            </h1>
            <Badge
              variant={requestStatusVariant(request.status)}
              label={request.status.replace("_", " ")}
            />
          </div>
          <div className="flex items-center gap-2 text-[12px] text-[var(--text-tertiary)] mt-1 font-mono">
            <span>{request.id}</span>
            <CopyButton value={request.id} label="Copy ID" toastMessage="Request ID copied" />
          </div>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          {canReview && (
            <Button
              variant="secondary"
              size="sm"
              disabled={actionBusy}
              onClick={() => handleTransition("review")}
            >
              <Clock className="h-3.5 w-3.5 text-[var(--warning)]" />
              Mark Under Review
            </Button>
          )}
          {canAcceptOrReject && (
            <>
              <Button
                variant="primary"
                size="sm"
                disabled={actionBusy}
                onClick={() => handleTransition("accept")}
              >
                <CheckCircle2 className="h-3.5 w-3.5" />
                Accept
              </Button>
              <Button
                variant="danger"
                size="sm"
                disabled={actionBusy}
                onClick={() => handleTransition("reject")}
              >
                <XCircle className="h-3.5 w-3.5" />
                Reject
              </Button>
            </>
          )}
          {canClose && (
            <Button
              variant="secondary"
              size="sm"
              disabled={actionBusy}
              onClick={() => handleTransition("close")}
            >
              <Lock className="h-3.5 w-3.5" />
              Close
            </Button>
          )}
        </div>
      </div>

      {error && <ErrorBanner message={error} />}

      {/* Context Strip */}
      <div className="infra-surface p-4 grid grid-cols-1 sm:grid-cols-4 gap-4 text-[12.5px]">
        <div>
          <div className="text-[11px] text-[var(--text-tertiary)]">Business</div>
          <Link
            href={`/businesses/${request.business_id}`}
            className="font-medium text-[var(--text-primary)] hover:text-[var(--accent)]"
          >
            {request.business_name}
          </Link>
        </div>
        <div>
          <div className="text-[11px] text-[var(--text-tertiary)]">Requesting Agent</div>
          <Link
            href={`/agents/${request.agent_id}`}
            className="font-medium text-[var(--accent)] hover:underline"
          >
            {request.agent_name}
          </Link>
        </div>
        <div>
          <div className="text-[11px] text-[var(--text-tertiary)]">Capability Type</div>
          <span className="font-mono text-[var(--text-primary)]">{request.request_type}</span>
        </div>
        <div>
          <div className="text-[11px] text-[var(--text-tertiary)]">Submitted At</div>
          <span className="font-mono text-[var(--text-secondary)]">
            {new Date(request.created_at).toLocaleString()}
          </span>
        </div>
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-5">
        {/* Left 2 cols: Submitted Info + Business Responses */}
        <div className="lg:col-span-2 space-y-5">
          {/* 1. Submitted Information */}
          <section className="infra-surface p-5 space-y-3">
            <div className="flex items-center justify-between">
              <h2 className="text-[13.5px] font-semibold text-[var(--text-primary)]">
                Submitted Information
              </h2>
              <button
                type="button"
                onClick={() => setShowRawJson(!showRawJson)}
                className="text-[12px] font-mono text-[var(--accent)] hover:underline cursor-pointer"
              >
                {showRawJson ? "Structured View" : "Raw JSON"}
              </button>
            </div>

            {showRawJson ? (
              <pre className="infra-elevated p-3.5 text-[12px] font-mono overflow-x-auto">
                {JSON.stringify(request.payload, null, 2)}
              </pre>
            ) : (
              <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
                {Object.entries(request.payload).map(([key, val]) => (
                  <div key={key} className="infra-elevated p-3">
                    <div className="text-[11px] font-mono text-[var(--text-tertiary)] mb-1">
                      {key}
                    </div>
                    <div className="text-[13px] text-[var(--text-primary)] whitespace-pre-wrap break-words">
                      {typeof val === "string" ? val : JSON.stringify(val)}
                    </div>
                  </div>
                ))}
              </div>
            )}
          </section>

          {/* 2. Business Responses */}
          <section className="infra-surface p-5 space-y-4">
            <div className="flex items-center justify-between">
              <h2 className="text-[13.5px] font-semibold text-[var(--text-primary)]">
                Business Responses
              </h2>
              <span className="text-[11.5px] font-mono text-[var(--text-tertiary)]">
                {responses.length} recorded
              </span>
            </div>

            {responses.length === 0 ? (
              <p className="text-[12.5px] text-[var(--text-secondary)]">
                No business response has been issued yet.
              </p>
            ) : (
              <div className="space-y-2.5">
                {responses.map((resp) => (
                  <div key={resp.id} className="infra-elevated p-3.5 space-y-1.5">
                    <div className="flex items-center justify-between text-[11.5px] text-[var(--text-tertiary)] font-mono">
                      <span>{resp.responding_user_id}</span>
                      <span>{new Date(resp.created_at).toLocaleString()}</span>
                    </div>
                    <p className="text-[13px] text-[var(--text-primary)] whitespace-pre-wrap">
                      {resp.content}
                    </p>
                  </div>
                ))}
              </div>
            )}

            {canRespond && (
              <form onSubmit={handleSendResponse} className="space-y-2.5 pt-2 border-t border-[var(--border-hairline)]">
                <Textarea
                  rows={3}
                  value={responseText}
                  onChange={(e) => setResponseText(e.target.value)}
                  placeholder="Write an official business response for the requesting agent..."
                  required
                />
                <div className="flex justify-end">
                  <Button
                    type="submit"
                    variant="primary"
                    loading={actionBusy}
                    disabled={!responseText.trim()}
                  >
                    <Send className="h-3.5 w-3.5" />
                    Send Response
                  </Button>
                </div>
              </form>
            )}
          </section>
        </div>

        {/* 3. Request History */}
        <section className="infra-surface p-5 space-y-3 h-fit">
          <h2 className="text-[13.5px] font-semibold text-[var(--text-primary)]">
            Request History
          </h2>
          <div className="space-y-3">
            {events.map((ev) => (
              <div
                key={ev.id}
                className="relative pl-4 border-l border-[var(--border-strong)] space-y-0.5"
              >
                <span className="absolute -left-[4.5px] top-1.5 h-2 w-2 rounded-full bg-[var(--accent)]" />
                <div className="text-[12px] font-mono font-medium text-[var(--text-primary)]">
                  {ev.event_type}
                </div>
                <div className="text-[11.5px] text-[var(--text-secondary)]">
                  Actor: {ev.actor_type} ({ev.actor_id})
                </div>
                <div className="text-[11px] font-mono text-[var(--text-tertiary)]">
                  {new Date(ev.created_at).toLocaleString()}
                </div>
              </div>
            ))}
          </div>
        </section>
      </div>
    </div>
  );
}
