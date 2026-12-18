import React from "react";
import Link from "next/link";
import { CRATES_URL, GITHUB_URL, NPM_URL, SITE_VERSION } from "@/lib/site";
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
                <Link href="/docs" className="hover:text-[var(--ink)]">
                  Overview &amp; Architecture
                </Link>
              </li>
              <li>
                <Link href="/docs/getting-started" className="hover:text-[var(--ink)]">
                  Quick Start &amp; Setup
                </Link>
              </li>
              <li>
                <Link href="/docs/annotations" className="hover:text-[var(--ink)]">
                  Models, Rules &amp; Validation
                </Link>
              </li>
              <li>
                <Link href="/docs/business-logic" className="hover:text-[var(--ink)]">
                  Shared Business Logic
                </Link>
              </li>
              <li>
                <Link href="/docs/testing" className="hover:text-[var(--ink)]">
                  Testing in Rust
                </Link>
              </li>
              <li>
                <Link href="/docs/cli" className="hover:text-[var(--ink)]">
                  CLI Reference
                </Link>
              </li>
            </ul>
          </div>

          <div>
            <h3 className="mb-3 text-xs font-semibold tracking-[0.04em] text-[var(--muted)] uppercase">
              For Coding Agents
            </h3>
            <ul className="space-y-2 font-mono text-[13px] text-[var(--ink-secondary)]">
              <li>
                <Link href="/docs/for-agents" className="font-sans text-[13.5px] hover:text-[var(--ink)]">
                  Agent Integration Guide
                </Link>
              </li>
              <li>
                <a href="/llms.txt" className="hover:text-[var(--accent)]">
                  /llms.txt
                </a>
              </li>
              <li>
                <a href="/llms-full.txt" className="hover:text-[var(--accent)]">
                  /llms-full.txt
                </a>
              </li>
              <li>
                <a href="/skill.md" className="hover:text-[var(--accent)]">
                  /skill.md
                </a>
              </li>
              <li>
                <a href="/llms-index.json" className="hover:text-[var(--accent)]">
                  /llms-index.json
                </a>
              </li>
            </ul>
          </div>

          <div>
            <h3 className="mb-3 text-xs font-semibold tracking-[0.04em] text-[var(--muted)] uppercase">
              Packages &amp; Source
            </h3>
            <ul className="space-y-2 text-[13.5px] text-[var(--ink-secondary)]">
              <li>
                <a
                  href={GITHUB_URL}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="hover:text-[var(--ink)]"
                >
                  GitHub Repository
                </a>
              </li>
              <li>
                <a
                  href={CRATES_URL}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="hover:text-[var(--ink)]"
                >
                  crates.io / pactum
                </a>
              </li>
              <li>
                <a
                  href={NPM_URL}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="hover:text-[var(--ink)]"
                >
                  npm / pactum-client
                </a>
              </li>
              <li>
                <Link
                  href="/docs/versions-and-examples"
                  className="hover:text-[var(--ink)]"
                >
                  Pinned Versions &amp; Examples
                </Link>
              </li>
            </ul>
          </div>
        </div>
      </div>
    </footer>
  );
}
