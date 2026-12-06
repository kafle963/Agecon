"use client";

import { useEffect, useState } from "react";
import { api } from "@/lib/api";
import type { SettingsStatus } from "@/types/agentlayer";
import { StatusBadge } from "@/components/StatusBadge";
import { SegmentedControl } from "@/components/SegmentedControl";
import { useTheme } from "@/components/ThemeProvider";

export default function SettingsPage() {
  const [settings, setSettings] = useState<SettingsStatus | null>(null);
  const [error, setError] = useState<string | null>(null);
  const { theme, setTheme } = useTheme();

  useEffect(() => {
    api
      .getSettings()
      .then(setSettings)
      .catch((err) =>
        setError(err instanceof Error ? err.message : "Failed to load settings")
      );
  }, []);

  return (
    <div className="space-y-6 max-w-2xl">
      <div>
        <h1 className="text-[22px] font-semibold tracking-tight text-[var(--text-primary)]">
          Settings
        </h1>
        <p className="text-[13.5px] text-[var(--text-secondary)] mt-0.5">
          Appearance, extraction runtime status, and crawler limits.
        </p>
      </div>

      {error && (
        <div className="rounded-xl border border-[var(--danger-border)] bg-[var(--danger-soft)] p-4 text-[13px] text-[var(--danger)]">
          {error}
        </div>
      )}

      {/* Appearance Group */}
      <section className="space-y-2">
        <h2 className="text-[13px] font-semibold text-[var(--text-secondary)] px-1">
          Appearance
        </h2>
        <div className="mac-surface p-4 flex items-center justify-between gap-4">
          <div>
            <p className="text-[13.5px] font-medium text-[var(--text-primary)]">
              Theme
            </p>
            <p className="text-xs text-[var(--text-secondary)] mt-0.5">
              Choose light, dark, or match your system appearance.
            </p>
          </div>
          <SegmentedControl
            layoutId="settings-theme"
            value={theme}
            onChange={setTheme}
            options={[
              { value: "light", label: "Light" },
              { value: "dark", label: "Dark" },
              { value: "system", label: "System" },
            ]}
          />
        </div>
      </section>

      {/* Backend Configuration Group */}
      {settings && (
        <section className="space-y-2">
          <h2 className="text-[13px] font-semibold text-[var(--text-secondary)] px-1">
            Extraction & Crawler Runtime
          </h2>
          <div className="mac-surface divide-y divide-[var(--border-subtle)]">
            <div className="p-4 flex items-center justify-between gap-4">
              <div>
                <p className="text-[13.5px] font-medium text-[var(--text-primary)]">
                  LLM Extraction Layer
                </p>
                <p className="text-xs text-[var(--text-secondary)] mt-0.5">
                  Configured via <code className="font-mono">LLM_API_KEY</code>{" "}
                  in <code className="font-mono">backend/.env</code>
                </p>
              </div>
              <StatusBadge
                variant={settings.llm_configured ? "success" : "warning"}
                label={
                  settings.llm_configured
                    ? "Configured"
                    : "Fallback Mode (No Key)"
                }
              />
            </div>

            <SettingRow label="LLM Model" value={settings.llm_model} mono />
            <SettingRow
              label="LLM Base URL"
              value={settings.llm_base_url}
              mono
            />
            <SettingRow
              label="Max Pages Per Scan"
              value={String(settings.scan_max_pages)}
              mono
            />
            <SettingRow
              label="Request Timeout"
              value={`${settings.scan_timeout_seconds}s`}
              mono
            />
            <SettingRow
              label="Scan Rate Limit"
              value={`${settings.scan_rate_limit_per_minute} req / min`}
              mono
            />
          </div>
        </section>
      )}

      {/* Future Integrations */}
      <section className="space-y-2">
        <h2 className="text-[13px] font-semibold text-[var(--text-secondary)] px-1">
          Integrations
        </h2>
        <div className="mac-surface p-4 space-y-1.5">
          <div className="flex items-center justify-between">
            <p className="text-[13.5px] font-medium text-[var(--text-primary)]">
              Future API Integrations
            </p>
            <StatusBadge variant="neutral" label="Planned" />
          </div>
          <p className="text-xs text-[var(--text-secondary)] leading-relaxed">
            API key management, webhook notifications, and MCP server publishing
            are planned for future releases after Version 0.1.
          </p>
        </div>
      </section>
    </div>
  );
}

function SettingRow({
  label,
  value,
  mono = false,
}: {
  label: string;
  value: string;
  mono?: boolean;
}) {
  return (
    <div className="px-4 py-3 flex items-center justify-between gap-4 text-[13px]">
      <span className="text-[var(--text-secondary)]">{label}</span>
      <span
        className={`text-[var(--text-primary)] truncate ${
          mono ? "font-mono text-xs" : ""
        }`}
      >
        {value}
      </span>
    </div>
  );
}
