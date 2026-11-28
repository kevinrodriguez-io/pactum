// Types matching OpenAPI `components.schemas` (zero WASM, zero @ubjs/wasm).

export interface CreateContactBody {
  handle: string;
  fullName: string;
  reachAt: string;
  tags: string[];
}

export interface ContactView {
  id: number;
  handle: string;
  fullName: string;
  reachAt: string;
  tags: string[];
}

export interface ContactListView {
  contacts: ContactView[];
}

export interface OkView {
  ok: boolean;
}

export interface WireViolation {
  field: string;
  code: string;
  reason: string;
}

export interface ErrorView {
  code: string;
  reason: string;
  violations: WireViolation[];
}

export interface OpenApiSpec {
  openapi: string;
  paths: Record<
    string,
    Record<
      string,
      {
        operationId?: string;
        responses?: Record<string, unknown>;
      }
    >
  >;
}
