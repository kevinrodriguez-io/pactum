import type { PactumErrorBody, PactumFieldIssue } from "./shared.js";

export type PactumFetch = (input: string, init?: RequestInit) => Promise<Response>;

export type PactumRequestOptions = Omit<RequestInit, "method" | "body" | "headers"> & {
  headers?: HeadersInit | undefined;
};

export type PactumFetchOptions = {
  baseUrl: string;
  fetch?: PactumFetch | undefined;
  headers?: HeadersInit | (() => HeadersInit | Promise<HeadersInit>) | undefined;
  requestInit?: Omit<RequestInit, "method" | "body" | "headers"> | undefined;
};

export type PactumRequest<Operation extends string = string> = {
  operation: Operation;
  method: string;
  path: string;
  status: number;
  expectsBody: boolean;
  query?: Record<string, unknown> | undefined;
  headers?: Record<string, string> | undefined;
  body?: unknown;
};

export type PactumTransport<
  RequestOptions = PactumRequestOptions,
  Operation extends string = string,
> = (request: PactumRequest<Operation>, options?: RequestOptions) => Promise<unknown>;

export type PactumClientOptions<
  RequestOptions = PactumRequestOptions,
  Operation extends string = string,
> =
  | { transport: PactumTransport<RequestOptions, Operation> }
  | PactumFetchOptions;

export type PactumHttpPathSegment =
  | { readonly kind: "static"; readonly value: string }
  | { readonly kind: "param"; readonly name: string; readonly key: string }
  | { readonly kind: "wildcard"; readonly name: string; readonly key: string };

export type PactumHttpMethodSpec<Operation extends string = string> = {
  readonly operation: Operation;
  readonly method: string;
  readonly path: string;
  readonly status: number;
  readonly expectsBody: boolean;
  readonly hasInput: boolean;
  readonly segments?: readonly PactumHttpPathSegment[] | undefined;
  readonly hasQuery?: boolean | undefined;
  readonly hasHeaders?: boolean | undefined;
  readonly hasBody?: boolean | undefined;
};

export class PactumHttpError<Status extends number = number> extends Error {
  readonly status: Status;
  readonly code: string;
  readonly reason: string;
  readonly issues: PactumFieldIssue[];
  readonly body: PactumErrorBody | string | null;
  readonly response: Response;

  constructor(status: Status, response: Response, body: PactumErrorBody | string | null) {
    const structured =
      body !== null &&
      typeof body === "object" &&
      typeof body.code === "string" &&
      typeof body.reason === "string";
    const code = structured ? body.code : `HTTP_${status}`;
    const reason = structured
      ? body.reason
      : response.statusText ||
        (typeof body === "string" && body.trim() ? body.trim().slice(0, 200) : `HTTP ${status}`);
    super(`${code}: ${reason}`);
    this.name = "PactumHttpError";
    this.status = status;
    this.code = code;
    this.reason = reason;
    this.issues = structured && Array.isArray(body.issues) ? body.issues : [];
    this.body = body;
    this.response = response;
    Object.setPrototypeOf(this, new.target.prototype);
  }
}

const CONTROL_CHAR_RE = /[\x00-\x1f\x7f]/;

function coercePathValue(kind: "path" | "wildcard", name: string, value: unknown): string {
  if (typeof value === "string") {
    return value;
  }
  if (typeof value === "number" && Number.isFinite(value)) {
    return String(value);
  }
  throw new Error(
    `Invalid ${kind} parameter "${name}": expected string or finite number, got ${typeof value}`,
  );
}

function safeEncodeURIComponent(kind: "path" | "wildcard", name: string, segment: string): string {
  try {
    return encodeURIComponent(segment);
  } catch {
    throw new Error(`Invalid ${kind} parameter "${name}": malformed UTF-16 sequence`);
  }
}

export function encodePathParam(name: string, value: unknown): string {
  const str = coercePathValue("path", name, value);
  if (str === "" || str === "." || str === ".." || CONTROL_CHAR_RE.test(str)) {
    throw new Error(`Invalid path parameter "${name}": ${JSON.stringify(str)}`);
  }
  return safeEncodeURIComponent("path", name, str);
}

