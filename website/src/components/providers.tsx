"use client";

import React, {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useState,
} from "react";
import { MotionConfig } from "motion/react";
import type { SearchRecord } from "@/lib/docs";
import { CommandPalette } from "./command-palette";

interface UiContextValue {
  theme: "light" | "dark";
  toggleTheme: () => void;
  openSearch: () => void;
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

  useEffect(() => {
    const isDark = document.documentElement.classList.contains("dark");
    setTheme(isDark ? "dark" : "light");
  }, []);

  const toggleTheme = useCallback(() => {
    setTheme((prev) => {
      const next = prev === "dark" ? "light" : "dark";
      document.documentElement.classList.toggle("dark", next === "dark");
      try {
        localStorage.setItem("pactum-theme", next);
      } catch {
        // ignore storage errors
      }
      return next;
    });
  }, []);

  const openSearch = useCallback(() => setSearchOpen(true), []);

  useEffect(() => {
    function onKeyDown(e: KeyboardEvent) {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setSearchOpen((prev) => !prev);
      }
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  return (
    <MotionConfig reducedMotion="user">
      <UiContext.Provider value={{ theme, toggleTheme, openSearch }}>
        {children}
        <CommandPalette
          open={searchOpen}
          onClose={() => setSearchOpen(false)}
          records={searchIndex}
          onToggleTheme={toggleTheme}
        />
      </UiContext.Provider>
    </MotionConfig>
  );
}
