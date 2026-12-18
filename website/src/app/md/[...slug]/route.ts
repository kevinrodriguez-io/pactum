import { buildDocRawMarkdown, getAllDocs, getDocBySlug } from "@/lib/docs";

export const dynamic = "force-static";

export function generateStaticParams() {
  const docs = getAllDocs();
  return docs.map((doc) => ({
    slug: doc.slug.length === 0 ? ["index"] : doc.slug,
  }));
}

export async function GET(
  _request: Request,
  context: { params: Promise<{ slug: string[] }> }
) {
  const { slug } = await context.params;
  const normalized = slug.length === 1 && slug[0] === "index" ? [] : slug;
  const doc = getDocBySlug(normalized);
  if (!doc) {
    return new Response("Not found", { status: 404 });
  }
  return new Response(buildDocRawMarkdown(doc), {
    headers: {
      "Content-Type": "text/markdown; charset=utf-8",
      Vary: "Accept",
      "Cache-Control": "public, max-age=3600, s-maxage=86400",
    },
  });
}
