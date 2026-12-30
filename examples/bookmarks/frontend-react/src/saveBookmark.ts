import {
  Endpoint,
  HostFormat,
  encodeCreateBookmarkBodyHost,
  routeOf,
  type CreateBookmarkBody,
} from "./generated/bookmarks_contract.js";

const api = "http://127.0.0.1:3104";

export async function saveBookmark(body: CreateBookmarkBody): Promise<void> {
  const { method, path } = routeOf(Endpoint.CreateBookmark);
  const bytes = encodeCreateBookmarkBodyHost(body, HostFormat.Json);
  const response = await fetch(`${api}${path}`, {
    method,
    headers: { "content-type": "application/json" },
    body: bytes as Uint8Array<ArrayBuffer>,
  });
  if (!response.ok) throw new Error(await response.text());
}
