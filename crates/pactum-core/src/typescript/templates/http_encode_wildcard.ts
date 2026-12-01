function encodeWildcard(name: string, value: unknown): string {
  const raw = String(value);
  const trimmed = raw.startsWith("/") ? raw.slice(1) : raw;
  const segments = trimmed.split("/");
  if (segments.length === 0 || segments.some((seg) => seg === "" || seg === "." || seg === "..")) {
    throw new Error(`Invalid wildcard parameter "${name}": ${JSON.stringify(raw)}`);
  }
  return segments.map((seg) => encodeURIComponent(seg)).join("/");
}
