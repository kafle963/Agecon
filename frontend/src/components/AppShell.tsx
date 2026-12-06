"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import {
  Activity,
  BarChart3,
  Bell,
  BookOpen,
  Building2,
  Compass,
  Cpu,
  ExternalLink,
  FlaskConical,
  Globe,
  Inbox,
  KeyRound,
  LayoutDashboard,
  Menu,
  Moon,
  Network,
  PanelLeftClose,
  PanelLeftOpen,
  Plus,
  Settings,
  SlidersHorizontal,
  Sun,
  Monitor,
  X,
} from "lucide-react";
import { useEffect, useState } from "react";
import { API_BASE_URL, api } from "@/lib/api";
import { useTheme, type ThemeMode } from "@/components/ThemeProvider";

interface NavItem {
  href: string;
  label: string;
  icon: React.ComponentType<{ className?: string }>;
  external?: boolean;
  matchPrefix?: string;
}

interface NavGroup {
  title: string;
  items: NavItem[];
}

const NAV_GROUPS: NavGroup[] = [
  {
    title: "Workspace",
    items: [
      { href: "/overview", label: "Overview", icon: LayoutDashboard },
      { href: "/businesses", label: "Businesses", icon: Building2, matchPrefix: "/businesses" },
      { href: "/directory", label: "Directory", icon: Compass, matchPrefix: "/directory" },
    ],
  },
  {
    title: "Agent infrastructure",
    items: [
      { href: "/agent/overview", label: "Agent Connections", icon: Network, matchPrefix: "/agent/overview" },
      { href: "/agents", label: "API Keys", icon: KeyRound, matchPrefix: "/agents" },
      { href: "/agent/interfaces", label: "MCP Integration", icon: Cpu, matchPrefix: "/agent/interfaces" },
    ],
  },
  {
    title: "Interactions",
    items: [
      { href: "/interactions", label: "Incoming Requests", icon: Inbox },
      { href: "/interactions/capabilities", label: "Capabilities", icon: SlidersHorizontal, matchPrefix: "/interactions/capabilities" },
      { href: "/interactions/analytics", label: "Request History", icon: BarChart3, matchPrefix: "/interactions/analytics" },
    ],
  },
  {
    title: "Developer",
    items: [
      { href: `${API_BASE_URL}/docs`, label: "API Documentation", icon: BookOpen, external: true },
      { href: "/agent/testing", label: "API Playground", icon: FlaskConical, matchPrefix: "/agent/testing" },
      { href: "/agent/activity", label: "Activity Logs", icon: Activity, matchPrefix: "/agent/activity" },
    ],
  },
  {
    title: "Settings",
    items: [
      { href: "/settings", label: "Workspace Settings", icon: Settings, matchPrefix: "/settings" },
    ],
  },
];

function getBreadcrumb(pathname: string): { section: string; title: string } {
  if (pathname === "/overview") return { section: "Workspace", title: "Overview" };
  if (pathname === "/businesses") return { section: "Workspace", title: "Businesses" };
  if (pathname.startsWith("/businesses/")) return { section: "Businesses", title: "Profile & Permissions" };
  if (pathname.startsWith("/scanner")) return { section: "Workspace", title: "Website Scanner" };
  if (pathname.startsWith("/readiness")) return { section: "Workspace", title: "Agent Readiness" };
  if (pathname.startsWith("/directory")) return { section: "Workspace", title: "Public Directory" };
  if (pathname === "/agents") return { section: "Agent infrastructure", title: "API Keys" };
  if (pathname.startsWith("/agents/")) return { section: "API Keys", title: "Agent Credentials" };
  if (pathname.startsWith("/agent/overview")) return { section: "Agent infrastructure", title: "Agent Connections" };
  if (pathname.startsWith("/agent/interfaces")) return { section: "Agent infrastructure", title: "MCP & REST Interfaces" };
  if (pathname.startsWith("/agent/discovery")) return { section: "Workspace", title: "Business Discovery" };
  if (pathname.startsWith("/agent/testing")) return { section: "Developer", title: "API Playground" };
  if (pathname.startsWith("/agent/activity")) return { section: "Developer", title: "Activity Logs" };
  if (pathname === "/interactions") return { section: "Interactions", title: "Incoming Requests" };
  if (pathname.startsWith("/interactions/capabilities")) return { section: "Interactions", title: "Capabilities" };
  if (pathname.startsWith("/interactions/analytics")) return { section: "Interactions", title: "Request History" };
  if (pathname.startsWith("/interactions/")) return { section: "Incoming Requests", title: "Request Detail" };
  if (pathname.startsWith("/settings")) return { section: "Settings", title: "Workspace Settings" };
  return { section: "Agecon", title: "Console" };
}

