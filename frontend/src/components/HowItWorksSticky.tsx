"use client";

import { useEffect, useRef, useState } from "react";

interface StepItem {
  number: string;
  title: string;
  summary: string;
  nodeLabel: string;
  metric: string;
}

const STEPS: StepItem[] = [
  {
    number: "01",
    title: "Connect your website.",
    summary:
      "Point Agecon at your domain. It reads public pages, service menus, pricing tables, and booking rules automatically.",
    nodeLabel: "Domain crawl",
    metric: "14 pages indexed",
  },
  {
    number: "02",
    title: "Organize verified business information.",
    summary:
      "Facts are structured into typed capabilities with freshness checks, so nothing is guessed or hallucinated.",
    nodeLabel: "Capability graph",
    metric: "99.4% schema coverage",
  },
  {
    number: "03",
    title: "Answer external AI agents.",
    summary:
      "Customer agents query your endpoint directly and receive verified answers in milliseconds without waking owners.",
    nodeLabel: "Agent reply",
    metric: "18ms median response",
  },
];

export function HowItWorksSticky() {
  const [activeStep, setActiveStep] = useState(0);
  const stepRefs = useRef<(HTMLButtonElement | null)[]>([]);

  useEffect(() => {
    const observers: IntersectionObserver[] = [];
    stepRefs.current.forEach((el, index) => {
      if (!el) return;
      const obs = new IntersectionObserver(
        (entries) => {
          if (entries[0]?.isIntersecting) {
            setActiveStep(index);
          }
        },
        { rootMargin: "-35% 0px -45% 0px", threshold: 0.1 },
      );
      obs.observe(el);
      observers.push(obs);
    });

    return () => observers.forEach((o) => o.disconnect());
  }, []);

  const current = STEPS[activeStep] ?? STEPS[0];

  return (
    <section id="how-it-works" className="max-w-6xl mx-auto w-full px-5 sm:px-8 py-20 sm:py-28">
      <div className="max-w-2xl mb-12 sm:mb-16">
        <h2 className="font-display text-[30px] sm:text-[38px] font-medium tracking-[-0.025em] leading-[1.12]">
          Three steps from static site to agent-ready.
        </h2>
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-12 gap-8 lg:gap-12 items-start">
        {/* Scrolling Step Triggers */}
        <div className="lg:col-span-5 space-y-4">
          {STEPS.map((step, idx) => {
            const isActive = idx === activeStep;
            return (
              <button
                key={step.number}
                ref={(el) => {
                  stepRefs.current[idx] = el;
                }}
                type="button"
                onClick={() => setActiveStep(idx)}
                className={`w-full text-left p-6 rounded-[22px] border transition-colors duration-200 cursor-pointer ${
                  isActive
                    ? "dusk-panel border-[var(--border-strong)]"
                    : "border-[var(--border-hairline)] bg-transparent opacity-70 hover:opacity-100"
                }`}
              >
                <div className="flex items-center justify-between gap-3 mb-3">
                  <span
                    className={`dusk-initial font-mono ${
                      isActive ? "text-[var(--accent-2)] border-[var(--apricot-border)]" : ""
                    }`}
                  >
                    {step.number}
                  </span>
                  <span className="py-1 px-3 rounded-full bg-[var(--accent-soft)] text-[var(--accent)] text-[11.5px] font-medium leading-none">
                    {step.metric}
                  </span>
                </div>
                <h3 className="font-display text-[19px] font-medium tracking-tight mb-2">
                  {step.title}
                </h3>
                <p className="text-[14px] leading-[1.6] text-[var(--text-secondary)]">
                  {step.summary}
                </p>
              </button>
            );
          })}
        </div>

        {/* Sticky Visual Diagram */}
        <div className="lg:col-span-7 lg:sticky lg:top-24">
          <div className="space-stage p-6 sm:p-8 relative overflow-hidden">
            <div className="flex items-center justify-between gap-3 pb-5 border-b border-[var(--border-hairline)]">
              <div className="flex items-center gap-2.5">
                <span className="h-2.5 w-2.5 rounded-full bg-[var(--accent-2)]" />
                <span className="text-[13px] font-medium text-[var(--text-primary)]">
                  {current.nodeLabel}
                </span>
              </div>
              <span className="text-[12px] font-mono text-[var(--text-tertiary)]">
                Step {current.number} / 03
              </span>
            </div>

            {/* Orbital & Curved Connector Canvas */}
            <div className="py-8 sm:py-10">
              <svg
                viewBox="0 0 640 280"
                className="w-full h-auto overflow-visible"
                role="img"
                aria-label="Agecon capability pipeline diagram"
              >
                {/* Subtle orbital rings */}
                <ellipse
                  cx="320"
                  cy="140"
                  rx="240"
                  ry="98"
                  fill="none"
                  stroke="var(--border-hairline)"
                  strokeDasharray="4 6"
                />
                <ellipse
                  cx="320"
                  cy="140"
                  rx="135"
                  ry="58"
                  fill="none"
                  stroke="var(--border-hairline)"
                />

                {/* Curved connectors */}
                <path
                  d="M 110 140 Q 215 65 320 140"
                  fill="none"
                  stroke={activeStep >= 1 ? "var(--accent-2)" : "var(--border-strong)"}
                  strokeWidth={activeStep === 0 || activeStep === 1 ? 2 : 1.25}
                  strokeOpacity={activeStep >= 1 ? 0.85 : 0.45}
                />
                <path
                  d="M 320 140 Q 425 215 530 140"
                  fill="none"
                  stroke={activeStep >= 2 ? "var(--accent)" : "var(--border-strong)"}
                  strokeWidth={activeStep === 2 ? 2 : 1.25}
                  strokeOpacity={activeStep >= 2 ? 0.9 : 0.45}
                />

                {/* Animated signal orb */}
                <circle
                  r="5"
                  fill={activeStep === 2 ? "var(--accent)" : "var(--accent-2)"}
                >
                  <animateMotion
                    dur="3.4s"
                    repeatCount="indefinite"
                    path={
                      activeStep === 0
                        ? "M 70 140 Q 90 140 110 140"
                        : activeStep === 1
                          ? "M 110 140 Q 215 65 320 140"
                          : "M 320 140 Q 425 215 530 140"
                    }
                  />
                </circle>

                {/* Node 1: Website */}
                <g transform="translate(110, 140)">
                  <circle
                    r={activeStep === 0 ? 34 : 28}
                    fill="var(--bg-elevated)"
                    stroke={activeStep === 0 ? "var(--accent-2)" : "var(--border-strong)"}
                    strokeWidth={activeStep === 0 ? 2 : 1}
                  />
                  <text
                    y="4"
                    textAnchor="middle"
                    fill="var(--text-primary)"
                    fontSize="12"
                    fontWeight="500"
                  >
                    Website
                  </text>
                </g>

                {/* Node 2: Verified Index */}
                <g transform="translate(320, 140)">
                  <circle
                    r={activeStep === 1 ? 38 : 31}
                    fill="var(--bg-elevated)"
                    stroke={activeStep === 1 ? "var(--accent-2)" : "var(--border-strong)"}
                    strokeWidth={activeStep === 1 ? 2 : 1}
                  />
                  <text
                    y="4"
                    textAnchor="middle"
                    fill="var(--text-primary)"
                    fontSize="12"
                    fontWeight="500"
                  >
                    Agecon
                  </text>
                </g>

                {/* Node 3: External Agent */}
                <g transform="translate(530, 140)">
                  <circle
                    r={activeStep === 2 ? 34 : 28}
                    fill="var(--bg-elevated)"
                    stroke={activeStep === 2 ? "var(--accent)" : "var(--border-strong)"}
                    strokeWidth={activeStep === 2 ? 2 : 1}
                  />
                  <text
                    y="4"
                    textAnchor="middle"
                    fill="var(--text-primary)"
                    fontSize="12"
                    fontWeight="500"
                  >
                    AI Agent
                  </text>
                </g>
              </svg>
            </div>

            <div className="dusk-apricot-strip px-4 py-3 flex flex-wrap items-center justify-between gap-2 text-[12.5px]">
              <span className="font-medium">{current.title}</span>
              <span className="font-mono text-[11.5px]">{current.metric}</span>
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}
