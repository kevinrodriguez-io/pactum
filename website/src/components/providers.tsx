"use client";

import React, {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useRef,
  useState,
} from "react";
import { MotionConfig } from "motion/react";
import type { SearchRecord } from "@/lib/docs";
import { trackEvent } from "@/lib/analytics";
import { PageAnalyticsTracker } from "./analytics/page-tracker";
import { CommandPalette } from "./command-palette";

type ThemeSource = "header" | "command_palette";
type SearchTrigger = "header_button" | "mobile_button" | "keyboard_shortcut";

interface UiContextValue {
  theme: "light" | "dark";
  toggleTheme: (source?: ThemeSource) => void;
  openSearch: (trigger?: SearchTrigger) => void;
}

const UiContext = createContext<UiContextValue>({
  theme: "light",
  toggleTheme: () => {},
  openSearch: () => {},
});

export function useUi() {
  return useContext(UiContext);
}

export function Providers({
  children,
  searchIndex,
}: {
  children: React.ReactNode;
  searchIndex: SearchRecord[];
}) {
  const [theme, setTheme] = useState<"light" | "dark">("light");
  const [searchOpen, setSearchOpen] = useState(false);
  const searchOpenRef = useRef(false);

  useEffect(() => {
    searchOpenRef.current = searchOpen;
  }, [searchOpen]);

  useEffect(() => {
    const isDark = document.documentElement.classList.contains("dark");
    setTheme(isDark ? "dark" : "light");
  }, []);

  const toggleTheme = useCallback(
    (source: ThemeSource = "header") => {
      const next = theme === "dark" ? "light" : "dark";
      document.documentElement.classList.toggle("dark", next === "dark");
      try {
        localStorage.setItem("pactum-theme", next);
      } catch {
        // ignore storage errors
      }
      setTheme(next);
      trackEvent("theme_toggled", { theme: next, source });
    },
    [theme]
  );

  const openSearch = useCallback(
    (trigger: SearchTrigger = "header_button") => {
      setSearchOpen(true);
      trackEvent("search_used", { action: "open", trigger });
    },
    []
  );

  useEffect(() => {
    function onKeyDown(e: KeyboardEvent) {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        const nextOpen = !searchOpenRef.current;
        setSearchOpen(nextOpen);
        if (nextOpen) {
          trackEvent("search_used", {
            action: "open",
            trigger: "keyboard_shortcut",
          });
        }
      }
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  return (
    <MotionConfig reducedMotion="user">
      <UiContext.Provider value={{ theme, toggleTheme, openSearch }}>
        <PageAnalyticsTracker />
        {children}
        <CommandPalette
          open={searchOpen}
          onClose={() => setSearchOpen(false)}
          records={searchIndex}
          onToggleTheme={() => toggleTheme("command_palette")}
        />
      </UiContext.Provider>
    </MotionConfig>
  );
}
