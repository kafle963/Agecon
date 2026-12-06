"use client";

import Link from "next/link";
import { useEffect, useState } from "react";
import { motion } from "framer-motion";
import {
  AlertTriangle,
  ArrowRight,
  CheckCircle2,
  Globe,
  Loader2,
  ShieldCheck,
} from "lucide-react";
import { api } from "@/lib/api";
import type { ScanJob } from "@/types/agentlayer";

export default function ScannerPage() {
  const [url, setUrl] = useState("");
  const [scanning, setScanning] = useState(false);
  const [elapsedSeconds, setElapsedSeconds] = useState(0);
  const [result, setResult] = useState<ScanJob | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!scanning) {
      setElapsedSeconds(0);
      return;
    }
    const interval = setInterval(() => {
      setElapsedSeconds((s) => s + 1);
    }, 1000);
    return () => clearInterval(interval);
  }, [scanning]);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!url.trim()) return;

    setScanning(true);
    setError(null);
    setResult(null);

    try {
      const job = await api.createScan(url.trim());
      setResult(job);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Scan failed");
    } finally {
      setScanning(false);
    }
  };

  return (
    <div className="space-y-6 max-w-2xl">
      <div>
        <h1 className="text-[22px] font-semibold tracking-tight text-[var(--text-primary)]">
          Website Scanner
        </h1>
        <p className="text-[13.5px] text-[var(--text-secondary)] mt-0.5">
          Scan public pages and extract structured business data into your
          profile catalog.
        </p>
      </div>

      {/* Scanner Input Surface */}
      <form onSubmit={handleSubmit} className="mac-surface p-5 space-y-4">
        <div>
          <label
            htmlFor="website-url"
            className="block text-xs font-medium text-[var(--text-secondary)] mb-2"
          >
            Business Website URL
          </label>
          <div className="flex flex-col sm:flex-row gap-2.5">
            <div className="relative flex-1">
              <Globe className="h-4 w-4 text-[var(--text-tertiary)] absolute left-3 top-1/2 -translate-y-1/2" />
              <input
                id="website-url"
                type="url"
                required
                placeholder="https://example.com"
                value={url}
                onChange={(e) => setUrl(e.target.value)}
                disabled={scanning}
                className="mac-input w-full pl-9 pr-3.5 py-2 disabled:opacity-60"
              />
            </div>
            <motion.button
              type="submit"
              disabled={scanning || !url.trim()}
              whileTap={{ scale: 0.985 }}
              className="inline-flex items-center justify-center gap-2 px-4 py-2 rounded-lg bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-white text-[13px] font-medium disabled:opacity-50 disabled:cursor-not-allowed transition-colors duration-150 cursor-pointer shadow-sm"
            >
              {scanning ? (
                <>
                  <Loader2 className="h-3.5 w-3.5 animate-spin" />
                  Scanning...
                </>
              ) : (
                "Analyze Website"
              )}
            </motion.button>
          </div>
        </div>

        <div className="flex items-center gap-2 text-xs text-[var(--text-secondary)]">
          <ShieldCheck className="h-3.5 w-3.5 text-[var(--text-tertiary)] shrink-0" />
          <span>
            Validates HTTP/HTTPS, blocks private networks, and respects{" "}
            <code className="font-mono">robots.txt</code>.
          </span>
        </div>
      </form>

      {/* Honest Live Scanning State (no fabricated percentages) */}
      {scanning && (
        <motion.div
          initial={{ opacity: 0, y: 4 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.2 }}
          className="mac-surface p-5 space-y-3"
        >
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-2.5">
              <Loader2 className="h-4 w-4 text-[var(--accent)] animate-spin shrink-0" />
              <span className="text-[13px] font-medium text-[var(--text-primary)]">
                Scanning public pages and extracting structured profile...
              </span>
            </div>
            <span className="text-xs font-mono tabular-nums text-[var(--text-secondary)]">
              {elapsedSeconds}s
            </span>
          </div>
          <p className="text-xs text-[var(--text-secondary)]">
            Running URL validation, <code className="font-mono">robots.txt</code>{" "}
            and <code className="font-mono">sitemap.xml</code> checks, HTML
            parsing, and configured extraction.
          </p>
        </motion.div>
      )}

      {/* Error State */}
      {error && (
        <motion.div
          initial={{ opacity: 0, y: 4 }}
          animate={{ opacity: 1, y: 0 }}
          className="rounded-xl border border-[var(--danger-border)] bg-[var(--danger-soft)] p-4 text-[13px] text-[var(--danger)]"
        >
          <p className="font-semibold">Could not complete scan</p>
          <p className="mt-1 opacity-90">{error}</p>
        </motion.div>
      )}

      {/* Success State */}
      {result && (
        <motion.div
          initial={{ opacity: 0, y: 4 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.22 }}
          className="mac-surface p-5 space-y-4"
        >
          <div className="flex items-start justify-between gap-4">
            <div className="flex items-center gap-2.5">
              <CheckCircle2 className="h-5 w-5 text-[var(--success)] shrink-0" />
              <div>
                <h2 className="text-[14px] font-semibold text-[var(--text-primary)]">
                  Scan Completed
                </h2>
                <p className="text-xs font-mono text-[var(--text-secondary)] mt-0.5">
                  {result.target_url}
                </p>
              </div>
            </div>
            <span className="text-xs text-[var(--text-secondary)] tabular-nums">
              {result.pages_scanned} page(s) scanned
            </span>
          </div>

          {result.warning_message && (
            <div className="rounded-lg border border-[var(--warning-border)] bg-[var(--warning-soft)] p-3 flex items-start gap-2.5 text-xs text-[var(--warning)]">
              <AlertTriangle className="h-4 w-4 shrink-0 mt-0.5" />
              <span>{result.warning_message}</span>
            </div>
          )}

          {result.business_id && (
            <div className="pt-1 flex flex-wrap items-center gap-3">
              <Link
                href={`/businesses/${result.business_id}`}
                className="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-lg bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-white text-xs font-medium transition-colors"
              >
                Review Business Profile
                <ArrowRight className="h-3.5 w-3.5" />
              </Link>
              <Link
                href={`/readiness?id=${result.business_id}`}
                className="text-xs font-medium text-[var(--accent)] hover:underline"
              >
                Check Agent Readiness
              </Link>
            </div>
          )}
        </motion.div>
      )}
    </div>
  );
}
