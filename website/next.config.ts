import type { NextConfig } from "next";

const AGENT_LINK_HEADER = [
  '</llms.txt>; rel="alternate"; type="text/markdown"',
  '</skill.md>; rel="describedby"; type="text/markdown"',
  '</llms-index.json>; rel="index"; type="application/json"',
].join(", ");

const nextConfig: NextConfig = {
  reactStrictMode: true,
  async rewrites() {
    return {
      beforeFiles: [
        {
          source: "/docs.md",
          destination: "/md/index",
        },
        {
          source: "/docs/:slug*.md",
          destination: "/md/:slug*",
        },
        {
          source: "/.well-known/llms.txt",
          destination: "/llms.txt",
        },
        {
          source: "/.well-known/agent-skill.md",
          destination: "/skill.md",
        },
      ],
    };
  },
  async headers() {
    return [
      {
        source: "/",
        headers: [{ key: "Link", value: AGENT_LINK_HEADER }],
      },
      {
        source: "/docs/:path*",
        headers: [{ key: "Link", value: AGENT_LINK_HEADER }],
      },
    ];
  },
};

export default nextConfig;
