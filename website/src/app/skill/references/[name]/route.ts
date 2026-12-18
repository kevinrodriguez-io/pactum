import { getSkillReference, getSkillReferenceNames } from "@/lib/docs";

export const dynamic = "force-static";

export function generateStaticParams() {
  return getSkillReferenceNames().map((name) => ({ name }));
}

export async function GET(
  _request: Request,
  context: { params: Promise<{ name: string }> }
) {
  const { name } = await context.params;
  const content = getSkillReference(name);
  if (content === null) {
    return new Response("Not found", { status: 404 });
  }
  return new Response(content, {
    headers: {
      "Content-Type": "text/markdown; charset=utf-8",
      "Cache-Control": "public, max-age=3600, s-maxage=86400",
    },
  });
}
