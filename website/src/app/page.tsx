import React from "react";
import { highlightCode } from "@/lib/shiki";
import {
  GITHUB_URL,
  SITE_KEYWORDS,
  SITE_NAME,
  SITE_TAGLINE,
  SITE_URL,
  SITE_VERSION,
  TARGET_RUNTIMES,
} from "@/lib/site";
import { JsonLd } from "@/components/json-ld";
import { SectionViewTracker } from "@/components/analytics/section-view-tracker";
import { HeroSection } from "@/components/landing/hero-section";
import {
  PolyglotWorkbench,
  type WorkbenchTab,
} from "@/components/landing/polyglot-workbench";
import { PipelinePlayground } from "@/components/landing/pipeline-playground";
import { ArchitectureSection } from "@/components/landing/architecture-section";
import { AgentReadySection } from "@/components/landing/agent-ready-section";
import { CompatibilityMatrix } from "@/components/landing/compatibility-matrix";
import {
  LANDING_FAQS,
  UseCasesSection,
} from "@/components/landing/use-cases-section";

const RUST_SOURCE = `use serde::{Deserialize, Serialize};
use pactum::{contract, define_rule, export, Model};

define_rule! {
    pub rule handle: String => [
        norm(trim, lowercase),
        check(string(min = 2, max = 32), charset("a-z0-9_-")),
    ];
}

#[export]
#[derive(Debug, Clone, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
#[constraint(
    self.end_at_ms > self.start_at_ms,
    code = "INVALID_WINDOW", field = "endAtMs",
    reason = "end time must be after start time"
)]
pub struct CreateBookingBody {
    #[check(rule = handle)]
    pub host_handle: String,
    #[norm(trim)]
    #[check(any(email, phone))]
    pub reach_at: String,
    pub start_at_ms: i64,
    pub end_at_ms: i64,
}

#[export]
#[derive(Debug, Clone, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct BookingView {
    pub id: i64,
    pub host_handle: String,
}

#[export]
pub fn wip_remaining(doing_count: u32) -> u32 {
    3u32.saturating_sub(doing_count)
}

contract! {
    name: "bookings",
    operations: [
        create_booking(CreateBookingBody) -> BookingView
            @ POST "/api/bookings" = 201 errors [409],
    ],
    models: [CreateBookingBody, BookingView],
}`;

