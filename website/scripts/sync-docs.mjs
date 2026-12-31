import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const websiteRoot = path.resolve(__dirname, "..");
const repoRoot = path.resolve(websiteRoot, "..");
const GITHUB_DOCS_BLOB =
  "https://github.com/kevinrodriguez-io/pactum/blob/main/website/content/docs";

function siteDocsPathToRepoUrl(target) {
  const hashIndex = target.indexOf("#");
  const route = hashIndex === -1 ? target : target.slice(0, hashIndex);
  const anchor = hashIndex === -1 ? "" : target.slice(hashIndex);
  const slug = route === "/docs" ? "index" : route.slice("/docs/".length);
  return `${GITHUB_DOCS_BLOB}/${slug}.md${anchor}`;
}

const SYNCED_DOCS = [
  {
    src: path.join(websiteRoot, "content", "docs", "existing-rust-cores.md"),
    dst: path.join(repoRoot, "docs", "existing-rust-cores.md"),
  },
  {
    src: path.join(websiteRoot, "content", "docs", "migrating-to-boltffi.md"),
    dst: path.join(repoRoot, "docs", "migrating-to-boltffi.md"),
  },
];

function stripFrontmatterAndRewriteLinks(raw) {
  const match = raw.match(/^---\r?\n([\s\S]*?)\r?\n---\r?\n([\s\S]*)$/);
  const frontmatter = match ? match[1] : "";
  const body = (match ? match[2] : raw).trimStart();
  const titleMatch = frontmatter.match(/^title:\s*(.+?)\s*$/m);
  const title = titleMatch ? titleMatch[1].replace(/^["']|["']$/g, "") : null;
  const heading = title ? `# ${title}\n\n` : "";
  const rewritten = body.replace(
    /\]\((\/docs(?:\/[a-z0-9-]+)?(?:#[a-z0-9-]+)?)\)/g,
    (_, target) => `](${siteDocsPathToRepoUrl(target)})`
  );
  return `<!-- Generated from website/content/docs/ via \`node website/scripts/sync-docs.mjs\`. Do not edit directly. -->\n\n${heading}${rewritten.trimEnd()}\n`;
}

const checkOnly = process.argv.includes("--check");
let drifted = false;

for (const { src, dst } of SYNCED_DOCS) {
  const expected = stripFrontmatterAndRewriteLinks(fs.readFileSync(src, "utf8"));
  if (checkOnly) {
    const actual = fs.existsSync(dst) ? fs.readFileSync(dst, "utf8") : "";
    if (actual !== expected) {
      console.error(
        `error: ${path.relative(repoRoot, dst)} is out of sync with ${path.relative(repoRoot, src)}; run \`node website/scripts/sync-docs.mjs\``
      );
      drifted = true;
    }
  } else {
    fs.mkdirSync(path.dirname(dst), { recursive: true });
    fs.writeFileSync(dst, expected, "utf8");
    console.log(`Synced ${path.relative(repoRoot, src)} -> ${path.relative(repoRoot, dst)}`);
  }
}

if (drifted) process.exit(1);
