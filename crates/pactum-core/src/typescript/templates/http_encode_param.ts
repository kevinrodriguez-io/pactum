function encodePathParam(name: string, value: unknown): string {
  const str = String(value);
  if (str === "" || str === "." || str === "..") {
    throw new Error(`Invalid path parameter "${name}": ${JSON.stringify(str)}`);
  }
  return encodeURIComponent(str);
}
