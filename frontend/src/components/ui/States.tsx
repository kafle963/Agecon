"use client";

import { AlertCircle, Loader2, RefreshCw } from "lucide-react";
import { Button } from "./Button";

export function LoadingState({ label = "Loading..." }: { label?: string }) {
  return (
    <div className="infra-surface p-10 flex flex-col items-center justify-center gap-2.5 text-[13px] text-[var(--text-secondary)]">
      <Loader2 className="h-4 w-4 animate-spin text-[var(--text-tertiary)]" />
      <span>{label}</span>
    </div>
  );
}

export function EmptyState({
  icon,
  title,
  description,
  action,
}: {
  icon?: React.ReactNode;
  title: string;
  description: string;
  action?: React.ReactNode;
}) {
  return (
    <div className="infra-surface p-10 flex flex-col items-center justify-center text-center gap-2.5">
      {icon && <div className="text-[var(--text-tertiary)] mb-0.5">{icon}</div>}
      <p className="text-[13.5px] font-medium text-[var(--text-primary)]">{title}</p>
      <p className="text-[12.5px] text-[var(--text-secondary)] max-w-md">{description}</p>
      {action && <div className="mt-2">{action}</div>}
    </div>
  );
}

export function ErrorBanner({
  message,
  onRetry,
}: {
  message: string;
  onRetry?: () => void;
}) {
  return (
    <div className="rounded-xl border border-[var(--danger-border)] bg-[var(--danger-soft)] px-4 py-3 flex items-center justify-between gap-4">
      <div className="flex items-center gap-2.5 text-[13px] text-[var(--danger)]">
        <AlertCircle className="h-4 w-4 shrink-0" />
        <span>{message}</span>
      </div>
      {onRetry && (
        <Button variant="secondary" size="sm" onClick={onRetry}>
          <RefreshCw className="h-3 w-3" />
          Retry
        </Button>
      )}
    </div>
  );
}
