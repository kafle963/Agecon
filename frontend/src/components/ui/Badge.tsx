"use client";

export type BadgeVariant = "success" | "warning" | "error" | "info" | "neutral";

export function Badge({
  variant = "neutral",
  label,
}: {
  variant?: BadgeVariant;
  label: string;
  dot?: boolean;
}) {
  const styles = {
    success:
      "bg-[var(--success-soft)] text-[var(--success)] border-[var(--success-border)]",
    warning:
      "bg-[var(--warning-soft)] text-[var(--warning)] border-[var(--warning-border)]",
    error:
      "bg-[var(--danger-soft)] text-[var(--danger)] border-[var(--danger-border)]",
    info:
      "bg-[var(--primary-soft)] text-[var(--primary)] border-[var(--primary)]/25",
    neutral:
      "bg-[var(--bg)] text-[var(--text-body)] border-[var(--card-border)]",
  }[variant];

  return (
    <span
      className={`inline-flex items-center px-2.5 py-0.5 rounded-full border text-[11.5px] font-medium whitespace-nowrap ${styles}`}
    >
      {label}
    </span>
  );
}
