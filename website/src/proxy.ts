import { NextResponse, type NextRequest } from "next/server";

function prefersMarkdown(acceptHeader: string | null): boolean {
  if (!acceptHeader) return false;
  const lower = acceptHeader.toLowerCase();
  const mdIdx = lower.indexOf("text/markdown");
  if (mdIdx === -1) return false;
  const htmlIdx = lower.indexOf("text/html");
  if (htmlIdx === -1) return true;
  return mdIdx < htmlIdx;
}

export function proxy(request: NextRequest) {
  const { pathname } = request.nextUrl;
  if (pathname.endsWith(".md")) {
    return NextResponse.next();
  }

  if (prefersMarkdown(request.headers.get("accept"))) {
    const url = request.nextUrl.clone();
    if (pathname === "/") {
      url.pathname = "/llms.txt";
    } else if (pathname === "/docs" || pathname === "/docs/") {
      url.pathname = "/md/index";
    } else if (pathname.startsWith("/docs/")) {
      const rest = pathname.slice("/docs/".length).replace(/\/$/, "");
      url.pathname = `/md/${rest}`;
    }
    const response = NextResponse.rewrite(url);
    response.headers.set("Vary", "Accept");
    return response;
  }

  return NextResponse.next();
}

export const config = {
  matcher: ["/", "/docs", "/docs/:path*"],
};