const RAW_TABS: Omit<WorkbenchTab, "html">[] = [
  {
    id: "ts-client",
    label: "TypeScript",
    filename: "frontend/src/api.ts (pactum-client)",
    code: `import { createClient, PactumHttpError } from "./api.generated";

const api = createClient({
  baseUrl: "https://api.example.com",
  headers: async () => ({ Authorization: \`Bearer \${await getToken()}\` }),
});

try {
  const booking = await api.createBooking({
    body: {
      hostHandle: "  Alice_Dev ",
      reachAt: "alice@example.com",
      startAtMs: 1765000000000,
      endAtMs: 1765003600000,
    },
  });
  console.log(booking.id, booking.hostHandle);
} catch (err) {
  if (err instanceof PactumHttpError && err.status === 422) {
    console.error(err.body); // { code, reason, issues }
  }
}`,
    capabilities: [
      "Zero WASM overhead",
      "Pluggable fetch / axios / ky transport",
      "Typed HTTP & WebSocket clients",
    ],
  },
  {
    id: "wasm",
    label: "Browser & Node WASM",
    filename: "frontend/src/BookingForm.tsx (BoltFFI WASM)",
    code: `import {
  Endpoint,
  HostFormat,
  encodeCreateBookingBodyHost,
  routeOf,
  wipRemaining,
} from "./generated/bookings_contract";

// Shared Rust business logic runs locally in memory:
const slotsLeft = wipRemaining(doingCount);

// Normalizes + validates BEFORE bytes leave the browser (or Node.js):
const bytes = encodeCreateBookingBodyHost(draft, HostFormat.Json);
const { method, path } = routeOf(Endpoint.CreateBooking);
await fetch(\`\${api}\${path}\`, {
  method,
  body: bytes as Uint8Array<ArrayBuffer>,
});`,
    capabilities: [
      "One BoltFFI package for Browser + Node.js",
      "Local #[norm], #[constraint] & #[export] logic",
      "MessagePack & JSON",
    ],
  },
  {
    id: "python",
    label: "Python",
    filename: "backend/app.py (FastAPI + BoltFFI C-ext)",
    code: `from fastapi import FastAPI, Request, Response
import bookings_contract as contract

app = FastAPI()
r = contract.route_of(contract.Endpoint.CREATE_BOOKING)

@app.api_route(r.path, methods=[r.method], status_code=r.status)
async def create_booking(request: Request):
    body = contract.decode_create_booking_body_host(
        await request.body(), contract.HostFormat.JSON
    )
    booking = db.insert_booking(body)
    return Response(
        content=contract.encode_booking_view_host(
            booking, contract.HostFormat.JSON
        ),
        media_type="application/json",
        status_code=r.status,
    )`,
    capabilities: [
      "Native CPython C-extension wheel",
      "Typed route_of(Endpoint)",
      "Async server scope resolvers",
    ],
  },
  {
    id: "axum",
    label: "Rust (Axum)",
    filename: "backend/src/main.rs",
    code: `use axum::{routing::post, Router};
use bookings_contract::{
    contract_openapi_json, decode_create_booking_body,
    Endpoint, Format,
};

let app = Router::new()
    .route(Endpoint::CreateBooking.path(), post(create_booking))
    .route("/openapi.json", axum::routing::get(|| async {
        contract_openapi_json()
    }));

// Inside handler:
let body = decode_create_booking_body(&bytes, Format::Json)?;`,
    capabilities: [
      "Zero FFI overhead (rlib)",
      "Compile-time Endpoint paths",
      "Serve OpenAPI 3.1 directly",
    ],
  },
  {
    id: "node",
    label: "Node.js",
    filename: "backend/src/server.ts (BoltFFI WASM)",
    code: `import * as contract from "../generated/bookings_contract_node.js";

await contract.initialized;

const body = contract.decodeCreateBookingBodyHost(
  rawBytes,
  contract.HostFormat.Json,
);
const slots = contract.wipRemaining(doingCount);
const out = contract.encodeBookingViewHost(view, contract.HostFormat.Json);`,
    capabilities: [
      "Same WASM surface as browser (zero NAPI crate)",
      "Typed PactumBindErrorException",
      "Shared #[export] domain logic",
    ],
  },
  {
    id: "csharp",
    label: "C# (.NET)",
    filename: "backend/Program.cs (ASP.NET Core + BoltFFI)",
    code: `using Pactum.BookingsContract;

var route = BookingsContract.RouteOf(Endpoint.CreateBooking);

app.MapPost(route.Path, async (HttpRequest req, AppDb db) =>
{
    using var ms = new MemoryStream();
    await req.Body.CopyToAsync(ms);
    var body = BookingsContract.DecodeCreateBookingBodyHost(
        ms.ToArray(), HostFormat.Json
    );
    var view = db.CreateBooking(body);
    return Results.Bytes(
        BookingsContract.EncodeBookingViewHost(view, HostFormat.Json),
        "application/json",
        statusCode: route.Status
    );
});`,
    capabilities: [
      "Direct P/Invoke BoltFFI bindings",
      "Typed Endpoint & RouteOf",
      "PactumBindErrorException",
    ],
  },
  {
    id: "mobile",
    label: "Swift & Kotlin",
    filename: "iOS (Swift) + Android (Kotlin)",
    code: `// Swift (iOS / macOS)
let bytes = try encodeCreateBookingBodyHost(value: draft, format: .binary)
let route = routeOf(endpoint: .createBooking)
let slots = wipRemaining(doingCount: currentDoing)

// Kotlin (Android / JVM)
val (_, method, path, _, status) = routeOf(Endpoint.CREATE_BOOKING)
val payload = encodeCreateBookingBodyHost(draft, HostFormat.BINARY)`,
    capabilities: [
      "Offline validation before network",
      "Binary MessagePack framing",
      "Native async throws / suspend",
    ],
  },
  {
    id: "agent-tools",
    label: "Agent Tools",
    filename: "cargo pactum schema --format agent-tools",
    code: `{
  "name": "create_booking",
  "description": "POST /api/bookings (201)",
  "parameters": {
    "type": "object",
    "required": ["hostHandle", "reachAt", "startAtMs", "endAtMs"],
    "properties": {
      "hostHandle": { "type": "string", "minLength": 2, "maxLength": 32 },
      "reachAt": { "type": "string" },
      "startAtMs": { "type": "integer" },
      "endAtMs": { "type": "integer" }
    }
  }
}`,
    capabilities: [
      "OpenAPI 3.1 + JSON Schema 2020-12",
      "/// rustdoc -> tool descriptions",
      "Direct LLM tool definitions",
    ],
  },
];

