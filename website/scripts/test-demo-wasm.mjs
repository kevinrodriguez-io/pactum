#!/usr/bin/env node
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const websiteDir = path.resolve(__dirname, "..");
const wasmPath = path.join(websiteDir, "public", "wasm", "pactum_playground.wasm");

const TAKEN_EMAILS = new Set(["taken@acme.dev", "admin@pactum.dev"]);
const encoder = new TextEncoder();
const decoder = new TextDecoder();

let exportsObj;

const bytes = fs.readFileSync(wasmPath);
const { instance } = await WebAssembly.instantiate(bytes, {
  env: {
    host_reach_available(ptr, len) {
      const mem = new Uint8Array(exportsObj.memory.buffer, ptr, len);
      const email = decoder.decode(mem).toLowerCase();
      return TAKEN_EMAILS.has(email) ? 0 : 1;
    },
  },
});

exportsObj = instance.exports;

function readPackedString(packed) {
  const ptr = Number(packed >> 32n);
  const len = Number(packed & 0xffffffffn);
  const out = decoder.decode(new Uint8Array(exportsObj.memory.buffer, ptr, len));
  exportsObj.dealloc(ptr, len);
  return out;
}

function evalPipeline(payload) {
  const encoded = encoder.encode(JSON.stringify(payload));
  const ptr = exportsObj.alloc(encoded.length);
  new Uint8Array(exportsObj.memory.buffer, ptr, encoded.length).set(encoded);
  const packed = exportsObj.eval_pipeline(ptr, encoded.length);
  exportsObj.dealloc(ptr, encoded.length);
  return JSON.parse(readPackedString(packed));
}

function renderArtifacts() {
  const packed = exportsObj.render_artifacts();
  return JSON.parse(readPackedString(packed));
}

// 1. Valid draft
const valid = evalPipeline({
  scope: "client",
  hostHandle: "alice_dev",
  reachAt: "alice@example.com",
  tags: ["rust", "wasm", "api"],
  startAtMs: 1765000000000,
  endAtMs: 1765003600000,
});
assert.equal(valid.ok, true);
assert.equal(valid.issues.length, 0);
assert.ok(valid.jsonBytes > 0);
assert.ok(valid.msgpackBytes > 0 && valid.msgpackBytes < valid.jsonBytes);
assert.ok(typeof valid.msgpackHex === "string" && valid.msgpackHex.length > 0);

// 2. Needs normalization + duplicate tag caught by Rust
const norm = evalPipeline({
  scope: "client",
  hostHandle: "  Alice_Dev  ",
  reachAt: "  alice@example.com ",
  tags: [" Rust ", " Web-API ", " rust "],
  startAtMs: 1765000000000,
  endAtMs: 1765003600000,
});
assert.equal(norm.ok, false);
assert.equal(norm.normalized.hostHandle, "alice_dev");
assert.equal(norm.normalized.reachAt, "alice@example.com");
assert.deepEqual(norm.normalized.tags, ["rust", "web-api", "rust"]);
assert.ok(norm.issues.length >= 1);

// 3. Constraint failure
const constraint = evalPipeline({
  scope: "client",
  hostHandle: "a",
  reachAt: "not-an-email",
  tags: ["valid-tag", "Bad Tag!"],
  startAtMs: 1765003600000,
  endAtMs: 1765000000000,
});
assert.equal(constraint.ok, false);
assert.ok(constraint.issues.some((i) => i.code === "INVALID_WINDOW" && i.field === "endAtMs"));

// 4. Server async check invoking JS host callback
const serverTaken = evalPipeline({
  scope: "server",
  hostHandle: "alice_dev",
  reachAt: "taken@acme.dev",
  tags: ["rust", "server"],
  startAtMs: 1765000000000,
  endAtMs: 1765003600000,
});
assert.equal(serverTaken.ok, false);
assert.ok(serverTaken.issues.some((i) => i.code === "EMAIL_TAKEN" && i.field === "reachAt"));

// 5. Contract artifacts rendered live from WASM
const artifacts = renderArtifacts();
const openapi = JSON.parse(artifacts.openapi);
assert.equal(openapi.openapi, "3.1.0");
const schema = JSON.parse(artifacts.jsonSchema);
assert.ok(schema.$defs.CreateBookingBody);
const tools = JSON.parse(artifacts.agentTools);
assert.ok(Array.isArray(tools) && tools.length > 0);
assert.ok(artifacts.typescriptClient.includes("createClient"));

console.log(
  `ok demo WASM smoke test (json=${valid.jsonBytes}B, msgpack=${valid.msgpackBytes}B, artifacts=4)`,
);
