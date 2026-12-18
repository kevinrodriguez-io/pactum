import { createHighlighter, type Highlighter } from "shiki";

const SUPPORTED_LANGS = [
  "rust",
  "bash",
  "sh",
  "toml",
  "typescript",
  "ts",
  "tsx",
  "javascript",
  "js",
  "python",
  "go",
  "csharp",
  "kotlin",
  "swift",
  "json",
  "yaml",
  "markdown",
] as const;

const LANG_ALIASES: Record<string, string> = {
  rs: "rust",
  shell: "bash",
  zsh: "bash",
  cs: "csharp",
  "c#": "csharp",
  py: "python",
  kt: "kotlin",
  yml: "yaml",
  md: "markdown",
  txt: "text",
  plaintext: "text",
};

let highlighterPromise: Promise<Highlighter> | null = null;

function getHighlighter(): Promise<Highlighter> {
  if (!highlighterPromise) {
    highlighterPromise = createHighlighter({
      themes: ["github-light", "github-dark-default"],
      langs: [...SUPPORTED_LANGS],
    });
  }
  return highlighterPromise;
}

export async function highlightCode(
  code: string,
  lang?: string
): Promise<string> {
  const normalized = (lang ?? "text").toLowerCase().trim();
  const mapped = LANG_ALIASES[normalized] ?? normalized;
  const resolvedLang = (SUPPORTED_LANGS as readonly string[]).includes(mapped)
    ? mapped
    : "text";

  const highlighter = await getHighlighter();
  return highlighter.codeToHtml(code, {
    lang: resolvedLang,
    themes: {
      light: "github-light",
      dark: "github-dark-default",
    },
    defaultColor: false,
  });
}
