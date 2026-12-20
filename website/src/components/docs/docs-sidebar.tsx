"use client";

import React, { useState } from "react";
import Link from "next/link";
import { usePathname } from "next/navigation";
import { AnimatePresence, motion } from "motion/react";
import type { NavGroup } from "@/lib/docs";
import { trackEvent } from "@/lib/analytics";
import { ArrowUpRightIcon, ChevronRightIcon, CloseIcon, MenuIcon } from "@/components/icons";

interface DocsSidebarProps {
  groups: NavGroup[];
}

function SidebarContent({
  groups,
  pathname,
  source,
  onNavigate,
}: {
  groups: NavGroup[];
  pathname: string;
  source: "docs_sidebar" | "docs_sidebar_mobile";
  onNavigate?: () => void;
}) {
  return (
    <div className="flex h-full flex-col justify-between gap-8">
      <nav aria-label="Documentation sections" className="space-y-6">
        {groups.map((group) => (
          <div key={group.section}>
            <div className="mb-2 px-2.5 font-mono text-[11px] font-semibold tracking-[0.05em] text-[var(--muted)] uppercase">
              {group.section}
            </div>
            <ul className="space-y-0.5">
              {group.items.map((item) => {
                const active = pathname === item.href;
                return (
                  <li key={item.href}>
                    <Link
                      href={item.href}
                      onClick={() => {
                        trackEvent("navigation_clicked", {
                          source,
                          label: item.title,
                          destination: item.href,
                        });
                        onNavigate?.();
                      }}
                      className={`relative flex items-center justify-between gap-2 rounded-[8px] px-2.5 py-1.5 text-[13.5px] transition-colors duration-150 ${
                        active
                          ? "font-medium text-[var(--ink)]"
                          : "text-[var(--ink-secondary)] hover:bg-[var(--well)]/70 hover:text-[var(--ink)]"
                      }`}
                    >
                      {active && (
                        <motion.span
                          layoutId="docs-sidebar-active"
                          transition={{
                            type: "spring",
                            stiffness: 500,
                            damping: 38,
                            mass: 0.8,
                          }}
                          className="absolute inset-0 rounded-[8px] bg-[var(--well)]"
                        />
                      )}
                      {active && (
                        <span
                          aria-hidden="true"
                          className="absolute top-1.5 bottom-1.5 left-0 w-[2px] rounded-full bg-[var(--accent)]"
                        />
                      )}
                      <span className="relative z-10 truncate">{item.title}</span>
                      {item.badge && (
                        <span className="relative z-10 rounded-[5px] border border-[var(--border)] bg-[var(--surface)] px-1.5 py-0.5 font-mono text-[10px] font-medium text-[var(--accent)]">
                          {item.badge}
                        </span>
                      )}
                    </Link>
                  </li>
                );
              })}
            </ul>
          </div>
        ))}
      </nav>

      <div className="rounded-[12px] border border-[var(--border)] bg-[var(--well)]/60 p-3">
        <div className="mb-2 font-mono text-[10.5px] font-semibold tracking-[0.05em] text-[var(--muted)] uppercase">
          Agent Endpoints
        </div>
        <ul className="space-y-1 font-mono text-[12px]">
          {[
            { href: "/llms.txt", label: "/llms.txt" },
            { href: "/llms-full.txt", label: "/llms-full.txt" },
            { href: "/skill.md", label: "/skill.md" },
            { href: "/llms-index.json", label: "/llms-index.json" },
          ].map((ep) => (
            <li key={ep.href}>
              <a
                href={ep.href}
                onClick={() =>
                  trackEvent("external_link_clicked", {
                    source,
                    label: ep.label,
                    destination: ep.href,
                    category: "agent_endpoint",
                  })
                }
                className="flex items-center justify-between rounded-[6px] px-1.5 py-1 text-[var(--ink-secondary)] transition-colors hover:bg-[var(--surface)] hover:text-[var(--accent)]"
              >
                <span>{ep.label}</span>
                <ArrowUpRightIcon size={12} className="opacity-70" />
              </a>
            </li>
          ))}
        </ul>
      </div>
    </div>
  );
}

