#!/usr/bin/env node
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import zlib from "node:zlib";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const websiteDir = path.resolve(__dirname, "..");
const manifestPath = path.join(websiteDir, "demo-contract", "Cargo.toml");
const targetWasm = path.join(
  websiteDir,
  "demo-contract",
  "target",
  "wasm32-unknown-unknown",
  "wasm",
  "pactum_playground_demo.wasm",
);
const outDir = path.join(websiteDir, "public", "wasm");
const outWasm = path.join(outDir, "pactum_playground.wasm");
const metaOut = path.join(websiteDir, "src", "lib", "playground-wasm-meta.json");

execFileSync(
  "cargo",
  [
    "build",
    "--manifest-path",
    manifestPath,
    "--target",
    "wasm32-unknown-unknown",
    "--profile",
    "wasm",
  ],
  { stdio: "inherit", cwd: websiteDir },
);

fs.mkdirSync(outDir, { recursive: true });
fs.copyFileSync(targetWasm, outWasm);

let optimized = false;
try {
  execFileSync("wasm-opt", ["--version"], { stdio: "ignore" });
  const tmpOpt = `${outWasm}.opt`;
  execFileSync(
    "wasm-opt",
    [
      "-Oz",
      "--enable-bulk-memory",
      "--enable-sign-ext",
      "--enable-nontrapping-float-to-int",
      outWasm,
      "-o",
      tmpOpt,
    ],
    { stdio: "inherit" },
  );
  fs.renameSync(tmpOpt, outWasm);
  optimized = true;
} catch {
  // wasm-opt not available; keep cargo --profile wasm output
}

const rawBytes = fs.readFileSync(outWasm);
const gzipBytes = zlib.gzipSync(rawBytes, { level: 9 }).length;

fs.mkdirSync(path.dirname(metaOut), { recursive: true });
fs.writeFileSync(
  metaOut,
  `${JSON.stringify({ rawBytes: rawBytes.length, gzipBytes }, null, 2)}\n`,
);

console.log(
  `built ${path.relative(websiteDir, outWasm)} (raw=${rawBytes.length}B, gzip=${gzipBytes}B, wasm-opt=${optimized})`,
);
