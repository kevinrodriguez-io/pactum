import type {
  ContactListView,
  ContactView,
  CreateContactBody,
  ErrorView,
  OkView,
  OpenApiSpec,
} from "./types.ts";

export class ApiValidationError extends Error {
  readonly code: string;
  readonly violations: ErrorView["violations"];

  constructor(err: ErrorView) {
    super(`${err.code}: ${err.reason}`);
    this.code = err.code;
    this.violations = err.violations ?? [];
  }
}

interface RouteTarget {
  method: string;
  path: string;
}

export function routesFromOpenApi(spec: OpenApiSpec): Map<string, RouteTarget> {
  const map = new Map<string, RouteTarget>();
  for (const [path, methods] of Object.entries(spec.paths)) {
    for (const [method, op] of Object.entries(methods)) {
      if (op.operationId) {
        map.set(op.operationId, { method: method.toUpperCase(), path });
      }
    }
  }
  return map;
}

export class ContactsClient {
  private readonly baseUrl: string;
  private readonly routes: Map<string, RouteTarget>;

  constructor(baseUrl: string, spec: OpenApiSpec) {
    this.baseUrl = baseUrl.replace(/\/$/, "");
    this.routes = routesFromOpenApi(spec);
  }

  static async discover(baseUrl: string): Promise<ContactsClient> {
    const res = await fetch(`${baseUrl.replace(/\/$/, "")}/openapi.json`);
    if (!res.ok) throw new Error(`failed to fetch openapi.json: ${res.status}`);
    const spec = (await res.json()) as OpenApiSpec;
    return new ContactsClient(baseUrl, spec);
  }

  private endpoint(opId: string, params: Record<string, string | number> = {}): RouteTarget {
    const target = this.routes.get(opId);
    if (!target) throw new Error(`missing OpenAPI operationId: ${opId}`);
    let path = target.path;
    for (const [k, v] of Object.entries(params)) {
      path = path.replace(`{${k}}`, encodeURIComponent(String(v)));
    }
    return { method: target.method, path: `${this.baseUrl}${path}` };
  }

  async listContacts(): Promise<ContactListView> {
    const { method, path } = this.endpoint("list_contacts");
    const res = await fetch(path, { method });
    if (!res.ok) throw new Error(await res.text());
    return (await res.json()) as ContactListView;
  }

  async createContact(body: CreateContactBody): Promise<ContactView> {
    const { method, path } = this.endpoint("create_contact");
    const res = await fetch(path, {
      method,
      headers: { "content-type": "application/json" },
      body: JSON.stringify(body),
    });
    if (res.status === 422) {
      throw new ApiValidationError((await res.json()) as ErrorView);
    }
    if (!res.ok) throw new Error(await res.text());
    return (await res.json()) as ContactView;
  }

  async deleteContact(id: number): Promise<OkView> {
    const { method, path } = this.endpoint("delete_contact", { id });
    const res = await fetch(path, { method });
    if (!res.ok) throw new Error(await res.text());
    return (await res.json()) as OkView;
  }
}
