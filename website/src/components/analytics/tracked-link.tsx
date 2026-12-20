"use client";

import React from "react";
import Link from "next/link";
import { trackEvent, type AnalyticsEventMap } from "@/lib/analytics";

interface TrackedLinkProps extends React.ComponentProps<typeof Link> {
  analyticsSource: string;
  analyticsLabel: string;
}

export function TrackedLink({
  analyticsSource,
  analyticsLabel,
  href,
  onClick,
  ...rest
}: TrackedLinkProps) {
  const destination =
    typeof href === "string" ? href : (href.pathname ?? "");

  return (
    <Link
      href={href}
      onClick={(e) => {
        trackEvent("navigation_clicked", {
          source: analyticsSource,
          label: analyticsLabel,
          destination,
        });
        onClick?.(e);
      }}
      {...rest}
    />
  );
}

interface TrackedAnchorProps
  extends React.AnchorHTMLAttributes<HTMLAnchorElement> {
  analyticsSource: string;
  analyticsLabel: string;
  analyticsCategory: AnalyticsEventMap["external_link_clicked"]["category"];
}

export function TrackedAnchor({
  analyticsSource,
  analyticsLabel,
  analyticsCategory,
  href,
  onClick,
  ...rest
}: TrackedAnchorProps) {
  return (
    <a
      href={href}
      onClick={(e) => {
        trackEvent("external_link_clicked", {
          source: analyticsSource,
          label: analyticsLabel,
          destination: href ?? "",
          category: analyticsCategory,
        });
        onClick?.(e);
      }}
      {...rest}
    />
  );
}