export function DocsSidebar({ groups }: DocsSidebarProps) {
  const pathname = usePathname();
  const [drawerOpen, setDrawerOpen] = useState(false);

  const currentItem = groups
    .flatMap((g) => g.items)
    .find((item) => item.href === pathname);

  return (
    <>
      {/* Mobile section trigger bar */}
      <div className="border-b border-[var(--border)] bg-[var(--ground)] px-4 py-2 lg:hidden">
        <button
          type="button"
          onClick={() => {
            setDrawerOpen(true);
            trackEvent("navigation_clicked", {
              source: "docs_sidebar_mobile_toggle",
              label: "open",
              destination: pathname,
            });
          }}
          className="tactile flex min-h-[44px] w-full items-center justify-between rounded-[8px] border border-[var(--border)] bg-[var(--surface)] px-3 text-[13.5px] font-medium text-[var(--ink)]"
        >
          <span className="flex items-center gap-2">
            <MenuIcon size={16} className="text-[var(--muted)]" />
            <span>Documentation</span>
            {currentItem && (
              <>
                <ChevronRightIcon size={13} className="text-[var(--muted)]" />
                <span className="truncate text-[var(--ink-secondary)]">
                  {currentItem.title}
                </span>
              </>
            )}
          </span>
        </button>
      </div>

      {/* Desktop sticky sidebar */}
      <aside className="hidden w-[248px] shrink-0 border-r border-[var(--border)] lg:block">
        <div className="sticky top-14 max-h-[calc(100dvh-3.5rem)] overflow-y-auto px-3 py-7">
          <SidebarContent
            groups={groups}
            pathname={pathname}
            source="docs_sidebar"
          />
        </div>
      </aside>

      {/* Mobile slide-over drawer */}
      <AnimatePresence>
        {drawerOpen && (
          <div
            className="fixed inset-0 z-50 lg:hidden"
            role="dialog"
            aria-modal="true"
            aria-label="Documentation navigation"
          >
            <motion.div
              initial={{ opacity: 0 }}
              animate={{ opacity: 1 }}
              exit={{ opacity: 0 }}
              transition={{ duration: 0.16, ease: [0.23, 1, 0.32, 1] }}
              onClick={() => setDrawerOpen(false)}
              className="fixed inset-0 bg-black/40 backdrop-blur-[2px]"
            />
            <motion.div
              initial={{ x: "-100%" }}
              animate={{ x: 0 }}
              exit={{ x: "-100%" }}
              transition={{ duration: 0.24, ease: [0.32, 0.72, 0, 1] }}
              className="relative z-10 flex h-full w-[290px] max-w-[85vw] flex-col bg-[var(--surface)] shadow-[var(--shadow-elevated)]"
            >
              <div className="flex items-center justify-between border-b border-[var(--border)] px-4 py-3">
                <span className="text-sm font-semibold text-[var(--ink)]">
                  Documentation
                </span>
                <button
                  type="button"
                  onClick={() => setDrawerOpen(false)}
                  aria-label="Close documentation menu"
                  className="tactile flex min-h-[44px] min-w-[44px] items-center justify-center rounded-[8px] text-[var(--muted)] hover:bg-[var(--well)] hover:text-[var(--ink)]"
                >
                  <CloseIcon size={18} />
                </button>
              </div>
              <div className="flex-1 overflow-y-auto px-3 py-5">
                <SidebarContent
                  groups={groups}
                  pathname={pathname}
                  source="docs_sidebar_mobile"
                  onNavigate={() => setDrawerOpen(false)}
                />
              </div>
            </motion.div>
          </div>
        )}
      </AnimatePresence>
    </>
  );
}
