import { track } from "@vercel/analytics";

type AllowedPropertyValue = string | number | boolean | null | undefined;

export interface AnalyticsEventMap {
  page_viewed: {
    path: string;
    page_type: "home" | "docs" | "other";
    navigation: "initial" | "spa";
    from_path?: string;
  };
  navigation_clicked: {
    source: string;
    label: string;
    destination: string;
  };
  external_link_clicked: {
    source: string;
    label: string;
    destination: string;
    category:
      | "github"
      | "crates"
      | "npm"
      | "example"
      | "agent_endpoint"
      | "raw_markdown";
  };
  section_viewed: {
    page: string;
    section: string;
  };
  doc_viewed: {
    slug: string;
    section: string;
    title: string;
  };
  doc_read_depth: {
    slug: string;
    section: string;
    depth: 50 | 90;
  };
  inspector_tab_viewed: {
    component:
      | "hero_install"
      | "hero_phase"
      | "polyglot_workbench"
      | "playground_artifact";
    tab_id: string;
    tab_label: string;
  };
  playground_interacted: {
    action: "preset" | "scope" | "edit_field" | "toggle_hex";
    target: string;
    value?: string;
  };
  search_used: {
    action: "open" | "select_result" | "quick_action" | "no_results";
    trigger?: string;
    result_href?: string;
    result_group?: string;
    query?: string;
  };
  content_copied: {
    source: string;
    label: string;
  };
  theme_toggled: {
    theme: "light" | "dark";
    source: "header" | "command_palette";
  };
}

const MAX_PROP_LENGTH = 255;

export function trackEvent<K extends keyof AnalyticsEventMap>(
  name: K,
  properties: AnalyticsEventMap[K]
): void {
  if (typeof window === "undefined") return;

  const cleaned: Record<string, string | number | boolean | null> = {};
  for (const [key, value] of Object.entries(
    properties as Record<string, AllowedPropertyValue>
  )) {
    if (value === undefined) continue;
    cleaned[key] =
      typeof value === "string" && value.length > MAX_PROP_LENGTH
        ? value.slice(0, MAX_PROP_LENGTH)
        : value;
  }

  try {
    track(name, cleaned);
  } catch {
    // Analytics must never interrupt user interactions.
  }
}