function isItemActive(pathname: string, item: NavItem): boolean {
  if (item.external) return false;
  if (item.href === "/overview") return pathname === "/overview";
  if (item.href === "/interactions") {
    return (
      pathname === "/interactions" ||
      (pathname.startsWith("/interactions/") &&
        !pathname.startsWith("/interactions/capabilities") &&
        !pathname.startsWith("/interactions/analytics"))
    );
  }
  if (item.matchPrefix) return pathname.startsWith(item.matchPrefix);
  return pathname === item.href;
}

export function AppShell({ children }: { children: React.ReactNode }) {
  const pathname = usePathname();
  const [mobileOpen, setMobileOpen] = useState(false);
  const [collapsed, setCollapsed] = useState(false);
  const [menuOpen, setMenuOpen] = useState(false);
  const [pendingCount, setPendingCount] = useState<number>(0);
  const { theme, setTheme } = useTheme();

  const crumb = getBreadcrumb(pathname);

  useEffect(() => {
    api
      .getInteractionAnalytics()
      .then((stats) => setPendingCount(stats.pending_requests))
      .catch(() => {});
  }, [pathname]);

  const themeOptions: { value: ThemeMode; label: string; icon: React.ComponentType<{ className?: string }> }[] = [
    { value: "dark", label: "Dark", icon: Moon },
    { value: "light", label: "Light", icon: Sun },
    { value: "system", label: "System", icon: Monitor },
  ];

  if (pathname === "/" || pathname === "/login" || pathname === "/signup") {
    return <>{children}</>;
  }

  return (
    <div className="min-h-screen flex flex-col md:flex-row bg-[var(--bg)] text-[var(--text-heading)]">
      {/* Mobile Header */}
      <header className="md:hidden sticky top-0 z-[300] min-h-14 px-4 py-2.5 flex items-center justify-between border-b border-[var(--shell-border)] bg-[var(--shell)] text-[var(--shell-text)]">
        <div className="flex items-center gap-2.5">
          <button
            type="button"
            onClick={() => setMobileOpen(!mobileOpen)}
            className="p-1.5 -ml-1.5 rounded-lg hover:bg-[var(--shell-hover)] cursor-pointer active:translate-y-[1px]"
            aria-label="Toggle navigation"
          >
            {mobileOpen ? <X className="h-4 w-4" /> : <Menu className="h-4 w-4" />}
          </button>
          <span className="font-medium text-[14px]">Agecon</span>
        </div>

        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={() => setTheme(theme === "dark" ? "light" : "dark")}
            className="p-1.5 rounded-lg text-[var(--shell-muted)] hover:text-[var(--shell-text)] hover:bg-[var(--shell-hover)] cursor-pointer active:translate-y-[1px]"
            aria-label="Toggle theme"
          >
            {theme === "dark" ? <Sun className="h-4 w-4" /> : <Moon className="h-4 w-4" />}
          </button>
          <Link
            href="/interactions"
            className="relative p-1.5 rounded-lg text-[var(--shell-muted)] hover:text-[var(--shell-text)] hover:bg-[var(--shell-hover)]"
            aria-label="Incoming requests"
          >
            <Bell className="h-4 w-4" />
            {pendingCount > 0 && (
              <span className="absolute top-0.5 right-0.5 h-2 w-2 rounded-full bg-[var(--primary)]" />
            )}
          </Link>
          <Link
            href="/scanner"
            className="inline-flex items-center justify-center gap-1.5 py-2 px-3 leading-none rounded-full bg-[var(--primary)] hover:bg-[var(--primary-hover)] text-[var(--primary-ink)] text-[12px] font-medium"
          >
            <Plus className="h-3.5 w-3.5" />
            Scan
          </Link>
        </div>
      </header>

      {/* Sidebar */}
      <aside
        style={{ backgroundColor: "var(--shell)" }}
        className={`${
          mobileOpen ? "flex" : "hidden"
        } md:flex flex-col shrink-0 text-[var(--shell-text)] border-b md:border-b-0 md:border-r border-[var(--shell-border)] md:sticky md:top-0 md:h-screen ${
          collapsed ? "md:w-[58px]" : "w-full md:w-[232px]"
        }`}
      >
        {/* Brand */}
        <div
          className={`hidden md:flex items-center h-14 px-3 py-2.5 border-b border-[var(--shell-border)] ${
            collapsed ? "justify-center" : "justify-between"
          }`}
        >
          {!collapsed && (
            <Link href="/" className="flex items-center gap-2.5 font-semibold text-[14.5px] tracking-tight text-[var(--shell-text)]">
              <span className="h-7 w-7 rounded-lg bg-[var(--primary)] text-[var(--primary-ink)] flex items-center justify-center text-[12px] font-semibold">
                AL
              </span>
              <span>Agecon</span>
              <span className="text-[11px] font-mono text-[var(--shell-muted)] px-1.5 py-0.5 rounded-md border border-[var(--shell-border)] bg-[var(--shell-hover)]">
                v5
              </span>
            </Link>
          )}
          <button
            type="button"
            onClick={() => setCollapsed(!collapsed)}
            className="p-1.5 rounded-lg text-[var(--shell-muted)] hover:text-[var(--shell-text)] hover:bg-[var(--shell-hover)] cursor-pointer active:translate-y-[1px]"
            title={collapsed ? "Expand sidebar" : "Collapse sidebar"}
            aria-label={collapsed ? "Expand sidebar" : "Collapse sidebar"}
          >
            {collapsed ? (
              <PanelLeftOpen className="h-4 w-4" />
            ) : (
              <PanelLeftClose className="h-4 w-4" />
            )}
          </button>
        </div>

        {/* Navigation Groups */}
        <nav className="flex-1 overflow-y-auto px-2 py-3 space-y-4">
          {NAV_GROUPS.map((group) => (
            <div key={group.title} className="space-y-0.5">
              {!collapsed && (
                <div className="px-2.5 pb-1 text-[11.5px] font-medium text-[var(--shell-section)]">
                  {group.title}
                </div>
              )}
              {group.items.map((item) => {
                const Icon = item.icon;
                const active = isItemActive(pathname, item);
                const cls = `relative flex items-center gap-2.5 px-2.5 py-2 leading-none rounded-lg text-[13.5px] font-medium transition-colors duration-100 cursor-pointer active:translate-y-[1px] ${
                  collapsed ? "justify-center px-0" : ""
                } ${
                  active
                    ? "bg-[var(--shell-hover)] text-[var(--shell-text)] border-l-[3px] border-l-[var(--primary)]"
                    : "text-[var(--shell-muted)] hover:text-[var(--shell-text)] hover:bg-[var(--shell-hover)] border-l-[3px] border-l-transparent"
                }`;

                if (item.external) {
                  return (
                    <a
                      key={item.label}
                      href={item.href}
                      target="_blank"
                      rel="noreferrer"
                      title={collapsed ? item.label : undefined}
                      onClick={() => setMobileOpen(false)}
                      className={cls}
                    >
                      <Icon className="h-4 w-4 shrink-0 text-[var(--shell-muted)]" />
                      {!collapsed && (
                        <>
                          <span className="truncate flex-1">{item.label}</span>
                          <ExternalLink className="h-3 w-3 text-[var(--shell-muted)] shrink-0" />
                        </>
                      )}
                    </a>
                  );
                }

                return (
                  <Link
                    key={item.href}
                    href={item.href}
                    title={collapsed ? item.label : undefined}
                    onClick={() => setMobileOpen(false)}
                    className={cls}
                  >
                    <Icon
                      className={`h-4 w-4 shrink-0 ${
                        active ? "text-[var(--primary)]" : "text-[var(--shell-muted)]"
                      }`}
                    />
                    {!collapsed && <span className="truncate flex-1">{item.label}</span>}
                    {!collapsed && item.href === "/interactions" && pendingCount > 0 && (
                      <span className="px-1.5 py-0.5 rounded-full text-[11px] font-mono bg-[var(--primary)] text-[var(--primary-ink)]">
                        {pendingCount}
                      </span>
                    )}
                  </Link>
                );
              })}
            </div>
          ))}
        </nav>

        {/* Sidebar Footer */}
        {!collapsed && (
          <div className="p-3 border-t border-[var(--shell-border)] text-[11.5px] text-[var(--shell-muted)] flex items-center justify-between">
            <span>Local node</span>
            <span className="text-[var(--success)] font-medium">
              Online
            </span>
          </div>
        )}
      </aside>

      {/* Main Content */}
      <div className="flex-1 min-w-0 flex flex-col">
        {/* Desktop Top Navigation */}
        <header className="hidden md:flex sticky top-0 z-[300] h-14 px-6 py-2.5 items-center justify-between border-b border-[var(--shell-border)] bg-[var(--shell)] text-[var(--shell-text)]">
          <div className="flex items-center gap-2 text-[13px]">
            <span className="text-[var(--shell-muted)]">{crumb.section}</span>
            <span className="text-[var(--shell-muted)]">/</span>
            <h2 className="font-medium text-[var(--shell-text)]">{crumb.title}</h2>
          </div>

          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={() => setTheme(theme === "dark" ? "light" : "dark")}
              className="inline-flex items-center justify-center h-8 w-8 rounded-lg border border-[var(--shell-border)] bg-[var(--shell-hover)] text-[var(--shell-muted)] hover:text-[var(--shell-text)] transition-colors cursor-pointer active:translate-y-[1px]"
              title={theme === "dark" ? "Switch to Light mode" : "Switch to Dark mode"}
              aria-label="Toggle theme"
            >
              {theme === "dark" ? <Sun className="h-3.5 w-3.5" /> : <Moon className="h-3.5 w-3.5" />}
            </button>

            <Link
              href="/scanner"
              className="inline-flex items-center justify-center gap-1.5 py-2 px-3.5 leading-none rounded-full bg-[var(--primary)] hover:bg-[var(--primary-hover)] text-[var(--primary-ink)] text-[12.5px] font-medium transition-colors"
            >
              <Globe className="h-3.5 w-3.5" />
              Scan Website
            </Link>

            <Link
              href="/interactions"
              className="relative inline-flex items-center justify-center h-8 w-8 rounded-lg border border-[var(--shell-border)] bg-[var(--shell-hover)] text-[var(--shell-muted)] hover:text-[var(--shell-text)] transition-colors"
              title="Incoming Requests"
              aria-label="Incoming Requests"
            >
              <Bell className="h-3.5 w-3.5" />
              {pendingCount > 0 && (
                <span className="absolute -top-1 -right-1 h-4 min-w-[16px] px-1 rounded-full bg-[var(--primary)] text-[var(--primary-ink)] text-[10px] font-mono flex items-center justify-center">
                  {pendingCount}
                </span>
              )}
            </Link>

            {/* Workspace / Theme Menu */}
            <div className="relative">
              <button
                type="button"
                onClick={() => setMenuOpen(!menuOpen)}
                className="inline-flex items-center gap-2 h-8 px-3 rounded-lg border border-[var(--shell-border)] bg-[var(--shell-hover)] text-[12.5px] font-medium text-[var(--shell-text)] cursor-pointer active:translate-y-[1px]"
              >
                <span className="h-4 w-4 rounded bg-[var(--primary)] text-[var(--primary-ink)] flex items-center justify-center text-[10px] font-semibold">
                  W
                </span>
                <span>Workspace</span>
              </button>

              {menuOpen && (
                <>
                  <div
                    className="fixed inset-0 z-30"
                    onClick={() => setMenuOpen(false)}
                  />
                  <div className="absolute right-0 mt-1.5 w-48 z-[100] infra-surface border-[var(--border-strong)] p-1.5 space-y-1">
                    <div className="px-2 py-1 text-[11.5px] font-medium text-[var(--text-tertiary)]">
                      Appearance
                    </div>
                    {themeOptions.map((opt) => {
                      const Icon = opt.icon;
                      const active = theme === opt.value;
                      return (
                        <button
                          key={opt.value}
                          type="button"
                          onClick={() => {
                            setTheme(opt.value);
                            setMenuOpen(false);
                          }}
                          className={`w-full flex items-center justify-between px-2 py-1.5 text-[12.5px] cursor-pointer ${
                            active
                              ? "bg-[var(--accent-soft)] text-[var(--accent)] font-medium"
                              : "text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)]"
                          }`}
                        >
                          <span className="inline-flex items-center gap-2">
                            <Icon className="h-3.5 w-3.5" />
                            {opt.label}
                          </span>
                          {active && <span className="h-1.5 w-1.5 bg-[var(--accent)]" />}
                        </button>
                      );
                    })}
                    <div className="border-t border-[var(--border-hairline)] my-1" />
                    <Link
                      href="/settings"
                      onClick={() => setMenuOpen(false)}
                      className="flex items-center gap-2 px-2 py-1.5 text-[12.5px] text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)]"
                    >
                      <Settings className="h-3.5 w-3.5" />
                      Workspace Settings
                    </Link>
                  </div>
                </>
              )}
            </div>
          </div>
        </header>

        <main className="flex-1 px-4 sm:px-6 lg:px-8 py-6 max-w-[1280px] w-full mx-auto">
          {children}
        </main>
      </div>
    </div>
  );
}
