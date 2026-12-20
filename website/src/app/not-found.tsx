import React from "react";
import {
  TrackedAnchor,
  TrackedLink,
} from "@/components/analytics/tracked-link";
import { ArrowRightIcon } from "@/components/icons";

export default function NotFound() {
  return (
    <main className="mx-auto flex max-w-[640px] flex-col items-start px-4 py-24 sm:px-6">
      <span className="font-mono text-xs font-medium text-[var(--accent)] [font-variant-numeric:tabular-nums]">
        404
      </span>
      <h1 className="mt-2 text-3xl font-semibold tracking-[-0.035em] text-[var(--ink)]">
        Page not found
      </h1>
      <p className="mt-3 text-[15px] leading-relaxed text-[var(--ink-secondary)]">
        The documentation page or endpoint you requested does not exist. Start
        from the docs overview or inspect{" "}
        <TrackedAnchor
          href="/llms.txt"
          analyticsSource="not_found"
          analyticsLabel="/llms.txt"
          analyticsCategory="agent_endpoint"
          className="font-mono text-[13.5px] text-[var(--ink)] underline decoration-[var(--border-strong)] underline-offset-4 hover:text-[var(--accent)]"
        >
          /llms.txt
        </TrackedAnchor>{" "}
        for the full route index.
      </p>
      <div className="mt-7 flex items-center gap-3">
        <TrackedLink
          href="/docs"
          analyticsSource="not_found"
          analyticsLabel="Docs Overview"
          className="tactile inline-flex h-10 items-center gap-2 rounded-[10px] bg-[var(--ink)] px-4 text-sm font-medium text-[var(--ground)]"
        >
          <span>Docs Overview</span>
          <ArrowRightIcon size={14} />
        </TrackedLink>
        <TrackedLink
          href="/"
          analyticsSource="not_found"
          analyticsLabel="Home"
          className="tactile inline-flex h-10 items-center rounded-[10px] bg-[var(--surface)] px-4 text-sm font-medium text-[var(--ink)] shadow-[var(--shadow-card)]"
        >
          Home
        </TrackedLink>
      </div>
    </main>
  );
}
