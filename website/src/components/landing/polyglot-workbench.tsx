"use client";

import React, { useState } from "react";
import { AnimatePresence, motion } from "motion/react";
import { trackEvent } from "@/lib/analytics";
import { CopyButton } from "@/components/copy-button";

export interface WorkbenchTab {
  id: string;
  label: string;
  filename: string;
  code: string;
  html: string;
  capabilities: string[];
}

interface PolyglotWorkbenchProps {
  rustFilename: string;
  rustCode: string;
  rustHtml: string;
  tabs: WorkbenchTab[];
}

export function PolyglotWorkbench({
  rustFilename,
  rustCode,
  rustHtml,
  tabs,
}: PolyglotWorkbenchProps) {
  const [activeId, setActiveId] = useState(tabs[0]?.id ?? "ts-client");
  const activeTab = tabs.find((t) => t.id === activeId) ?? tabs[0];

  return (
    <section className="border-b border-[var(--border)] bg-[var(--ground)]">
      <div className="mx-auto max-w-[1280px] px-4 py-16 sm:px-6 lg:py-24">
        <div className="mb-8 flex flex-col justify-between gap-4 md:flex-row md:items-end">
          <div className="max-w-2xl">
            <h2 className="text-[1.75rem] leading-[1.15] font-semibold tracking-[-0.03em] text-[var(--ink)] [text-wrap:balance] sm:text-[2.1rem]">
              One zero-IO Rust crate. Every surface stays in lockstep.
            </h2>
            <p className="mt-2.5 text-[15px] leading-relaxed text-[var(--ink-secondary)] [text-wrap:pretty]">
              Author models, composable rules, pure business logic, and passive
              route descriptors once. Inspect the exact generated surface across
              hosts, native mobile clients, browsers, and static specs.
            </p>
          </div>
          <div className="font-mono text-[12px] text-[var(--muted)]">
            0 duplicated validators · 0 hardcoded URLs
          </div>
        </div>

        <div className="grid grid-cols-1 gap-4 lg:grid-cols-12">
          {/* Pinned Rust source pane */}
          <div className="flex flex-col overflow-hidden rounded-[14px] bg-[var(--surface)] shadow-[var(--shadow-card)] lg:col-span-6">
            <div className="flex items-center justify-between border-b border-[var(--border)] bg-[var(--well)] px-4 py-2.5">
              <div className="flex items-center gap-2">
                <span className="h-2 w-2 rounded-full bg-[var(--accent)]" />
                <span className="font-mono text-[12px] font-medium text-[var(--ink)]">
                  {rustFilename}
                </span>
                <span className="rounded-[5px] border border-[var(--border)] bg-[var(--surface)] px-1.5 py-0.5 font-mono text-[10.5px] text-[var(--muted)]">
                  Source of Truth
                </span>
              </div>
              <CopyButton
                text={rustCode}
                compact
                label="Copy Rust contract"
                analyticsSource="workbench_rust"
              />
            </div>
            <div
              className="flex-1 overflow-x-auto px-4 py-4"
              dangerouslySetInnerHTML={{ __html: rustHtml }}
            />
            <div className="flex flex-wrap items-center gap-x-4 gap-y-1 border-t border-[var(--border)] bg-[var(--well)]/70 px-4 py-2.5 font-mono text-[11px] text-[var(--muted)]">
              <span>Zero IO (cargo pactum check)</span>
              <span>MsgPack + JSON</span>
              <span>Wire-key FieldIssue</span>
            </div>
          </div>

          {/* Interactive target surface pane */}
          <div className="flex flex-col overflow-hidden rounded-[14px] bg-[var(--surface)] shadow-[var(--shadow-card)] lg:col-span-6">
            <div className="border-b border-[var(--border)] bg-[var(--well)] px-3 pt-2 pb-2">
              <div
                role="tablist"
                aria-label="Target runtime"
                className="flex items-center gap-1 overflow-x-auto pb-0.5"
              >
                {tabs.map((tab) => {
                  const active = tab.id === activeTab.id;
                  return (
                    <button
                      key={tab.id}
                      role="tab"
                      type="button"
                      aria-selected={active}
                      onClick={() => {
                        if (tab.id !== activeTab.id) {
                          trackEvent("inspector_tab_viewed", {
                            component: "polyglot_workbench",
                            tab_id: tab.id,
                            tab_label: tab.label,
                          });
                        }
                        setActiveId(tab.id);
                      }}
                      className={`tactile relative shrink-0 rounded-[7px] px-2.5 py-1.5 text-[12px] font-medium ${
                        active
                          ? "text-[var(--ink)]"
                          : "text-[var(--muted)] hover:text-[var(--ink-secondary)]"
                      }`}
                    >
                      {active && (
                        <motion.span
                          layoutId="workbench-target-tab"
                          transition={{
                            type: "spring",
                            stiffness: 500,
                            damping: 38,
                            mass: 0.8,
                          }}
                          className="absolute inset-0 rounded-[7px] bg-[var(--surface)] shadow-[0_1px_2px_rgba(0,0,0,0.06)]"
                        />
                      )}
                      <span className="relative z-10">{tab.label}</span>
                    </button>
                  );
                })}
              </div>
            </div>

            <div className="flex items-center justify-between border-b border-[var(--border)] px-4 py-2">
              <span className="font-mono text-[12px] text-[var(--muted)]">
                {activeTab.filename}
              </span>
              <CopyButton
                text={activeTab.code}
                compact
                label={`Copy ${activeTab.label} snippet`}
                analyticsSource="workbench_target"
              />
            </div>

            <div className="relative flex-1 overflow-x-auto px-4 py-4">
              <AnimatePresence mode="wait" initial={false}>
                <motion.div
                  key={activeTab.id}
                  initial={{ opacity: 0, y: 4 }}
                  animate={{ opacity: 1, y: 0 }}
                  exit={{ opacity: 0, y: -4 }}
                  transition={{ duration: 0.16, ease: [0.23, 1, 0.32, 1] }}
                  dangerouslySetInnerHTML={{ __html: activeTab.html }}
                />
              </AnimatePresence>
            </div>

            <div className="flex flex-wrap items-center gap-x-3 gap-y-1 border-t border-[var(--border)] bg-[var(--well)]/70 px-4 py-2.5 font-mono text-[11px] text-[var(--ink-secondary)]">
              {activeTab.capabilities.map((cap) => (
                <span key={cap} className="inline-flex items-center gap-1.5">
                  <span className="h-1 w-1 rounded-full bg-[var(--accent)]" />
                  {cap}
                </span>
              ))}
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}
