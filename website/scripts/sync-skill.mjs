import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const websiteRoot = path.resolve(__dirname, "..");

const SKILLS = [
  {
    name: "pactum",
    sourceDir: path.resolve(websiteRoot, "..", ".agents", "skills", "pactum"),
    targetDir: path.resolve(websiteRoot, "content", "skill"),
  },
  {
    name: "pactum-migrate-boltffi",
    sourceDir: path.resolve(
      websiteRoot,
      "..",
      ".agents",
      "skills",
      "pactum-migrate-boltffi"
    ),
    targetDir: path.resolve(websiteRoot, "content", "skill-migrate-boltffi"),
  },
];

function copyRecursive(src, dst) {
  fs.mkdirSync(dst, { recursive: true });
  for (const entry of fs.readdirSync(src, { withFileTypes: true })) {
    const srcPath = path.join(src, entry.name);
    const dstPath = path.join(dst, entry.name);
    if (entry.isDirectory()) {
      copyRecursive(srcPath, dstPath);
    } else if (entry.isFile()) {
      fs.copyFileSync(srcPath, dstPath);
    }
  }
}

for (const { name, sourceDir, targetDir } of SKILLS) {
  if (fs.existsSync(path.join(sourceDir, "SKILL.md"))) {
    fs.rmSync(targetDir, { recursive: true, force: true });
    copyRecursive(sourceDir, targetDir);
    console.log(`Synced ${name} skill from ${sourceDir} -> ${targetDir}`);
  } else if (fs.existsSync(path.join(targetDir, "SKILL.md"))) {
    console.log(`Using bundled ${name} skill at ${targetDir}`);
  } else {
    console.error(
      `Error: Neither ${sourceDir}/SKILL.md nor ${targetDir}/SKILL.md exists.`
    );
    process.exit(1);
  }
}
