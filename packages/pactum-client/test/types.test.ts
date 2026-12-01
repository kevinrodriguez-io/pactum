import {
  createFetchTransport,
  createWebSocketTransport,
  createWsEventSession,
  createWsSession,
  resolveHttpTransport,
  type PactumClientOptions,
  type PactumRequest,
  type PactumRequestOptions,
  type PactumTransport,
  type PactumWsClientOptions,
  type PactumWsSendOptions,
  type PactumWsSocketLike,
} from "../src/index.js";

// @types/ws-style 4-overload literal-typed WebSocket compatibility
interface NodeWsLike {
  readonly readyState?: number;
  send(data: string | ArrayBuffer | ArrayBufferView): void;
  close(code?: number, reason?: string): void;
  addEventListener(method: "message", cb: (event: { data: unknown }) => void): void;
  addEventListener(method: "close", cb: (event: { code: number; reason: string }) => void): void;
  addEventListener(method: "error", cb: (event: { message: string }) => void): void;
  addEventListener(method: "open", cb: (event: unknown) => void): void;
  removeEventListener(method: "message", cb: (event: { data: unknown }) => void): void;
  removeEventListener(method: "close", cb: (event: { code: number; reason: string }) => void): void;
  removeEventListener(method: "error", cb: (event: { message: string }) => void): void;
  removeEventListener(method: "open", cb: (event: unknown) => void): void;
}

type CustomHttpOpts = { retry?: number | undefined };
type CustomWsSendOpts = PactumWsSendOptions & { priority?: "high" | "low" | undefined };
type RouteName = "list_items" | "create_item";

export function verifyTypes(
  nodeWs: NodeWsLike,
  httpOpts: PactumClientOptions<CustomHttpOpts, RouteName>,
  wsOpts: PactumWsClientOptions<CustomWsSendOpts>,
) {
  const sock: PactumWsSocketLike = nodeWs;

  // Generic PactumTransport<CustomHttpOpts> is contravariantly assignable to a narrow Operation union
  const genericCustom: PactumTransport<CustomHttpOpts> = async (_req: PactumRequest) => ({});
  const narrowed: PactumTransport<CustomHttpOpts, RouteName> = genericCustom;
  const resolvedCustom = resolveHttpTransport<CustomHttpOpts, RouteName>({ transport: narrowed });
  const resolvedUnion = resolveHttpTransport(httpOpts);

  const defaultFetch: PactumTransport<PactumRequestOptions, RouteName> =
    createFetchTransport({ baseUrl: "https://api.example.test" });

  const wsTransport = createWebSocketTransport({ socket: sock });
  const wsSession = createWsSession<{ type: "ping" }, CustomWsSendOpts>(wsOpts);
  const wsEvents = createWsEventSession<{ type: "ping" }>({ transport: wsTransport });

  return { resolvedCustom, resolvedUnion, defaultFetch, wsSession, wsEvents };
}
