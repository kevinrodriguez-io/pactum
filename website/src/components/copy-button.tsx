"use client";

import React, { useState } from "react";
import { AnimatePresence, motion } from "motion/react";
import { trackEvent } from "@/lib/analytics";
import { CheckIcon, CopyIcon } from "./icons";

interface CopyButtonProps {
  text: string;
  label?: string;
  copiedLabel?: string;
  className?: string;
  compact?: boolean;
  analyticsSource?: string;
}

export function CopyButton({
  text,
  label = "Copy",
  copiedLabel = "Copied",
  className = "",
  compact = false,
  analyticsSource = "copy_button",
}: CopyButtonProps) {
  const [copied, setCopied] = useState(false);

  async function handleCopy() {
    try {
      await navigator.clipboard.writeText(text);
      trackEvent("content_copied", { source: analyticsSource, label });
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1800);
    } catch {
      // Fallback for restricted clipboard contexts
      const textarea = document.createElement("textarea");
      textarea.value = text;
      textarea.style.position = "fixed";
      textarea.style.opacity = "0";
      document.body.appendChild(textarea);
      textarea.select();
      document.execCommand("copy");
      document.body.removeChild(textarea);
      trackEvent("content_copied", { source: analyticsSource, label });
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1800);
    }
  }

  return (
    <button
      type="button"
      onClick={handleCopy}
      aria-label={copied ? copiedLabel : label}
      className={`tactile inline-flex items-center justify-center gap-1.5 rounded-[8px] border border-[var(--border)] bg-[var(--surface)] text-xs font-medium text-[var(--ink-secondary)] hover:border-[var(--border-strong)] hover:text-[var(--ink)] ${
        compact ? "h-8 w-8" : "h-8 px-2.5"
      } ${className}`}
    >
      <span className="relative flex h-3.5 w-3.5 items-center justify-center">
        <AnimatePresence mode="popLayout" initial={false}>
          {copied ? (
            <motion.span
              key="check"
              initial={{ opacity: 0, scale: 0.55, filter: "blur(2px)" }}
              animate={{ opacity: 1, scale: 1, filter: "blur(0px)" }}
              exit={{ opacity: 0, scale: 0.55, filter: "blur(2px)" }}
              transition={{ duration: 0.16, ease: [0.23, 1, 0.32, 1] }}
              className="text-[var(--success)]"
            >
              <CheckIcon size={14} />
            </motion.span>
          ) : (
            <motion.span
              key="copy"
              initial={{ opacity: 0, scale: 0.55, filter: "blur(2px)" }}
              animate={{ opacity: 1, scale: 1, filter: "blur(0px)" }}
              exit={{ opacity: 0, scale: 0.55, filter: "blur(2px)" }}
              transition={{ duration: 0.16, ease: [0.23, 1, 0.32, 1] }}
            >
              <CopyIcon size={14} />
            </motion.span>
          )}
        </AnimatePresence>
      </span>
      {!compact && (
        <span className="min-w-[3.2rem] text-left">
          {copied ? copiedLabel : label}
        </span>
      )}
      <span className="sr-only" aria-live="polite">
        {copied ? copiedLabel : ""}
      </span>
    </button>
  );
}
