function normalizeHeaders(src: Record<string, unknown> | undefined): Record<string, string> | undefined {
  if (!src) return undefined;
  const out: Record<string, string> = {};
  let hasAny = false;
  for (const [k, v] of Object.entries(src)) {
    if (v !== undefined && v !== null) {
      out[k] = String(v);
      hasAny = true;
    }
  }
  return hasAny ? out : undefined;
}
