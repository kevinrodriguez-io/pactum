"use client";

import { useEffect, useRef } from "react";
import { usePathname } from "next/navigation";
import { trackEvent } from "@/lib/analytics";

function classifyPageType(pathname: string): "home" | "docs" | "other" {
  if (pathname === "/") return "home";
  if (pathname === "/docs" || pathname.startsWith("/docs/")) return "docs";
  return "other";
}

export function PageAnalyticsTracker() {
  const pathname = usePathname();
  const lastPathRef = useRef<string | null>(null);

  useEffect(() => {
    if (!pathname || lastPathRef.current === pathname) return;

    const prev = lastPathRef.current;
    lastPathRef.current = pathname;

    trackEvent("page_viewed", {
      path: pathname,
      page_type: classifyPageType(pathname),
      navigation: prev === null ? "initial" : "spa",
      ...(prev ? { from_path: prev } : {}),
    });
  }, [pathname]);

  return null;
}
