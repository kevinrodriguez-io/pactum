import { ImageResponse } from "next/og";
import { SITE_VERSION } from "@/lib/site";

export const alt =
  "pactum: Transport-free Rust contracts, shared pure business logic, and polyglot codecs";
export const size = {
  width: 1200,
  height: 630,
};
export const contentType = "image/png";

export default function OpenGraphImage() {
  return new ImageResponse(
    (
      <div
        style={{
          width: "100%",
          height: "100%",
          display: "flex",
          flexDirection: "column",
          justifyContent: "space-between",
          backgroundColor: "#0A0A0B",
          color: "#F5F5F4",
          padding: "64px 72px",
          fontFamily: "Geist, sans-serif",
        }}
      >
        <div
          style={{
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
          }}
        >
          <div style={{ display: "flex", alignItems: "center", gap: "14px" }}>
            <div
              style={{
                width: "14px",
                height: "14px",
                borderRadius: "999px",
                backgroundColor: "#F97316",
              }}
            />
            <span
              style={{
                fontSize: "28px",
                fontWeight: 600,
                letterSpacing: "-0.03em",
              }}
            >
              pactum
            </span>
            <span
              style={{
                fontSize: "18px",
                color: "#A1A1AA",
                border: "1px solid rgba(255,255,255,0.14)",
                borderRadius: "8px",
                padding: "4px 12px",
              }}
            >
              v{SITE_VERSION}
            </span>
          </div>
          <span style={{ fontSize: "18px", color: "#A1A1AA" }}>
            Rust 1.90+ · Zero IO · Apache-2.0
          </span>
        </div>

        <div style={{ display: "flex", flexDirection: "column", gap: "20px" }}>
          <div
            style={{
              fontSize: "62px",
              fontWeight: 600,
              lineHeight: 1.06,
              letterSpacing: "-0.04em",
              maxWidth: "960px",
            }}
          >
            Write contracts and domain logic once. Ship them to nine runtimes.
          </div>
          <div
            style={{
              fontSize: "24px",
              color: "#A1A1AA",
              lineHeight: 1.45,
              maxWidth: "920px",
            }}
          >
            Zod-style normalization &amp; validation, pure business logic,
            MessagePack &amp; JSON codecs, typed routes, OpenAPI 3.1, and
            agent-ready docs.
          </div>
        </div>

        <div
          style={{
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            borderTop: "1px solid rgba(255,255,255,0.1)",
            paddingTop: "24px",
            fontSize: "18px",
            color: "#A1A1AA",
          }}
        >
          <span>
            Rust · TypeScript · WASM · Swift · Kotlin · Java · Python · C# · Node.js
          </span>
          <span style={{ color: "#F97316" }}>/llms.txt · /skill.md</span>
        </div>
      </div>
    ),
    {
      ...size,
    }
  );
}
