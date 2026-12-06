"use client";

import { useEffect, useRef, useState } from "react";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { Menu, Moon, Sun, X } from "lucide-react";
import { HowItWorksSticky } from "@/components/HowItWorksSticky";
import { ProductDemo } from "@/components/ProductDemo";
import { SpaceParticleHands } from "@/components/SpaceParticleHands";
import { useTheme } from "@/components/ThemeProvider";
import { Button } from "@/components/ui/Button";

const PROBLEM_SIGNALS = [
  {
    label: "Unstructured sites",
    detail: "Customer agents scrape stale pages and guess pricing or availability.",
  },
  {
    label: "Owner bottlenecks",
    detail: "Simple questions ping business owners who cannot reply in real time.",
  },
  {
    label: "Lost demand",
    detail: "When a thread stalls, the buyer agent moves on without a verified fallback.",
  },
];

export default function HomePage() {
  const router = useRouter();
  const { theme, setTheme } = useTheme();

  const stageRef = useRef<HTMLDivElement | null>(null);
  const [scrollProgress, setScrollProgress] = useState(0);

  const [mobileMenuOpen, setMobileMenuOpen] = useState(false);
  const [heroEmail, setHeroEmail] = useState("");

  useEffect(() => {
    let ticking = false;

    const updateProgress = () => {
      ticking = false;
      const el = stageRef.current;
      if (!el) return;
      const rect = el.getBoundingClientRect();
      const scrollable = Math.max(1, rect.height - window.innerHeight);
      const passed = Math.max(0, -rect.top);
      const next = Math.min(1, passed / (scrollable * 0.85));
      setScrollProgress(next);
    };

    const onScroll = () => {
      if (!ticking) {
        ticking = true;
        requestAnimationFrame(updateProgress);
      }
    };

    updateProgress();
    window.addEventListener("scroll", onScroll, { passive: true });
    window.addEventListener("resize", onScroll, { passive: true });
    return () => {
      window.removeEventListener("scroll", onScroll);
      window.removeEventListener("resize", onScroll);
    };
  }, []);

  const openAuth = (mode: "login" | "signup", prefillEmail?: string) => {
    setMobileMenuOpen(false);
    const trimmed = prefillEmail?.trim();
    const target = mode === "signup" ? "/signup" : "/login";
    router.push(trimmed ? `${target}?email=${encodeURIComponent(trimmed)}` : target);
  };

  return (
    <div className="min-h-screen flex flex-col bg-[var(--bg-canvas)] text-[var(--text-primary)]">
      {/* Refined Sticky Navigation */}
      <header className="sticky top-0 z-[300] min-h-16 px-5 sm:px-8 py-3 flex items-center justify-between border-b border-[var(--border-hairline)] bg-[var(--bg-topbar)] backdrop-blur-md">
        <div className="flex items-center gap-8">
          <Link
            href="/"
            className="flex items-center gap-2.5 font-display font-medium text-[16px] tracking-tight py-1 px-1.5 hover:text-[var(--accent)] transition-colors"
          >
            <span className="h-7 w-7 rounded-xl bg-[var(--accent)] text-[var(--accent-ink)] flex items-center justify-center text-[12px] font-semibold">
              AL
            </span>
            <span>Agecon</span>
          </Link>

          <nav className="hidden md:flex items-center gap-1 text-[13.5px] font-medium text-[var(--text-secondary)]">
            <a
              href="#how-it-works"
              className="py-1.5 px-3 hover:text-[var(--accent)] transition-colors"
            >
              How it works
            </a>
            <a
              href="#routing"
              className="py-1.5 px-3 hover:text-[var(--accent)] transition-colors"
            >
              Routing
            </a>
            <Link
              href="/directory"
              className="py-1.5 px-3 hover:text-[var(--accent)] transition-colors"
            >
              Directory
            </Link>
            <Link
              href="/overview"
              className="py-1.5 px-3 hover:text-[var(--accent)] transition-colors"
            >
              Console
            </Link>
          </nav>
        </div>

        <div className="hidden md:flex items-center gap-2.5">
          <button
            type="button"
            onClick={() => setTheme(theme === "dark" ? "light" : "dark")}
            className="inline-flex items-center justify-center p-2.5 rounded-full border border-[var(--border-hairline)] bg-[var(--bg-surface)] text-[var(--text-secondary)] hover:text-[var(--accent)] transition-colors cursor-pointer"
            aria-label="Toggle theme"
          >
            {theme === "dark" ? <Sun className="h-4 w-4" /> : <Moon className="h-4 w-4" />}
          </button>

          <button
            type="button"
            onClick={() => openAuth("login")}
            className="inline-flex items-center justify-center py-2 px-3.5 text-[13.5px] font-medium leading-none text-[var(--text-secondary)] hover:text-[var(--accent)] transition-colors cursor-pointer"
          >
            Log in
          </button>

          <Button variant="primary" size="sm" onClick={() => openAuth("signup")}>
            Sign up
          </Button>
        </div>

        {/* Mobile menu trigger */}
        <div className="flex md:hidden items-center gap-2">
          <button
            type="button"
            onClick={() => setTheme(theme === "dark" ? "light" : "dark")}
            className="inline-flex items-center justify-center p-2 rounded-full border border-[var(--border-hairline)] bg-[var(--bg-surface)] text-[var(--text-secondary)]"
            aria-label="Toggle theme"
          >
            {theme === "dark" ? <Sun className="h-4 w-4" /> : <Moon className="h-4 w-4" />}
          </button>
          <button
            type="button"
            onClick={() => setMobileMenuOpen(!mobileMenuOpen)}
            className="inline-flex items-center justify-center p-2 rounded-full border border-[var(--border-hairline)] bg-[var(--bg-surface)] text-[var(--text-primary)]"
            aria-label="Toggle menu"
          >
            {mobileMenuOpen ? <X className="h-4 w-4" /> : <Menu className="h-4 w-4" />}
          </button>
        </div>
      </header>

      {/* Mobile Dropdown */}
      {mobileMenuOpen && (
        <div className="md:hidden border-b border-[var(--border-hairline)] bg-[var(--bg-surface)] px-5 py-4 space-y-3">
          <div className="flex flex-col gap-1.5 text-[14px] font-medium text-[var(--text-secondary)]">
            <a
              href="#how-it-works"
              onClick={() => setMobileMenuOpen(false)}
              className="py-2 px-3 hover:text-[var(--accent)] transition-colors"
            >
              How it works
            </a>
            <a
              href="#routing"
              onClick={() => setMobileMenuOpen(false)}
              className="py-2 px-3 hover:text-[var(--accent)] transition-colors"
            >
              Routing
            </a>
            <Link
              href="/directory"
              onClick={() => setMobileMenuOpen(false)}
              className="py-2 px-3 hover:text-[var(--accent)] transition-colors"
            >
              Directory
            </Link>
            <Link
              href="/overview"
              onClick={() => setMobileMenuOpen(false)}
              className="py-2 px-3 hover:text-[var(--accent)] transition-colors"
            >
              Console
            </Link>
          </div>
          <div className="pt-2 border-t border-[var(--border-hairline)] flex items-center gap-2.5">
            <Button
              variant="secondary"
              size="sm"
              className="flex-1"
              onClick={() => openAuth("login")}
            >
              Log in
            </Button>
            <Button
              variant="primary"
              size="sm"
              className="flex-1"
              onClick={() => openAuth("signup")}
            >
              Sign up
            </Button>
          </div>
        </div>
      )}

      {/* Unified Cosmic Hero + Scroll-Dissolving Problem Stage */}
      <div ref={stageRef} className="dusk-hero-stage relative border-b border-[var(--border-hairline)]">
        {/* Sticky Procedural Particle Canvas */}
        <div className="sticky top-16 h-[calc(100vh-4rem)] w-full overflow-hidden pointer-events-none">
          <div className="space-cosmic-top absolute inset-0" />
          <SpaceParticleHands scrollProgress={scrollProgress} />
        </div>

        {/* Hero Copy Overlay (pulls up over first viewport of sticky stage) */}
        <section className="relative z-10 -mt-[calc(100vh-4rem)] min-h-[calc(100vh-4rem)] flex items-start lg:items-center">
          <div className="max-w-6xl mx-auto w-full px-5 sm:px-8 pt-10 pb-56 lg:py-24">
            <div className="max-w-md lg:max-w-lg space-y-6">
              <h1 className="font-display text-[38px] sm:text-[52px] lg:text-[58px] font-medium leading-[1.06] tracking-[-0.028em]">
                Every customer agent, answered before morning.
              </h1>

              <p className="dusk-hero-muted text-[15.5px] sm:text-[17px] leading-[1.6] max-w-lg">
                Connect your business website once so external AI agents receive verified answers on
                services, pricing, and availability without pulling owners into every thread.
              </p>

              <form
                onSubmit={(e) => {
                  e.preventDefault();
                  openAuth("signup", heroEmail);
                }}
                className="flex flex-col sm:flex-row items-stretch sm:items-center gap-2.5 max-w-lg pt-2"
              >
                <input
                  type="email"
                  value={heroEmail}
                  onChange={(e) => setHeroEmail(e.target.value)}
                  placeholder="you@business.com"
                  aria-label="Work email"
                  className="flex-1 px-4 py-2.5 rounded-[16px] border border-[var(--dusk-hero-glass-border)] bg-[var(--dusk-hero-glass)] text-[14px] text-[var(--dusk-hero-ink)] placeholder:text-[var(--dusk-hero-muted)] focus:outline-none focus:border-[var(--accent)]"
                />
                <Button type="submit" variant="primary" size="md">
                  Sign up free
                </Button>
                <Button
                  type="button"
                  variant="secondary"
                  size="md"
                  onClick={() => router.push("/overview")}
                >
                  Open Console
                </Button>
              </form>

              <p className="dusk-hero-muted text-[12.5px]">
                Already have a workspace?{" "}
                <button
                  type="button"
                  onClick={() => openAuth("login")}
                  className="underline underline-offset-4 hover:text-[var(--dusk-hero-ink)] cursor-pointer"
                >
                  Log in
                </button>
              </p>
            </div>
          </div>
        </section>

        {/* Problem Section (particles dissolve into connected AI agent network here) */}
        <section
          id="problem"
          className="relative z-10 max-w-6xl mx-auto w-full px-5 sm:px-8 py-24 sm:py-36"
        >
          <div className="max-w-2xl space-y-4 mb-12">
            <h2 className="font-display text-[30px] sm:text-[40px] font-medium tracking-[-0.025em] leading-[1.12]">
              External AI agents need one verified source of truth.
            </h2>
            <p className="dusk-hero-muted text-[15px] sm:text-[16px] leading-[1.6]">
              When agents guess from outdated pages or wait indefinitely for a human reply, buyers
              leave silently.
            </p>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-3 gap-5">
            {PROBLEM_SIGNALS.map((item, idx) => (
              <div
                key={item.label}
                className="dusk-panel dusk-panel-interactive p-6 space-y-2.5"
              >
                <span className="dusk-initial font-mono text-[11.5px]">0{idx + 1}</span>
                <h3 className="font-display text-[17px] font-medium text-[var(--text-primary)] pt-1">
                  {item.label}
                </h3>
                <p className="text-[13.5px] leading-[1.6] text-[var(--text-secondary)]">
                  {item.detail}
                </p>
              </div>
            ))}
          </div>
        </section>
      </div>

      {/* Sticky 3-Step Workflow */}
      <HowItWorksSticky />

      {/* Realistic Product Demonstration */}
      <ProductDemo />

      {/* Minimal Cosmic Horizon Final CTA */}
      <section className="relative overflow-hidden border-t border-[var(--border-hairline)] bg-[var(--bg-canvas)]">
        <div className="space-horizon-glow absolute inset-0 pointer-events-none" />
        <div className="relative z-10 max-w-4xl mx-auto px-5 sm:px-8 py-24 sm:py-32 text-center space-y-6">
          <h2 className="font-display text-[32px] sm:text-[44px] font-medium tracking-[-0.025em] leading-[1.1]">
            Make your business legible to every agent.
          </h2>
          <p className="text-[15.5px] sm:text-[17px] leading-[1.6] text-[var(--text-secondary)] max-w-xl mx-auto">
            Publish verified capabilities in minutes and let Agecon handle incoming requests
            around the clock.
          </p>
          <div className="pt-2 flex flex-wrap items-center justify-center gap-3">
            <Button variant="primary" size="md" onClick={() => openAuth("signup")}>
              Get started free
            </Button>
            <Button variant="secondary" size="md" onClick={() => router.push("/overview")}>
              Explore console
            </Button>
          </div>
        </div>
      </section>

      {/* Minimal Footer */}
      <footer className="mt-auto border-t border-[var(--border-hairline)] bg-[var(--bg-canvas)]">
        <div className="max-w-6xl mx-auto px-5 sm:px-8 py-8 flex flex-col sm:flex-row items-start sm:items-center justify-between gap-4 text-[13px] text-[var(--text-secondary)]">
          <div className="flex items-center gap-2.5">
            <span className="font-display font-medium text-[var(--text-primary)]">
              Agecon
            </span>
            <span>AI-to-business infrastructure</span>
          </div>
          <div className="flex flex-wrap items-center gap-5">
            <Link href="/overview" className="hover:text-[var(--text-primary)]">
              Console
            </Link>
            <Link href="/directory" className="hover:text-[var(--text-primary)]">
              Directory
            </Link>
            <Link href="/scanner" className="hover:text-[var(--text-primary)]">
              Scanner
            </Link>
            <button
              type="button"
              onClick={() => openAuth("login")}
              className="hover:text-[var(--text-primary)] cursor-pointer"
            >
              Log in
            </button>
            <button
              type="button"
              onClick={() => openAuth("signup")}
              className="hover:text-[var(--text-primary)] cursor-pointer"
            >
              Sign up
            </button>
          </div>
        </div>
      </footer>
    </div>
  );
}
