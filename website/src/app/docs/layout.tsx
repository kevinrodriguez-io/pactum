import React from "react";
import { getNavGroups } from "@/lib/docs";
import { DocsSidebar } from "@/components/docs/docs-sidebar";

export default function DocsLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  const groups = getNavGroups();

  return (
    <div className="mx-auto flex w-full max-w-[1280px] flex-col lg:flex-row">
      <DocsSidebar groups={groups} />
      <main className="min-w-0 flex-1">{children}</main>
    </div>
  );
}
