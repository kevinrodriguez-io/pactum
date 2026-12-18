import React from "react";
import type { Metadata } from "next";
import { notFound } from "next/navigation";
import { getAllDocs, getDocBySlug } from "@/lib/docs";
import { SITE_NAME } from "@/lib/site";
import { DocArticle } from "@/components/docs/doc-article";

export function generateStaticParams() {
  return getAllDocs()
    .filter((doc) => doc.slug.length > 0)
    .map((doc) => ({ slug: doc.slug }));
}

export async function generateMetadata({
  params,
}: {
  params: Promise<{ slug: string[] }>;
}): Promise<Metadata> {
  const { slug } = await params;
  const doc = getDocBySlug(slug);
  if (!doc) return {};
  return {
    title: doc.title,
    description: doc.description,
    keywords: doc.keywords,
    alternates: {
      canonical: doc.href,
      types: {
        "text/markdown": doc.rawMdHref,
      },
    },
    openGraph: {
      type: "article",
      title: `${doc.title} · ${SITE_NAME}`,
      description: doc.description,
      url: doc.href,
      siteName: SITE_NAME,
    },
    twitter: {
      card: "summary_large_image",
      title: `${doc.title} · ${SITE_NAME}`,
      description: doc.description,
    },
  };
}

export default async function DocSlugPage({
  params,
}: {
  params: Promise<{ slug: string[] }>;
}) {
  const { slug } = await params;
  const doc = getDocBySlug(slug);
  if (!doc) notFound();
  return <DocArticle doc={doc} />;
}
