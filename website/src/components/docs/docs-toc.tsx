"use client";

import React, { useEffect, useState } from "react";
import type { TocItem } from "@/lib/docs";
import { trackEvent } from "@/lib/analytics";
import { ArrowUpRightIcon } from "@/components/icons";

interface DocsTocProps {
  headings: TocItem[];
  rawMdHref: string;
}

export function DocsToc({ headings, rawMdHref }: DocsTocProps) {
  const [activeId, setActiveId] = useState<string>(headings[0]?.id ?? "");

  useEffect(() => {
    if (headings.length === 0) return;

    const elements = headings
      .map((h) => document.getElementById(h.id))
      .filter((el): el is HTMLElement => el !== null);

    if (elements.length === 0) return;

    const observer = new IntersectionObserver(
      (entries) => {
        const visible = entries
          .filter((entry) => entry.isIntersecting)
          .sort(
            (a, b) =>
              a.boundingClientRect.top - b.boundingClientRect.top
          );
        if (visible[0]?.target.id) {
          setActiveId(visible[0].target.id);
        }
      },
      {
        rootMargin: "-80px 0px -65% 0px",
        threshold: 0,
      }
    );

    elements.forEach((el) => observer.observe(el));
    return () => observer.disconnect();
  }, [headings]);

  return (
    <aside className="hidden w-[224px] shrink-0 xl:block">
      <div className="sticky top-14 max-h-[calc(100dvh-3.5rem)] overflow-y-auto py-8 pl-6">
        {headings.length > 0 && (
          <div>
            <div className="mb-3 font-mono text-[11px] font-semibold tracking-[0.05em] text-[var(--muted)] uppercase">
              On this page
            </div>
            <ul className="space-y-1.5 border-l border-[var(--border)] text-[12.5px]">
              {headings.map((heading) => {
                const active = heading.id === activeId;
                return (
                  <li key={heading.id}>
                    <a
                      href={`#${heading.id}`}
                      onClick={() =>
                        trackEvent("navigation_clicked", {
                          source: "docs_toc_heading",
                          label: heading.text,
                          destination: `#${heading.id}`,
                        })
                      }
                      className={`-ml-px block border-l py-0.5 transition-colors duration-150 ${
                        heading.level === 3 ? "pl-5" : "pl-3"
                      } ${
                        active
                          ? "border-[var(--accent)] font-medium text-[var(--ink)]"
                          : "border-transparent text-[var(--muted)] hover:border-[var(--border-strong)] hover:text-[var(--ink-secondary)]"
                      }`}
                    >
                      {heading.text}
                    </a>
                  </li>
                );
              })}
            </ul>
          </div>
        )}

        <div className="mt-8 border-t border-[var(--border)] pt-5">
          <div className="mb-2 font-mono text-[10.5px] font-semibold tracking-[0.05em] text-[var(--muted)] uppercase">
            Machine-Readable
          </div>
          <a
            href={rawMdHref}
            onClick={() =>
              trackEvent("external_link_clicked", {
                source: "docs_toc",
                label: "View raw .md",
                destination: rawMdHref,
                category: "raw_markdown",
              })
            }
            className="inline-flex items-center gap-1 font-mono text-[12px] text-[var(--ink-secondary)] transition-colors hover:text-[var(--accent)]"
          >
            <span>View raw .md</span>
            <ArrowUpRightIcon size={12} />
          </a>
        </div>
      </div>
    </aside>
  );
}