export function encodeWildcard(name: string, value: unknown): string {
  const raw = coercePathValue("wildcard", name, value);
  if (raw.includes("\\") || CONTROL_CHAR_RE.test(raw)) {
    throw new Error(`Invalid wildcard parameter "${name}": ${JSON.stringify(raw)}`);
  }
  const trimmed = raw.startsWith("/") ? raw.slice(1) : raw;
  const segments = trimmed.split("/");
  if (segments.length === 0 || segments.some((seg) => seg === "" || seg === "." || seg === "..")) {
    throw new Error(`Invalid wildcard parameter "${name}": ${JSON.stringify(raw)}`);
  }
  return segments.map((seg) => safeEncodeURIComponent("wildcard", name, seg)).join("/");
}

export function normalizeHeaders(
  src: Record<string, unknown> | undefined,
): Record<string, string> | undefined {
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

function joinUrl(baseUrl: string, path: string): string {
  const hashIdx = baseUrl.indexOf("#");
  const cleanBase = (hashIdx >= 0 ? baseUrl.slice(0, hashIdx) : baseUrl).replace(/\/+$/, "");
  const hash = hashIdx >= 0 ? baseUrl.slice(hashIdx) : "";
  const rel = `/${path.replace(/^\/+/, "")}`;
  return `${cleanBase}${rel}${hash}`;
}

function appendQuery(url: string, query?: Record<string, unknown> | undefined): string {
  if (!query) return url;
  const params = new URLSearchParams();
  for (const [k, v] of Object.entries(query)) {
    if (v === undefined || v === null) continue;
    if (Array.isArray(v)) {
      for (const item of v) {
        if (item !== undefined && item !== null) {
          params.append(k, String(item));
        }
      }
    } else {
      params.append(k, String(v));
    }
  }
  const qs = params.toString();
  if (!qs) return url;
  const hashIdx = url.indexOf("#");
  const beforeHash = hashIdx >= 0 ? url.slice(0, hashIdx) : url;
  const hash = hashIdx >= 0 ? url.slice(hashIdx) : "";
  const sep = beforeHash.includes("?") ? "&" : "?";
  return `${beforeHash}${sep}${qs}${hash}`;
}

function applyHeadersInit(out: Record<string, string>, src: HeadersInit | undefined): void {
  if (!src) return;
  if (typeof Headers !== "undefined" && src instanceof Headers) {
    src.forEach((value, key) => {
      out[key.toLowerCase()] = value;
    });
  } else if (Array.isArray(src)) {
    for (const [k, v] of src) {
      out[k.toLowerCase()] = v;
    }
  } else {
    for (const [k, v] of Object.entries(src)) {
      if (v !== undefined) {
        out[k.toLowerCase()] = v;
      }
    }
  }
}

async function resolveHeaders(
  defaultHeaders: PactumFetchOptions["headers"] | undefined,
  opHeaders: Record<string, string> | undefined,
  initHeaders: HeadersInit | undefined,
  hasBody: boolean,
): Promise<Record<string, string>> {
  const out: Record<string, string> = {};
  const base = typeof defaultHeaders === "function" ? await defaultHeaders() : defaultHeaders;
  applyHeadersInit(out, base);
  if (hasBody && !("content-type" in out)) {
    out["content-type"] = "application/json";
  }
  applyHeadersInit(out, opHeaders);
  applyHeadersInit(out, initHeaders);
  return out;
}

async function parseErrorBody(res: Response): Promise<PactumErrorBody | string | null> {
  const text = await res.text();
  if (!text) return null;
  try {
    const parsed: unknown = JSON.parse(text);
    if (
      parsed !== null &&
      typeof parsed === "object" &&
      typeof (parsed as Record<string, unknown>).code === "string" &&
      typeof (parsed as Record<string, unknown>).reason === "string"
    ) {
      return parsed as PactumErrorBody;
    }
  } catch {
    // Non-JSON error body; fall back to raw text.
  }
  return text;
}

export function createFetchTransport(
  options: PactumFetchOptions,
): PactumTransport<PactumRequestOptions, string> {
  const fetcher: PactumFetch =
    options.fetch ?? ((input, init) => globalThis.fetch(input, init));
  return async (req: PactumRequest<string>, init?: PactumRequestOptions): Promise<unknown> => {
    const url = appendQuery(joinUrl(options.baseUrl, req.path), req.query);
    const hasBody = req.body !== undefined;
    const headers = await resolveHeaders(options.headers, req.headers, init?.headers, hasBody);
    const { headers: _ignoredHeaders, ...perCallInit } = init ?? {};
    const fetchInit: RequestInit = {
      ...(options.requestInit ?? {}),
      ...perCallInit,
      method: req.method,
      headers,
    };
    if (hasBody) {
      fetchInit.body = JSON.stringify(req.body);
    }
    const res = await fetcher(url, fetchInit);
    if (!res.ok) {
      throw new PactumHttpError(res.status, res, await parseErrorBody(res));
    }
    if (!req.expectsBody) {
      await res.body?.cancel();
      return undefined;
    }
    if (res.status === 204) {
      await res.body?.cancel();
      throw new PactumHttpError(
        res.status,
        res,
        "Expected JSON response body, received 204 No Content",
      );
    }
    const text = await res.text();
    if (!text) {
      throw new PactumHttpError(res.status, res, "Expected JSON response body, received empty body");
    }
    try {
      return JSON.parse(text);
    } catch {
      throw new PactumHttpError(res.status, res, text);
    }
  };
}

export function resolveHttpTransport<
  RequestOptions = PactumRequestOptions,
  Operation extends string = string,
>(
  options: PactumClientOptions<RequestOptions, Operation>,
): PactumTransport<RequestOptions, Operation> {
  return "transport" in options
    ? options.transport
    : (createFetchTransport(options) as unknown as PactumTransport<RequestOptions, Operation>);
}

export function bindHttpClient<
  RequestOptions = PactumRequestOptions,
  Operation extends string = string,
  Client = Record<string, unknown>,
>(
  options: PactumClientOptions<RequestOptions, Operation>,
  methods: Record<string, PactumHttpMethodSpec<Operation>>,
): Client {
  const entries = Object.entries(methods);
  if (entries.length === 0) {
    return {} as Client;
  }
  const transport = resolveHttpTransport(options);
  const client: Record<string, unknown> = {};
  for (const [methodName, spec] of entries) {
    client[methodName] = async (arg0?: unknown, arg1?: unknown): Promise<unknown> => {
      const input = (spec.hasInput ? (arg0 ?? {}) : undefined) as
        | {
            params?: Record<string, unknown> | undefined;
            query?: Record<string, unknown> | undefined;
            headers?: Record<string, unknown> | undefined;
            body?: unknown;
          }
        | undefined;
      const init = (spec.hasInput ? arg1 : arg0) as RequestOptions | undefined;

      let resolvedPath = spec.path;
      if (spec.segments && spec.segments.length > 0) {
        const params = input?.params ?? {};
        let out = "";
        for (const seg of spec.segments) {
          out += "/";
          if (seg.kind === "static") {
            out += seg.value;
          } else if (seg.kind === "param") {
            out += encodePathParam(seg.name, params[seg.key]);
          } else {
            out += encodeWildcard(seg.name, params[seg.key]);
          }
        }
        resolvedPath = out;
      }

      const headers = spec.hasHeaders ? normalizeHeaders(input?.headers) : undefined;
      const req: PactumRequest<Operation> = {
        operation: spec.operation,
        method: spec.method,
        path: resolvedPath,
        status: spec.status,
        expectsBody: spec.expectsBody,
        ...(spec.hasQuery && input?.query !== undefined ? { query: input.query } : {}),
        ...(headers !== undefined ? { headers } : {}),
        ...(spec.hasBody ? { body: input?.body } : {}),
      };

      const res = await transport(req, init);
      return spec.expectsBody ? res : undefined;
    };
  }
  return client as Client;
}
