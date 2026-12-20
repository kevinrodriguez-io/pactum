"use client";

import React, { useEffect, useRef } from "react";
import { trackEvent } from "@/lib/analytics";

interface SectionViewTrackerProps {
  page: string;
  section: string;
  className?: string;
  children: React.ReactNode;
}

export function SectionViewTracker({
  page,
  section,
  className,
  children,
}: SectionViewTrackerProps) {
  const ref = useRef<HTMLDivElement>(null);
  const firedRef = useRef(false);

  useEffect(() => {
    const el = ref.current;
    if (!el || firedRef.current || typeof IntersectionObserver === "undefined") {
      return;
    }

    const observer = new IntersectionObserver(
      (entries) => {
        if (firedRef.current) return;
        if (entries.some((entry) => entry.isIntersecting)) {
          firedRef.current = true;
          trackEvent("section_viewed", { page, section });
          observer.disconnect();
        }
      },
      { threshold: 0.25 }
    );

    observer.observe(el);
    return () => observer.disconnect();
  }, [page, section]);

  return (
    <div ref={ref} className={className}>
      {children}
    </div>
  );
}
