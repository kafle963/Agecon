import { Badge, type BadgeVariant } from "@/components/ui/Badge";

export function StatusBadge({
  variant,
  label,
}: {
  variant: BadgeVariant;
  label: string;
}) {
  return <Badge variant={variant} label={label} />;
}

export function requestStatusVariant(status: string): BadgeVariant {
  switch (status) {
    case "accepted":
    case "answered":
      return "success";
    case "submitted":
    case "under_review":
      return "warning";
    case "rejected":
      return "error";
    default:
      return "neutral";
  }
}
