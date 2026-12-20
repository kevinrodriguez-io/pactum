"use client";

import { useEffect, useRef } from "react";
import { trackEvent } from "@/lib/analytics";

interface DocReadTrackerProps {
  slug: string;
  section: string;
  title: string;
}

export function DocReadTracker({ slug, section, title }: DocReadTrackerProps) {
  const viewedSlugRef = useRef<string | null>(null);
  const milestonesRef = useRef<Set<50 | 90>>(new Set());

  useEffect(() => {
    if (viewedSlugRef.current !== slug) {
      viewedSlugRef.current = slug;
      milestonesRef.current = new Set();
      trackEvent("doc_viewed", { slug, section, title });
    }
  }, [slug, section, title]);

  useEffect(() => {
    function onScroll() {
      if (window.scrollY <= 0) return;
      const scrollHeight = document.documentElement.scrollHeight;
      if (scrollHeight <= window.innerHeight) return;

      const progress = (window.scrollY + window.innerHeight) / scrollHeight;

      if (progress >= 0.5 && !milestonesRef.current.has(50)) {
        milestonesRef.current.add(50);
        trackEvent("doc_read_depth", { slug, section, depth: 50 });
      }
      if (progress >= 0.9 && !milestonesRef.current.has(90)) {
        milestonesRef.current.add(90);
        trackEvent("doc_read_depth", { slug, section, depth: 90 });
        window.removeEventListener("scroll", onScroll);
      }
    }

    window.addEventListener("scroll", onScroll, { passive: true });
    return () => window.removeEventListener("scroll", onScroll);
  }, [slug, section]);

  return null;
}
