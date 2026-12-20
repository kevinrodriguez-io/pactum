"use client";

import React, { useEffect, useMemo, useRef, useState } from "react";
import { useRouter } from "next/navigation";
import { AnimatePresence, motion } from "motion/react";
import type { SearchRecord } from "@/lib/docs";
import { trackEvent } from "@/lib/analytics";
import {
  ArrowRightIcon,
  CloseIcon,
  FileTextIcon,
  SearchIcon,
  TerminalIcon,
} from "./icons";

interface CommandPaletteProps {
  open: boolean;
  onClose: () => void;
  records: SearchRecord[];
  onToggleTheme: () => void;
}

export function CommandPalette({
  open,
  onClose,
  records,
  onToggleTheme,
}: CommandPaletteProps) {
  const router = useRouter();
  const inputRef = useRef<HTMLInputElement>(null);
  const [query, setQuery] = useState("");
  const [activeIndex, setActiveIndex] = useState(0);
  const [notice, setNotice] = useState<string | null>(null);
  const lastNoResultsQueryRef = useRef<string | null>(null);

  useEffect(() => {
    if (open) {
      setQuery("");
      setActiveIndex(0);
      setNotice(null);
      window.setTimeout(() => inputRef.current?.focus(), 10);
    } else {
      lastNoResultsQueryRef.current = null;
    }
  }, [open]);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) {
      return records.filter((r) => r.group !== "Section").slice(0, 12);
    }
    const terms = q.split(/\s+/).filter(Boolean);
    return records
      .filter((r) => {
        const hay =
          `${r.title} ${r.description} ${r.section ?? ""} ${r.keywords ?? ""} ${r.group}`.toLowerCase();
        return terms.every((t) => hay.includes(t));
      })
      .slice(0, 14);
  }, [query, records]);

  useEffect(() => {
    setActiveIndex(0);
  }, [query]);

  useEffect(() => {
    const trimmed = query.trim();
    if (!open || trimmed.length < 2 || filtered.length > 0) return;
    if (lastNoResultsQueryRef.current === trimmed) return;

    const timer = window.setTimeout(() => {
      lastNoResultsQueryRef.current = trimmed;
      trackEvent("search_used", {
        action: "no_results",
        query: trimmed,
      });
    }, 700);

    return () => window.clearTimeout(timer);
  }, [open, query, filtered.length]);

  function activateRecord(record: SearchRecord) {
    const trimmed = query.trim();
    trackEvent("search_used", {
      action: "select_result",
      result_href: record.href,
      result_group: record.group,
      ...(trimmed ? { query: trimmed } : {}),
    });
    onClose();
    if (
      record.href.endsWith(".txt") ||
      record.href.endsWith(".md") ||
      record.href.endsWith(".json")
    ) {
      window.location.assign(record.href);
      return;
    }
    router.push(record.href);
  }

  async function copyQuick(value: string, label: string) {
    try {
      await navigator.clipboard.writeText(value);
      setNotice(label);
      window.setTimeout(() => setNotice(null), 1600);
    } catch {
      setNotice("Copy failed");
    }
  }

  function handleKeyDown(e: React.KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      onClose();
    } else if (e.key === "ArrowDown") {
      e.preventDefault();
      setActiveIndex((prev) =>
        filtered.length === 0 ? 0 : (prev + 1) % filtered.length
      );
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      setActiveIndex((prev) =>
        filtered.length === 0
          ? 0
          : (prev - 1 + filtered.length) % filtered.length
      );
    } else if (e.key === "Enter" && filtered[activeIndex]) {
      e.preventDefault();
      activateRecord(filtered[activeIndex]);
    }
  }

  return (
    <AnimatePresence>
      {open && (
        <div
          className="fixed inset-0 z-50 flex items-start justify-center px-4 pt-[12vh]"
          role="dialog"
          aria-modal="true"
          aria-label="Search documentation"
          onKeyDown={handleKeyDown}
        >
          <motion.div
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            exit={{ opacity: 0 }}
            transition={{ duration: 0.16, ease: [0.23, 1, 0.32, 1] }}
            onClick={onClose}
            className="fixed inset-0 bg-black/40 backdrop-blur-[2px]"
          />

          <motion.div
            initial={{ opacity: 0, scale: 0.96, y: 6 }}
            animate={{ opacity: 1, scale: 1, y: 0 }}
            exit={{ opacity: 0, scale: 0.96, y: 4 }}
            transition={{ duration: 0.2, ease: [0.32, 0.72, 0, 1] }}
            className="relative z-10 w-full max-w-[580px] overflow-hidden rounded-[16px] bg-[var(--surface)] shadow-[var(--shadow-elevated)]"
          >
            <div className="flex items-center gap-3 border-b border-[var(--border)] px-4 py-3">
              <SearchIcon size={16} className="shrink-0 text-[var(--muted)]" />
              <input
                ref={inputRef}
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder="Search docs, CLI commands, rules, or /llms.txt..."
                className="w-full bg-transparent text-[14.5px] text-[var(--ink)] placeholder:text-[var(--muted)] focus:outline-none"
              />
              <button
                type="button"
                onClick={onClose}
                aria-label="Close search"
                className="tactile flex h-8 w-8 shrink-0 items-center justify-center rounded-[8px] text-[var(--muted)] hover:bg-[var(--well)] hover:text-[var(--ink)]"
              >
                <CloseIcon size={15} />
              </button>
            </div>

            <div className="max-h-[52vh] overflow-y-auto p-2">
              {filtered.length === 0 ? (
                <div className="px-4 py-10 text-center text-sm text-[var(--muted)]">
                  No results for &ldquo;{query}&rdquo;.
                </div>
              ) : (
                <ul role="listbox" className="space-y-0.5">
                  {filtered.map((item, idx) => {
                    const active = idx === activeIndex;
                    return (
                      <li key={item.id} role="option" aria-selected={active}>
                        <button
                          type="button"
                          onMouseEnter={() => setActiveIndex(idx)}
                          onClick={() => activateRecord(item)}
                          className={`flex w-full items-center justify-between gap-3 rounded-[10px] px-3 py-2.5 text-left transition-colors duration-100 ${
                            active
                              ? "bg-[var(--well)] text-[var(--ink)]"
                              : "text-[var(--ink-secondary)] hover:bg-[var(--well)]/60"
                          }`}
                        >
                          <div className="flex min-w-0 items-start gap-2.5">
                            <span className="mt-0.5 shrink-0 text-[var(--muted)]">
                              {item.group === "CLI" ? (
                                <TerminalIcon size={14} />
                              ) : (
                                <FileTextIcon size={14} />
                              )}
                            </span>
                            <div className="min-w-0">
                              <div className="truncate text-[13.5px] font-medium text-[var(--ink)]">
                                {item.title}
                              </div>
                              <div className="truncate text-xs text-[var(--muted)]">
                                {item.description}
                              </div>
                            </div>
                          </div>
                          <div className="flex shrink-0 items-center gap-2">
                            <span className="rounded-[6px] border border-[var(--border)] bg-[var(--surface)] px-1.5 py-0.5 font-mono text-[10.5px] text-[var(--muted)]">
                              {item.group}
                            </span>
                            {active && (
                              <ArrowRightIcon
                                size={13}
                                className="text-[var(--accent)]"
                              />
                            )}
                          </div>
                        </button>
                      </li>
                    );
                  })}
                </ul>
              )}
            </div>

            <div className="flex flex-wrap items-center justify-between gap-2 border-t border-[var(--border)] bg-[var(--well)] px-3.5 py-2.5 text-[11.5px] text-[var(--muted)]">
              <div className="flex flex-wrap items-center gap-1.5">
                <button
                  type="button"
                  onClick={() => {
                    trackEvent("search_used", {
                      action: "quick_action",
                      trigger: "copy_skill_cli",
                    });
                    copyQuick(
                      "npx skills add kevinrodriguez-io/pactum",
                      "Copied skill install command"
                    );
                  }}
                  className="tactile rounded-[6px] border border-[var(--border)] bg-[var(--surface)] px-2 py-1 font-mono text-[11px] text-[var(--ink-secondary)] hover:text-[var(--ink)]"
                >
                  Copy skill CLI
                </button>
                <button
                  type="button"
                  onClick={() => {
                    trackEvent("search_used", {
                      action: "quick_action",
                      trigger: "copy_llms_txt",
                    });
                    copyQuick(
                      `${window.location.origin}/llms.txt`,
                      "Copied /llms.txt URL"
                    );
                  }}
                  className="tactile rounded-[6px] border border-[var(--border)] bg-[var(--surface)] px-2 py-1 font-mono text-[11px] text-[var(--ink-secondary)] hover:text-[var(--ink)]"
                >
                  Copy /llms.txt
                </button>
                <button
                  type="button"
                  onClick={() => {
                    trackEvent("search_used", {
                      action: "quick_action",
                      trigger: "toggle_theme",
                    });
                    onToggleTheme();
                    setNotice("Toggled color theme");
                    window.setTimeout(() => setNotice(null), 1200);
                  }}
                  className="tactile rounded-[6px] border border-[var(--border)] bg-[var(--surface)] px-2 py-1 font-mono text-[11px] text-[var(--ink-secondary)] hover:text-[var(--ink)]"
                >
                  Toggle theme
                </button>
              </div>
              <div className="font-mono text-[11px] [font-variant-numeric:tabular-nums]">
                {notice ? (
                  <span className="text-[var(--success)]">{notice}</span>
                ) : (
                  <span>↑↓ navigate · ↵ open · esc close</span>
                )}
              </div>
            </div>
          </motion.div>
        </div>
      )}
    </AnimatePresence>
  );
}
