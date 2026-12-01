export type PactumRequest = {
  operation: keyof typeof CONTRACT_ROUTES;
  method: string;
  path: string;
  status: number;
  expectsBody: boolean;
  query?: Record<string, unknown> | undefined;
  headers?: Record<string, string> | undefined;
  body?: unknown;
};

export type PactumTransport<RequestOptions = PactumRequestOptions> = (
  request: PactumRequest,
  options?: RequestOptions,
) => Promise<unknown>;

export type PactumClientOptions<RequestOptions = PactumRequestOptions> =
  | { transport: PactumTransport<RequestOptions> }
  | (RequestOptions extends PactumRequestOptions ? PactumFetchOptions : never);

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

function joinUrl(baseUrl: string, path: string): string {
  const base = baseUrl.replace(/\/+$/, "");
  const rel = path.startsWith("/") ? path : `/${path}`;
  return `${base}${rel}`;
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
  return url.includes("?") ? `${url}&${qs}` : `${url}?${qs}`;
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
): PactumTransport<PactumRequestOptions> {
  const fetcher: PactumFetch =
    options.fetch ?? ((input, init) => globalThis.fetch(input, init));
  return async (req: PactumRequest, init?: PactumRequestOptions): Promise<unknown> => {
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
    if (!req.expectsBody || res.status === 204) {
      await res.body?.cancel();
      return undefined;
    }
    const text = await res.text();
    return text ? JSON.parse(text) : undefined;
  };
}
