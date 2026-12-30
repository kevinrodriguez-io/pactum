import type { MetadataRoute } from "next";
import { getAllDocs, getSkillReferenceNames } from "@/lib/docs";
import { SITE_URL } from "@/lib/site";

export default function sitemap(): MetadataRoute.Sitemap {
  const docs = getAllDocs();
  const skillRefs = getSkillReferenceNames();
  const now = new Date();

  return [
    {
      url: SITE_URL,
      lastModified: now,
      changeFrequency: "weekly",
      priority: 1,
    },
    ...docs.map((doc) => ({
      url: `${SITE_URL}${doc.href}`,
      lastModified: now,
      changeFrequency: "weekly" as const,
      priority:
        doc.slugKey === "index" || doc.slugKey === "why-pactum" ? 0.9 : 0.8,
    })),
    ...docs.map((doc) => ({
      url: `${SITE_URL}${doc.rawMdHref}`,
      lastModified: now,
      changeFrequency: "weekly" as const,
      priority: 0.6,
    })),
    {
      url: `${SITE_URL}/llms.txt`,
      lastModified: now,
      changeFrequency: "weekly",
      priority: 0.8,
    },
    {
      url: `${SITE_URL}/llms-full.txt`,
      lastModified: now,
      changeFrequency: "weekly",
      priority: 0.7,
    },
    {
      url: `${SITE_URL}/llms-index.json`,
      lastModified: now,
      changeFrequency: "weekly",
      priority: 0.7,
    },
    {
      url: `${SITE_URL}/skill.md`,
      lastModified: now,
      changeFrequency: "weekly",
      priority: 0.8,
    },
    {
      url: `${SITE_URL}/migrate-skill.md`,
      lastModified: now,
      changeFrequency: "weekly",
      priority: 0.7,
    },
    ...skillRefs.map((name) => ({
      url: `${SITE_URL}/skill/references/${name}`,
      lastModified: now,
      changeFrequency: "weekly" as const,
      priority: 0.6,
    })),
  ];
}
