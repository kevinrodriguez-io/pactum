"use client";

import React from "react";
import Link from "next/link";
import { trackEvent } from "@/lib/analytics";
import { ArrowUpRightIcon, ChevronRightIcon } from "@/components/icons";
import { CopyButton } from "@/components/copy-button";

interface DocActionsProps {
  section: string;
  rawMarkdown: string;
  rawMdHref: string;
}

export function DocActions({
  section,
  rawMarkdown,
  rawMdHref,
}: DocActionsProps) {
  return (
    <div className="mb-6 flex flex-wrap items-center justify-between gap-3 border-b border-[var(--border)] pb-4">
      <div className="flex items-center gap-1.5 font-mono text-[12px] text-[var(--muted)]">
        <Link
          href="/docs"
          onClick={() =>
            trackEvent("navigation_clicked", {
              source: "docs_breadcrumb",
              label: "Docs",
              destination: "/docs",
            })
          }
          className="hover:text-[var(--ink)]"
        >
          Docs
        </Link>
        <ChevronRightIcon size={12} />
        <span className="text-[var(--ink-secondary)]">{section}</span>
      </div>

      <div className="flex items-center gap-2">
        <CopyButton
          text={rawMarkdown}
          label="Copy Markdown"
          copiedLabel="Copied .md"
          analyticsSource="doc_markdown"
        />
        <a
          href={rawMdHref}
          onClick={() =>
            trackEvent("external_link_clicked", {
              source: "doc_actions",
              label: "View .md",
              destination: rawMdHref,
              category: "raw_markdown",
            })
          }
          className="tactile inline-flex h-8 items-center gap-1 rounded-[8px] border border-[var(--border)] bg-[var(--surface)] px-2.5 font-mono text-[11.5px] text-[var(--ink-secondary)] hover:border-[var(--border-strong)] hover:text-[var(--ink)]"
        >
          <span>View .md</span>
          <ArrowUpRightIcon size={12} />
        </a>
      </div>
    </div>
  );
}
