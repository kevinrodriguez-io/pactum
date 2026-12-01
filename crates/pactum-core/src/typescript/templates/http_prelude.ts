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
