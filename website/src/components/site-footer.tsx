import React from "react";
import { CRATES_URL, GITHUB_URL, NPM_URL, SITE_VERSION } from "@/lib/site";
import {
  TrackedAnchor,
  TrackedLink,
} from "./analytics/tracked-link";
import { PactumMark } from "./icons";

export function SiteFooter() {
  return (
    <footer className="border-t border-[var(--border)] bg-[var(--ground)]">
      <div className="mx-auto max-w-[1280px] px-4 py-12 sm:px-6">
        <div className="grid grid-cols-1 gap-10 sm:grid-cols-2 lg:grid-cols-4">
          <div className="space-y-3">
            <div className="flex items-center gap-2 text-[var(--ink)]">
              <PactumMark size={20} />
              <span className="text-[15px] font-semibold tracking-[-0.025em]">
                pactum
              </span>
              <span className="font-mono text-xs text-[var(--muted)] [font-variant-numeric:tabular-nums]">
                v{SITE_VERSION}
              </span>
            </div>
            <p className="max-w-xs text-[13.5px] leading-relaxed text-[var(--ink-secondary)] [text-wrap:pretty]">
              Transport-free Rust contracts, shared pure business logic, and
              polyglot codecs across nine runtimes.
            </p>
            <p className="font-mono text-xs text-[var(--muted)]">
              Rust 1.90+ · Apache-2.0
            </p>
          </div>

          <div>
            <h3 className="mb-3 text-xs font-semibold tracking-[0.04em] text-[var(--muted)] uppercase">
              Documentation
            </h3>
            <ul className="space-y-2 text-[13.5px] text-[var(--ink-secondary)]">
              <li>
                <TrackedLink
                  href="/docs"
                  analyticsSource="footer_docs"
                  analyticsLabel="Overview & Architecture"
                  className="hover:text-[var(--ink)]"
                >
                  Overview &amp; Architecture
                </TrackedLink>
              </li>
              <li>
                <TrackedLink
                  href="/docs/getting-started"
                  analyticsSource="footer_docs"
                  analyticsLabel="Quick Start & Setup"
                  className="hover:text-[var(--ink)]"
                >
                  Quick Start &amp; Setup
                </TrackedLink>
              </li>
              <li>
                <TrackedLink
                  href="/docs/annotations"
                  analyticsSource="footer_docs"
                  analyticsLabel="Models, Rules & Validation"
                  className="hover:text-[var(--ink)]"
                >
                  Models, Rules &amp; Validation
                </TrackedLink>
              </li>
              <li>
                <TrackedLink
                  href="/docs/business-logic"
                  analyticsSource="footer_docs"
                  analyticsLabel="Shared Business Logic"
                  className="hover:text-[var(--ink)]"
                >
                  Shared Business Logic
                </TrackedLink>
              </li>
              <li>
                <TrackedLink
                  href="/docs/testing"
                  analyticsSource="footer_docs"
                  analyticsLabel="Testing in Rust"
                  className="hover:text-[var(--ink)]"
                >
                  Testing in Rust
                </TrackedLink>
              </li>
              <li>
                <TrackedLink
                  href="/docs/cli"
                  analyticsSource="footer_docs"
                  analyticsLabel="CLI Reference"
                  className="hover:text-[var(--ink)]"
                >
                  CLI Reference
                </TrackedLink>
              </li>
            </ul>
          </div>

          <div>
            <h3 className="mb-3 text-xs font-semibold tracking-[0.04em] text-[var(--muted)] uppercase">
              For Coding Agents
            </h3>
            <ul className="space-y-2 font-mono text-[13px] text-[var(--ink-secondary)]">
              <li>
                <TrackedLink
                  href="/docs/for-agents"
                  analyticsSource="footer_agent"
                  analyticsLabel="Agent Integration Guide"
                  className="font-sans text-[13.5px] hover:text-[var(--ink)]"
                >
                  Agent Integration Guide
                </TrackedLink>
              </li>
              <li>
                <TrackedAnchor
                  href="/llms.txt"
                  analyticsSource="footer_agent"
                  analyticsLabel="/llms.txt"
                  analyticsCategory="agent_endpoint"
                  className="hover:text-[var(--accent)]"
                >
                  /llms.txt
                </TrackedAnchor>
              </li>
              <li>
                <TrackedAnchor
                  href="/llms-full.txt"
                  analyticsSource="footer_agent"
                  analyticsLabel="/llms-full.txt"
                  analyticsCategory="agent_endpoint"
                  className="hover:text-[var(--accent)]"
                >
                  /llms-full.txt
                </TrackedAnchor>
              </li>
              <li>
                <TrackedAnchor
                  href="/skill.md"
                  analyticsSource="footer_agent"
                  analyticsLabel="/skill.md"
                  analyticsCategory="agent_endpoint"
                  className="hover:text-[var(--accent)]"
                >
                  /skill.md
                </TrackedAnchor>
              </li>
              <li>
                <TrackedAnchor
                  href="/llms-index.json"
                  analyticsSource="footer_agent"
                  analyticsLabel="/llms-index.json"
                  analyticsCategory="agent_endpoint"
                  className="hover:text-[var(--accent)]"
                >
                  /llms-index.json
                </TrackedAnchor>
              </li>
            </ul>
          </div>

          <div>
            <h3 className="mb-3 text-xs font-semibold tracking-[0.04em] text-[var(--muted)] uppercase">
              Packages &amp; Source
            </h3>
            <ul className="space-y-2 text-[13.5px] text-[var(--ink-secondary)]">
              <li>
                <TrackedAnchor
                  href={GITHUB_URL}
                  target="_blank"
                  rel="noopener noreferrer"
                  analyticsSource="footer_packages"
                  analyticsLabel="GitHub Repository"
                  analyticsCategory="github"
                  className="hover:text-[var(--ink)]"
                >
                  GitHub Repository
                </TrackedAnchor>
              </li>
              <li>
                <TrackedAnchor
                  href={CRATES_URL}
                  target="_blank"
                  rel="noopener noreferrer"
                  analyticsSource="footer_packages"
                  analyticsLabel="crates.io / pactum"
                  analyticsCategory="crates"
                  className="hover:text-[var(--ink)]"
                >
                  crates.io / pactum
                </TrackedAnchor>
              </li>
              <li>
                <TrackedAnchor
                  href={NPM_URL}
                  target="_blank"
                  rel="noopener noreferrer"
                  analyticsSource="footer_packages"
                  analyticsLabel="npm / pactum-client"
                  analyticsCategory="npm"
                  className="hover:text-[var(--ink)]"
                >
                  npm / pactum-client
                </TrackedAnchor>
              </li>
              <li>
                <TrackedLink
                  href="/docs/versions-and-examples"
                  analyticsSource="footer_packages"
                  analyticsLabel="Pinned Versions & Examples"
                  className="hover:text-[var(--ink)]"
                >
                  Pinned Versions &amp; Examples
                </TrackedLink>
              </li>
            </ul>
          </div>
        </div>
      </div>
    </footer>
  );
}
