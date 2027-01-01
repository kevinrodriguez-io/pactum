import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(__dirname, "..");
const docsDir = path.join(repoRoot, "website", "content", "docs");

const errors = [];

function fail(msg) {
  errors.push(msg);
}

function slugifyHeading(text) {
  return text
    .toLowerCase()
    .replace(/[`*_~[\](){}<>]/g, "")
    .replace(/[^a-z0-9\s-]/g, "")
    .trim()
    .replace(/\s+/g, "-")
    .replace(/-+/g, "-");
}

function stripFrontmatter(raw) {
  const m = raw.match(/^---\r?\n([\s\S]*?)\r?\n---\r?\n([\s\S]*)$/);
  return m ? { frontmatter: m[1], body: m[2] } : { frontmatter: "", body: raw };
}

function extractHeadings(markdown) {
  const headings = new Set();
  const counts = new Map();
  let inFence = false;
  for (const rawLine of markdown.split(/\r?\n/)) {
    const trimmed = rawLine.trim();
    if (trimmed.startsWith("```") || trimmed.startsWith("~~~")) {
      inFence = !inFence;
      continue;
    }
    if (inFence) continue;
    const match = trimmed.match(/^(#{1,6})\s+(.+?)\s*#*$/);
    if (!match) continue;
    const text = match[2]
      .replace(/`([^`]+)`/g, "$1")
      .replace(/\*\*([^*]+)\*\*/g, "$1")
      .replace(/\*([^*]+)\*/g, "$1")
      .replace(/\[([^\]]+)\]\([^)]+\)/g, "$1")
      .trim();
    const base = slugifyHeading(text) || "section";
    const seen = counts.get(base) ?? 0;
    counts.set(base, seen + 1);
    headings.add(seen === 0 ? base : `${base}-${seen}`);
  }
  return headings;
}

// 1. Collect website docs routes, headings, and frontmatter orders
const docHeadings = new Map();
const seenOrders = new Map();

for (const file of fs.readdirSync(docsDir).filter((f) => f.endsWith(".md")).sort()) {
  const full = path.join(docsDir, file);
  const raw = fs.readFileSync(full, "utf8");
  const { frontmatter, body } = stripFrontmatter(raw);
  const stem = file.replace(/\.md$/, "");
  const route = stem === "index" ? "/docs" : `/docs/${stem}`;
  docHeadings.set(route, extractHeadings(body));

  const orderMatch = frontmatter.match(/^order:\s*(\d+)\s*$/m);
  if (!orderMatch) {
    fail(`website/content/docs/${file}: missing numeric \`order:\` in frontmatter`);
  } else {
    const order = Number(orderMatch[1]);
    if (seenOrders.has(order)) {
      fail(
        `website/content/docs/${file}: duplicate \`order: ${order}\` (also used by ${seenOrders.get(order)})`
      );
    } else {
      seenOrders.set(order, file);
    }
  }
}

const GITHUB_DOCS_BLOB =
  "https://github.com/kevinrodriguez-io/pactum/blob/main/website/content/docs/";

function githubDocsUrlToSitePath(target) {
  if (!target.startsWith(GITHUB_DOCS_BLOB)) return null;
  const rest = target.slice(GITHUB_DOCS_BLOB.length);
  const [file, anchor] = rest.split("#", 2);
  if (!file.endsWith(".md")) return null;
  const stem = file.slice(0, -3);
  const route = stem === "index" ? "/docs" : `/docs/${stem}`;
  return anchor ? `${route}#${anchor}` : route;
}

function stripFencedCode(markdown) {
  const out = [];
  let inFence = false;
  for (const rawLine of markdown.split(/\r?\n/)) {
    const trimmed = rawLine.trim();
    if (trimmed.startsWith("```") || trimmed.startsWith("~~~")) {
      inFence = !inFence;
      continue;
    }
    if (!inFence) out.push(rawLine);
  }
  return out.join("\n");
}

function checkSiteDocsLink(label, urlPath) {
  const [route, anchor] = urlPath.split("#", 2);
  if (route.endsWith(".md")) return;
  if (!docHeadings.has(route)) {
    fail(`${label}: missing route \`${urlPath}\``);
  } else if (anchor && !docHeadings.get(route).has(anchor)) {
    fail(`${label}: broken anchor \`${urlPath}\``);
  }
}

