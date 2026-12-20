import React from "react";
import {
  buildDocRawMarkdown,
  getDocNeighbors,
  type DocPage,
} from "@/lib/docs";
import { renderMarkdown } from "@/lib/markdown";
import { SITE_NAME, SITE_URL, SITE_VERSION } from "@/lib/site";
import { DocReadTracker } from "@/components/analytics/doc-read-tracker";
import { TrackedLink } from "@/components/analytics/tracked-link";
import { JsonLd } from "@/components/json-ld";
import { DocActions } from "./doc-actions";
import { DocsToc } from "./docs-toc";

export async function DocArticle({ doc }: { doc: DocPage }) {
  const [{ content, headings }, { prev, next }] = await Promise.all([
    renderMarkdown(doc.content),
    Promise.resolve(getDocNeighbors(doc.slug)),
  ]);

  const rawMarkdown = buildDocRawMarkdown(doc);
  const articleUrl = `${SITE_URL}${doc.href}`;
  const rawMdUrl = `${SITE_URL}${doc.rawMdHref}`;

  const techArticleJsonLd = {
    "@context": "https://schema.org",
    "@type": "TechArticle",
    headline: doc.title,
    description: doc.description,
    url: articleUrl,
    inLanguage: "en",
    version: SITE_VERSION,
    keywords: doc.keywords.join(", "),
    isPartOf: {
      "@type": "WebSite",
      name: SITE_NAME,
      url: SITE_URL,
    },
    encoding: {
      "@type": "MediaObject",
      encodingFormat: "text/markdown",
      contentUrl: rawMdUrl,
    },
  };

  const breadcrumbJsonLd = {
    "@context": "https://schema.org",
    "@type": "BreadcrumbList",
    itemListElement: [
      {
        "@type": "ListItem",
        position: 1,
        name: "Home",
        item: SITE_URL,
      },
      {
        "@type": "ListItem",
        position: 2,
        name: "Docs",
        item: `${SITE_URL}/docs`,
      },
      ...(doc.slug.length > 0
        ? [
            {
              "@type": "ListItem",
              position: 3,
              name: doc.title,
              item: articleUrl,
            },
          ]
        : []),
    ],
  };

  return (
    <div className="flex min-w-0 flex-1 justify-between gap-8">
      <DocReadTracker
        slug={doc.slug.join("/") || "index"}
        section={doc.section}
        title={doc.title}
      />
      <JsonLd data={techArticleJsonLd} />
      <JsonLd data={breadcrumbJsonLd} />
      <article className="min-w-0 flex-1 max-w-[740px] px-4 py-8 sm:px-8 lg:px-10">
        <DocActions
          section={doc.section}
          rawMarkdown={rawMarkdown}
          rawMdHref={doc.rawMdHref}
        />

        <header className="mb-8">
          <h1 className="text-[1.9rem] leading-[1.12] font-semibold tracking-[-0.035em] text-[var(--ink)] [text-wrap:balance] sm:text-[2.25rem]">
            {doc.title}
          </h1>
          <p className="mt-3 text-[15.5px] leading-[1.65] text-[var(--ink-secondary)] [text-wrap:pretty]">
            {doc.description}
          </p>
        </header>

        {content}

        <nav
          aria-label="Pagination"
          className="mt-14 grid grid-cols-1 gap-3 border-t border-[var(--border)] pt-7 sm:grid-cols-2"
        >
          {prev ? (
            <TrackedLink
              href={prev.href}
              analyticsSource="docs_pagination_prev"
              analyticsLabel={prev.title}
              className="tactile group rounded-[12px] bg-[var(--surface)] p-4 shadow-[var(--shadow-card)] hover:bg-[var(--well)]/70"
            >
              <div className="font-mono text-[11px] text-[var(--muted)]">
                ← Previous
              </div>
              <div className="mt-1 text-[14px] font-semibold text-[var(--ink)] group-hover:text-[var(--accent)]">
                {prev.title}
              </div>
            </TrackedLink>
          ) : (
            <div />
          )}

          {next ? (
            <TrackedLink
              href={next.href}
              analyticsSource="docs_pagination_next"
              analyticsLabel={next.title}
              className="tactile group rounded-[12px] bg-[var(--surface)] p-4 text-right shadow-[var(--shadow-card)] hover:bg-[var(--well)]/70"
            >
              <div className="font-mono text-[11px] text-[var(--muted)]">
                Next →
              </div>
              <div className="mt-1 text-[14px] font-semibold text-[var(--ink)] group-hover:text-[var(--accent)]">
                {next.title}
              </div>
            </TrackedLink>
          ) : (
            <div />
          )}
        </nav>
      </article>

      <DocsToc headings={headings} rawMdHref={doc.rawMdHref} />
    </div>
  );
}