const TAB_LANGS: Record<string, string> = {
  "ts-client": "ts",
  wasm: "tsx",
  python: "python",
  axum: "rust",
  node: "ts",
  csharp: "csharp",
  mobile: "swift",
  "agent-tools": "json",
};

export default async function HomePage() {
  const [rustHtml, tabs] = await Promise.all([
    highlightCode(RUST_SOURCE, "rust"),
    Promise.all(
      RAW_TABS.map(async (tab) => ({
        ...tab,
        html: await highlightCode(tab.code, TAB_LANGS[tab.id] ?? "text"),
      }))
    ),
  ]);

  const softwareJsonLd = {
    "@context": "https://schema.org",
    "@type": "SoftwareSourceCode",
    name: SITE_NAME,
    alternateName: "cargo-pactum",
    description: SITE_TAGLINE,
    url: SITE_URL,
    codeRepository: GITHUB_URL,
    license: "https://www.apache.org/licenses/LICENSE-2.0",
    version: SITE_VERSION,
    programmingLanguage: [...TARGET_RUNTIMES],
    runtimePlatform:
      "Rust, WebAssembly (Browser & Node.js via BoltFFI), iOS/macOS (Swift), Android/JVM (Kotlin, Java), Python (CPython C-extension), .NET (C#)",
    keywords: SITE_KEYWORDS.join(", "),
  };

  const websiteJsonLd = {
    "@context": "https://schema.org",
    "@type": "WebSite",
    name: SITE_NAME,
    url: SITE_URL,
    description: SITE_TAGLINE,
  };

  const faqJsonLd = {
    "@context": "https://schema.org",
    "@type": "FAQPage",
    mainEntity: LANDING_FAQS.map((item) => ({
      "@type": "Question",
      name: item.question,
      acceptedAnswer: {
        "@type": "Answer",
        text: item.answer,
      },
    })),
  };

  return (
    <main>
      <JsonLd data={softwareJsonLd} />
      <JsonLd data={websiteJsonLd} />
      <JsonLd data={faqJsonLd} />
      <SectionViewTracker page="home" section="hero">
        <HeroSection />
      </SectionViewTracker>
      <SectionViewTracker page="home" section="polyglot_workbench">
        <PolyglotWorkbench
          rustFilename="bookings-contract/src/lib.rs"
          rustCode={RUST_SOURCE}
          rustHtml={rustHtml}
          tabs={tabs}
        />
      </SectionViewTracker>
      <SectionViewTracker page="home" section="pipeline_playground">
        <PipelinePlayground />
      </SectionViewTracker>
      <SectionViewTracker page="home" section="architecture">
        <ArchitectureSection />
      </SectionViewTracker>
      <SectionViewTracker page="home" section="agent_ready">
        <AgentReadySection />
      </SectionViewTracker>
      <SectionViewTracker page="home" section="compatibility_matrix">
        <CompatibilityMatrix />
      </SectionViewTracker>
      <SectionViewTracker page="home" section="faq">
        <UseCasesSection />
      </SectionViewTracker>
    </main>
  );
}
