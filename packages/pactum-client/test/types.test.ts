import {
  bindHttpClient,
  bindWsClient,
  createFetchTransport,
  createWebSocketTransport,
  createWsEventSession,
  createWsSession,
  resolveHttpTransport,
  type PactumClientOptions,
  type PactumRequest,
  type PactumRequestOptions,
  type PactumTransport,
  type PactumWsBaseClient,
  type PactumWsClientOptions,
  type PactumWsSendOptions,
  type PactumWsSocketLike,
  type PactumWsTransport,
} from "../src/index.js";

type AssertEqual<A, B> = (<T>() => T extends A ? 1 : 2) extends <T>() => T extends B ? 1 : 2
  ? true
  : false;
function expectTrue<T extends true>(_v?: T): void {}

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
type DemoHttpClient<R = PactumRequestOptions> = { listItems(init?: R): Promise<string[]> };
type DemoWsClient<S extends PactumWsSendOptions = PactumWsSendOptions> = PactumWsBaseClient<{
  type: "ping";
}> & { ping(init?: S): Promise<void> };

function makeDemoHttp<R = PactumRequestOptions>(
  options: PactumClientOptions<R, RouteName>,
): DemoHttpClient<R> {
  return bindHttpClient<R, RouteName, DemoHttpClient<R>>(options, {
    listItems: {
      operation: "list_items",
      method: "GET",
      path: "/items",
      status: 200,
      expectsBody: true,
      hasInput: false,
    },
  });
}

function makeDemoWs<S extends PactumWsSendOptions = PactumWsSendOptions>(
  options: PactumWsClientOptions<S>,
): DemoWsClient<S> {
  return bindWsClient<{ type: "ping" }, S, DemoWsClient<S>>(options, {
    ping: { wire: "ping", tag: "command", hasInput: false, expectsReply: false },
  });
}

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

  const defaultFetch: PactumTransport<PactumRequestOptions, RouteName> = createFetchTransport({
    baseUrl: "https://api.example.test",
  });

  // Single-signature createClient / createWsClient inference checks
  const httpDefault = makeDemoHttp({ baseUrl: "https://api.example.test" });
  expectTrue<AssertEqual<typeof httpDefault, DemoHttpClient<PactumRequestOptions>>>();
  const httpCustom = makeDemoHttp({ transport: genericCustom });
  expectTrue<AssertEqual<typeof httpCustom, DemoHttpClient<CustomHttpOpts>>>();
  const httpFromUnion = makeDemoHttp(httpOpts);
  expectTrue<AssertEqual<typeof httpFromUnion, DemoHttpClient<CustomHttpOpts>>>();

  const wsTransport = createWebSocketTransport({ socket: sock });
  const wsDefault = makeDemoWs({ socket: sock });
  expectTrue<AssertEqual<typeof wsDefault, DemoWsClient<PactumWsSendOptions>>>();
  const customWsTransport: PactumWsTransport<CustomWsSendOpts> = {
    send() {},
    onFrame() {
      return () => {};
    },
  };
  const wsCustom = makeDemoWs({ transport: customWsTransport });
  expectTrue<AssertEqual<typeof wsCustom, DemoWsClient<CustomWsSendOpts>>>();
  const wsFromUnion = makeDemoWs(wsOpts);
  expectTrue<AssertEqual<typeof wsFromUnion, DemoWsClient<CustomWsSendOpts>>>();

  const wsSession = createWsSession<{ type: "ping" }, CustomWsSendOpts>(wsOpts);
  const wsEvents = createWsEventSession<{ type: "ping" }>({ transport: wsTransport });

  return {
    resolvedCustom,
    resolvedUnion,
    defaultFetch,
    httpDefault,
    httpCustom,
    httpFromUnion,
    wsDefault,
    wsCustom,
    wsFromUnion,
    wsSession,
    wsEvents,
  };
}
