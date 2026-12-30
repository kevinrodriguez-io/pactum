import {
  Endpoint,
  HostFormat,
  decodeBookmarkListViewHost,
  routeOf,
  type BookmarkView,
} from "./generated/bookmarks_contract.js";

const api = "http://127.0.0.1:3104";

export async function loadBookmarks(): Promise<BookmarkView[]> {
  const { method, path } = routeOf(Endpoint.ListBookmarks);
  const response = await fetch(`${api}${path}`, { method });
  if (!response.ok) throw new Error(await response.text());
  return decodeBookmarkListViewHost(new Uint8Array(await response.arrayBuffer()), HostFormat.Json).bookmarks;
}