// 2. Check internal /docs links and anchors in website/content/docs/*.md
for (const file of fs.readdirSync(docsDir).filter((f) => f.endsWith(".md")).sort()) {
  const raw = fs.readFileSync(path.join(docsDir, file), "utf8");
  const { body } = stripFrontmatter(raw);
  const prose = stripFencedCode(body);
  const ownRoute = file === "index.md" ? "/docs" : `/docs/${file.replace(/\.md$/, "")}`;

  for (const m of prose.matchAll(/\]\((\/docs[^)#\s]*(?:#[^)\s]+)?)\)/g)) {
    checkSiteDocsLink(`website/content/docs/${file}`, m[1]);
  }

  for (const m of prose.matchAll(
    /\]\((https:\/\/github\.com\/kevinrodriguez-io\/pactum\/blob\/main\/website\/content\/docs\/[^)\s]+)\)/g
  )) {
    const sitePath = githubDocsUrlToSitePath(m[1]);
    if (sitePath) checkSiteDocsLink(`website/content/docs/${file}`, sitePath);
  }

  // Same-page #anchor links
  for (const m of prose.matchAll(/\]\((#[a-z0-9-]+)\)/g)) {
    const anchor = m[1].slice(1);
    if (!docHeadings.get(ownRoute).has(anchor)) {
      fail(`website/content/docs/${file}: broken same-page anchor \`#${anchor}\``);
    }
  }
}

// 3. Check links & anchors in website/src/lib/docs.ts
const docsTsPath = path.join(repoRoot, "website", "src", "lib", "docs.ts");
const docsTs = fs.readFileSync(docsTsPath, "utf8");
for (const m of docsTs.matchAll(/href:\s*"([^"]+)"/g)) {
  const href = m[1];
  if (!href.startsWith("/docs")) continue;
  checkSiteDocsLink("website/src/lib/docs.ts", href);
}

// 4. Check relative links and site /docs URLs in root, docs, crates, packages, and top-level example READMEs
function collectMarkdownFiles() {
  const files = [
    "README.md",
    "CONTRIBUTING.md",
    "PUBLISHING.md",
    "SECURITY.md",
    "packages/pactum-client/README.md",
  ].map((rel) => path.join(repoRoot, rel));

  for (const dir of ["docs", "crates", "examples"]) {
    const base = path.join(repoRoot, dir);
    if (!fs.existsSync(base)) continue;
    for (const entry of fs.readdirSync(base, { withFileTypes: true })) {
      const p = path.join(base, entry.name);
      if (dir === "docs" && entry.isFile() && entry.name.endsWith(".md")) {
        files.push(p);
      } else if (entry.isDirectory()) {
        const readme = path.join(p, "README.md");
        if (fs.existsSync(readme)) files.push(readme);
      }
    }
  }
  return files.filter((f) => fs.existsSync(f));
}

for (const file of collectMarkdownFiles()) {
  const rel = path.relative(repoRoot, file);
  const content = fs.readFileSync(file, "utf8");
  const prose = stripFencedCode(content);
  const selfHeadings = extractHeadings(content);
  for (const m of prose.matchAll(/\]\(([^)#\s]+)?(#[^)\s]+)?\)/g)) {
    const target = m[1] ?? "";
    const anchor = m[2]?.slice(1);
    const githubDocsPath = githubDocsUrlToSitePath(
      `${target}${anchor ? `#${anchor}` : ""}`
    );
    if (githubDocsPath) {
      checkSiteDocsLink(rel, githubDocsPath);
      continue;
    }
    if (
      target.startsWith("http://") ||
      target.startsWith("https://") ||
      target.startsWith("mailto:") ||
      target.startsWith("file://")
    ) {
      continue;
    }
    if (!target && anchor) {
      if (!selfHeadings.has(anchor)) {
        fail(`${rel}: broken same-page anchor \`#${anchor}\``);
      }
      continue;
    }
    if (!target) continue;
    const resolved = path.resolve(path.dirname(file), target);
    if (!fs.existsSync(resolved)) {
      fail(`${rel}: missing relative link target \`${target}\``);
    } else if (anchor && target.endsWith(".md")) {
      const targetHeadings = extractHeadings(fs.readFileSync(resolved, "utf8"));
      if (!targetHeadings.has(anchor)) {
        fail(`${rel}: broken anchor \`${target}#${anchor}\``);
      }
    }
  }
}

// 5. Verify synced docs/*.md match website/content/docs/*.md
try {
  execFileSync(process.execPath, [path.join(repoRoot, "website", "scripts", "sync-docs.mjs"), "--check"], {
    stdio: "pipe",
  });
} catch (err) {
  const detail = (err.stderr?.toString() || err.stdout?.toString() || err.message).trim();
  fail(detail);
}

// 6. Verify version parity across Cargo.toml, pactum-client, site.ts, PUBLISHING.md, for-agents.md
const cargoToml = fs.readFileSync(path.join(repoRoot, "Cargo.toml"), "utf8");
const wsSection = cargoToml.match(/\[workspace\.package\][\s\S]*?(?=\n\[|$)/)?.[0] ?? "";
const version = wsSection.match(/^version\s*=\s*"([^"]+)"/m)?.[1];
if (!version) {
  fail("Cargo.toml: could not read [workspace.package].version");
} else {
  const clientPkg = JSON.parse(
    fs.readFileSync(path.join(repoRoot, "packages", "pactum-client", "package.json"), "utf8")
  );
  if (clientPkg.version !== version) {
    fail(
      `packages/pactum-client/package.json: version ${clientPkg.version} !== Cargo.toml ${version}`
    );
  }
  const siteTs = fs.readFileSync(path.join(repoRoot, "website", "src", "lib", "site.ts"), "utf8");
  const siteVer = siteTs.match(/SITE_VERSION\s*=\s*"([^"]+)"/)?.[1];
  if (siteVer !== version) {
    fail(`website/src/lib/site.ts: SITE_VERSION ${siteVer} !== Cargo.toml ${version}`);
  }
  const publishing = fs.readFileSync(path.join(repoRoot, "PUBLISHING.md"), "utf8");
  if (!publishing.includes(`git tag v${version}`)) {
    fail(`PUBLISHING.md: expected \`git tag v${version}\``);
  }
  const forAgents = fs.readFileSync(path.join(docsDir, "for-agents.md"), "utf8");
  if (!forAgents.includes(`(v${version})`)) {
    fail(`website/content/docs/for-agents.md: expected prompt snippet version \`(v${version})\``);
  }
}

if (errors.length > 0) {
  console.error(`Doc verification failed (${errors.length} issue(s)):`);
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log(
  `Docs check passed (${docHeadings.size} website pages, ${collectMarkdownFiles().length} markdown files, version ${version}).`
);
