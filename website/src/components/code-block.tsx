"use client";

import React from "react";
import { CopyButton } from "./copy-button";

interface CodeBlockProps {
  code: string;
  html: string;
  lang?: string;
  title?: string;
}

export function CodeBlock({ code, html, lang = "text", title }: CodeBlockProps) {
  const displayLabel = title || lang;

  return (
    <div className="overflow-hidden rounded-[12px] bg-[var(--surface)] shadow-[var(--shadow-card)]">
      <div className="flex items-center justify-between border-b border-[var(--border)] bg-[var(--well)] px-3.5 py-2">
        <span className="font-mono text-[11.5px] font-medium tracking-tight text-[var(--muted)]">
          {displayLabel}
        </span>
        <CopyButton
          text={code}
          compact
          label={`Copy ${displayLabel} code`}
          analyticsSource="doc_code_block"
        />
      </div>
      <div
        className="overflow-x-auto px-4 py-3.5"
        dangerouslySetInnerHTML={{ __html: html }}
      />
    </div>
  );
}
