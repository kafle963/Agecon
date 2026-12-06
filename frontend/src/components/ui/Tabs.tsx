"use client";

export interface TabOption {
  value: string;
  label: string;
  count?: number;
}

export function Tabs({
  options,
  value,
  onChange,
}: {
  options: TabOption[];
  value: string;
  onChange: (value: string) => void;
}) {
  return (
    <div
      role="tablist"
      className="flex flex-wrap sm:flex-nowrap items-center gap-2 border-b border-[var(--border-hairline)] w-full overflow-x-auto [scrollbar-width:none] [-ms-overflow-style:none] [&::-webkit-scrollbar]:hidden"
    >
      {options.map((opt) => {
        const active = opt.value === value;
        return (
          <button
            key={opt.value}
            type="button"
            role="tab"
            aria-selected={active}
            onClick={() => onChange(opt.value)}
            className={`relative px-2.5 py-2.5 text-[13px] font-medium whitespace-nowrap transition-colors cursor-pointer active:translate-y-[1px] ${
              active
                ? "text-[var(--text-primary)]"
                : "text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
            }`}
          >
            <span className="inline-flex items-center gap-1.5">
              {active && <span className="h-1.5 w-1.5 rounded-full bg-[var(--accent)]" />}
              {opt.label}
              {opt.count !== undefined && (
                <span className="text-[11.5px] text-[var(--text-tertiary)] tabular-nums">
                  ({opt.count})
                </span>
              )}
            </span>
            {active && (
              <span className="absolute left-0 right-0 bottom-0 h-[2px] bg-[var(--accent)] rounded-full" />
            )}
          </button>
        );
      })}
    </div>
  );
}
