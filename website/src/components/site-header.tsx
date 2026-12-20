"use client";

import React, { useState } from "react";
import Link from "next/link";
import { usePathname } from "next/navigation";
import { AnimatePresence, motion } from "motion/react";
import { GITHUB_URL, SITE_VERSION } from "@/lib/site";
import { trackEvent } from "@/lib/analytics";
import { useUi } from "./providers";
import {
  CloseIcon,
  GitHubIcon,
  MenuIcon,
  MoonIcon,
  PactumMark,
  SearchIcon,
  SunIcon,
} from "./icons";

const NAV_LINKS = [
  { href: "/docs", label: "Docs" },
  { href: "/docs/for-agents", label: "For Agents" },
  { href: "/docs/cli", label: "CLI" },
  { href: "/docs/versions-and-examples", label: "Examples" },
];

export function SiteHeader() {
  const pathname = usePathname();
  const { theme, toggleTheme, openSearch } = useUi();
  const [mobileOpen, setMobileOpen] = useState(false);

  return (
    <header className="sticky top-0 z-40 border-b border-[var(--border)] bg-[var(--ground)]/85 backdrop-blur-md">
      <div className="mx-auto flex h-14 max-w-[1280px] items-center justify-between gap-4 px-4 sm:px-6">
        <div className="flex items-center gap-6">
          <Link
            href="/"
            onClick={() =>
              trackEvent("navigation_clicked", {
                source: "header_logo",
                label: "pactum",
                destination: "/",
              })
            }
            className="flex items-center gap-2 text-[var(--ink)] transition-opacity duration-150 hover:opacity-85"
          >
            <PactumMark size={22} />
            <span className="text-[15.5px] font-semibold tracking-[-0.03em]">
              pactum
            </span>
            <span className="rounded-[6px] border border-[var(--border)] bg-[var(--well)] px-1.5 py-0.5 font-mono text-[11px] font-medium text-[var(--muted)] [font-variant-numeric:tabular-nums]">
              v{SITE_VERSION}
            </span>
          </Link>

          <nav aria-label="Primary" className="hidden items-center gap-1 md:flex">
            {NAV_LINKS.map((link) => {
              const active =
                link.href === "/docs"
                  ? pathname === "/docs" ||
                    (pathname.startsWith("/docs/") &&
                      !NAV_LINKS.slice(1).some((other) =>
                        pathname.startsWith(other.href)
                      ))
                  : pathname.startsWith(link.href);

              return (
                <Link
                  key={link.href}
                  href={link.href}
                  onClick={() =>
                    trackEvent("navigation_clicked", {
                      source: "header_nav",
                      label: link.label,
                      destination: link.href,
                    })
                  }
                  className={`rounded-[8px] px-2.5 py-1.5 text-[13.5px] font-medium transition-colors duration-150 ${
                    active
                      ? "bg-[var(--well)] text-[var(--ink)]"
                      : "text-[var(--ink-secondary)] hover:bg-[var(--well)]/60 hover:text-[var(--ink)]"
                  }`}
                >
                  {link.label}
                </Link>
              );
            })}
          </nav>
        </div>

        <div className="flex items-center gap-1.5">
          <button
            type="button"
            onClick={() => openSearch("header_button")}
            className="tactile hidden h-8 items-center gap-2 rounded-[8px] border border-[var(--border)] bg-[var(--surface)] px-2.5 text-xs text-[var(--muted)] hover:border-[var(--border-strong)] hover:text-[var(--ink)] sm:inline-flex"
            aria-label="Search documentation (Command K)"
          >
            <SearchIcon size={14} />
            <span>Search docs...</span>
            <kbd className="ml-2 rounded-[4px] border border-[var(--border)] bg-[var(--well)] px-1.5 py-0.5 font-mono text-[10px] text-[var(--muted)]">
              ⌘K
            </kbd>
          </button>

          <button
            type="button"
            onClick={() => openSearch("mobile_button")}
            className="tactile inline-flex min-h-[44px] min-w-[44px] items-center justify-center rounded-[8px] text-[var(--ink-secondary)] hover:bg-[var(--well)] hover:text-[var(--ink)] sm:hidden"
            aria-label="Search documentation"
          >
            <SearchIcon size={17} />
          </button>

          <button
            type="button"
            onClick={() => toggleTheme("header")}
            className="tactile inline-flex min-h-[44px] min-w-[44px] items-center justify-center rounded-[8px] text-[var(--ink-secondary)] hover:bg-[var(--well)] hover:text-[var(--ink)] sm:min-h-[32px] sm:min-w-[32px]"
            aria-label={`Switch to ${theme === "dark" ? "light" : "dark"} mode`}
          >
            {theme === "dark" ? <SunIcon size={16} /> : <MoonIcon size={16} />}
          </button>

          <a
            href={GITHUB_URL}
            target="_blank"
            rel="noopener noreferrer"
            onClick={() =>
              trackEvent("external_link_clicked", {
                source: "header",
                label: "GitHub",
                destination: GITHUB_URL,
                category: "github",
              })
            }
            className="tactile hidden h-8 w-8 items-center justify-center rounded-[8px] text-[var(--ink-secondary)] hover:bg-[var(--well)] hover:text-[var(--ink)] sm:inline-flex"
            aria-label="GitHub repository"
          >
            <GitHubIcon size={16} />
          </a>

          <button
            type="button"
            onClick={() => {
              const next = !mobileOpen;
              setMobileOpen(next);
              trackEvent("navigation_clicked", {
                source: "mobile_nav_toggle",
                label: next ? "open" : "close",
                destination: pathname,
              });
            }}
            className="tactile inline-flex min-h-[44px] min-w-[44px] items-center justify-center rounded-[8px] text-[var(--ink-secondary)] hover:bg-[var(--well)] hover:text-[var(--ink)] md:hidden"
            aria-label={mobileOpen ? "Close navigation menu" : "Open navigation menu"}
            aria-expanded={mobileOpen}
          >
            {mobileOpen ? <CloseIcon size={18} /> : <MenuIcon size={18} />}
          </button>
        </div>
      </div>

      <AnimatePresence>
        {mobileOpen && (
          <motion.nav
            aria-label="Mobile navigation"
            initial={{ opacity: 0, y: -6 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -6 }}
            transition={{ duration: 0.18, ease: [0.32, 0.72, 0, 1] }}
            className="border-t border-[var(--border)] bg-[var(--surface)] px-4 py-3 md:hidden"
          >
            <div className="flex flex-col gap-1">
              {NAV_LINKS.map((link) => (
                <Link
                  key={link.href}
                  href={link.href}
                  onClick={() => {
                    trackEvent("navigation_clicked", {
                      source: "mobile_nav",
                      label: link.label,
                      destination: link.href,
                    });
                    setMobileOpen(false);
                  }}
                  className="flex min-h-[44px] items-center rounded-[8px] px-3 text-[15px] font-medium text-[var(--ink)] hover:bg-[var(--well)]"
                >
                  {link.label}
                </Link>
              ))}
              <div className="mt-2 flex items-center gap-2 border-t border-[var(--border)] pt-3 font-mono text-xs">
                <a
                  href="/llms.txt"
                  onClick={() =>
                    trackEvent("external_link_clicked", {
                      source: "mobile_nav",
                      label: "/llms.txt",
                      destination: "/llms.txt",
                      category: "agent_endpoint",
                    })
                  }
                  className="flex min-h-[44px] items-center rounded-[8px] border border-[var(--border)] px-3 text-[var(--ink-secondary)]"
                >
                  /llms.txt
                </a>
                <a
                  href="/skill.md"
                  onClick={() =>
                    trackEvent("external_link_clicked", {
                      source: "mobile_nav",
                      label: "/skill.md",
                      destination: "/skill.md",
                      category: "agent_endpoint",
                    })
                  }
                  className="flex min-h-[44px] items-center rounded-[8px] border border-[var(--border)] px-3 text-[var(--ink-secondary)]"
                >
                  /skill.md
                </a>
                <a
                  href={GITHUB_URL}
                  target="_blank"
                  rel="noopener noreferrer"
                  onClick={() =>
                    trackEvent("external_link_clicked", {
                      source: "mobile_nav",
                      label: "GitHub",
                      destination: GITHUB_URL,
                      category: "github",
                    })
                  }
                  className="flex min-h-[44px] items-center rounded-[8px] border border-[var(--border)] px-3 text-[var(--ink-secondary)]"
                >
                  GitHub
                </a>
              </div>
            </div>
          </motion.nav>
        )}
      </AnimatePresence>
    </header>
  );
}
