"use client";

import { useState } from "react";
import { Button } from "@/components/ui/Button";

interface DemoScenario {
  id: string;
  label: string;
  agentId: string;
  business: string;
  query: string;
  matchedSource: string;
  matchedCapability: string;
  answer: string;
  latency: string;
  outcome: string;
}

const SCENARIOS: DemoScenario[] = [
  {
    id: "dental",
    label: "Insurance & slots",
    agentId: "buyer-agent-09",
    business: "Northside Dental Studio",
    query: "Do you accept Delta Dental PPO for Friday hygiene appointments?",
    matchedSource: "/insurance-and-hours",
    matchedCapability: "insurance.accepted + booking.slots",
    answer:
      "Delta Dental PPO is accepted. Friday hygiene openings are confirmed at 10:30 and 14:00.",
    latency: "18ms",
    outcome: "Answered from verified site data",
  },
  {
    id: "plumbing",
    label: "Service pricing",
    agentId: "concierge-agent-14",
    business: "Kestrel Plumbing & Heat",
    query: "What is your after-hours emergency callout fee in North District?",
    matchedSource: "/emergency-rates",
    matchedCapability: "pricing.callout + coverage.zones",
    answer:
      "After-hours dispatch in North District is a flat $95 callout fee, waived when repair proceeds.",
    latency: "21ms",
    outcome: "Answered without owner interruption",
  },
  {
    id: "fallback",
    label: "Timeout routing",
    agentId: "procurement-agent-03",
    business: "Verdant Roasters Co.",
    query: "Can you roast 40kg custom single-origin bags by Thursday morning?",
    matchedSource: "/wholesale-custom",
    matchedCapability: "custom_quote.requires_owner",
    answer:
      "Owner did not respond within the 90s SLA. Buyer opted to route to 2 verified local roasters.",
    latency: "Fallback",
    outcome: "Consent-gated alternative match",
  },
];

export function ProductDemo() {
  const [selectedId, setSelectedId] = useState<string>(SCENARIOS[0].id);
  const scenario = SCENARIOS.find((s) => s.id === selectedId) ?? SCENARIOS[0];

  return (
    <section id="routing" className="border-t border-[var(--border-hairline)] bg-[var(--bg-secondary)]">
      <div className="max-w-6xl mx-auto px-5 sm:px-8 py-20 sm:py-28 space-y-10">
        <div className="flex flex-col md:flex-row md:items-end justify-between gap-6">
          <div className="max-w-xl space-y-2.5">
            <h2 className="font-display text-[30px] sm:text-[38px] font-medium tracking-[-0.025em] leading-[1.12]">
              Matched by morning, even when owners sleep.
            </h2>
            <p className="text-[14.5px] leading-[1.6] text-[var(--text-secondary)]">
              Inspect how an incoming agent request is matched against published website facts or
              safely routed when human approval times out.
            </p>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            {SCENARIOS.map((item) => (
              <Button
                key={item.id}
                variant={item.id === selectedId ? "primary" : "secondary"}
                size="sm"
                onClick={() => setSelectedId(item.id)}
              >
                {item.label}
              </Button>
            ))}
          </div>
        </div>

        {/* Realistic Rounded Software Container */}
        <div className="space-stage overflow-hidden">
          {/* Software Chrome Header */}
          <div className="px-5 sm:px-7 py-4 border-b border-[var(--border-hairline)] flex flex-wrap items-center justify-between gap-3 bg-[var(--bg-elevated)]">
            <div className="flex items-center gap-3">
              <div className="flex items-center gap-1.5" aria-hidden="true">
                <span className="h-2.5 w-2.5 rounded-full bg-[var(--border-strong)]" />
                <span className="h-2.5 w-2.5 rounded-full bg-[var(--border-strong)]" />
                <span className="h-2.5 w-2.5 rounded-full bg-[var(--border-strong)]" />
              </div>
              <span className="font-mono text-[12px] text-[var(--text-secondary)]">
                POST /v1/agents/query Â· {scenario.business}
              </span>
            </div>

            <span className="py-1 px-3 rounded-full bg-[var(--accent-soft)] text-[var(--accent)] text-[11.5px] font-medium leading-none">
              {scenario.latency}
            </span>
          </div>

          {/* 3-Column Trace Flow */}
          <div className="p-5 sm:p-8 grid grid-cols-1 lg:grid-cols-3 gap-5">
            {/* Step 1: External Agent Request */}
            <div className="infra-elevated p-5 space-y-3">
              <div className="flex items-center justify-between">
                <span className="text-[12px] font-medium text-[var(--text-secondary)]">
                  1. External agent
                </span>
                <span className="font-mono text-[11.5px] text-[var(--text-tertiary)]">
                  {scenario.agentId}
                </span>
              </div>
              <p className="text-[14px] leading-[1.55] text-[var(--text-primary)]">
                {scenario.query}
              </p>
            </div>

            {/* Step 2: Agecon Capability Resolution */}
            <div className="infra-elevated p-5 space-y-3">
              <div className="flex items-center justify-between">
                <span className="text-[12px] font-medium text-[var(--accent-2)]">
                  2. Capability match
                </span>
                <span className="font-mono text-[11.5px] text-[var(--text-tertiary)]">
                  {scenario.matchedSource}
                </span>
              </div>
              <div className="p-3 rounded-[12px] border border-[var(--border-hairline)] bg-[var(--bg-canvas)] font-mono text-[12px] text-[var(--text-secondary)]">
                {scenario.matchedCapability}
              </div>
              <p className="text-[12.5px] text-[var(--text-secondary)]">
                {scenario.outcome}
              </p>
            </div>

            {/* Step 3: Verified Answer Returned */}
            <div className="infra-elevated p-5 space-y-3 border-[var(--border-strong)]">
              <div className="flex items-center justify-between">
                <span className="text-[12px] font-medium text-[var(--accent)]">
                  3. Verified response
                </span>
                <span className="font-mono text-[11.5px] text-[var(--text-tertiary)]">
                  200 OK
                </span>
              </div>
              <p className="text-[14px] leading-[1.55] text-[var(--text-primary)]">
                {scenario.answer}
              </p>
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}
