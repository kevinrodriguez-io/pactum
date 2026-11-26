import { HostFormat, decodeBookmarkListViewHost, type BookmarkView } from "./generated/bookmarks_contract.js";

const api = "http://127.0.0.1:3104";

export async function loadBookmarks(): Promise<BookmarkView[]> {
  const response = await fetch(`${api}/api/bookmarks`);
  if (!response.ok) throw new Error(await response.text());
  return decodeBookmarkListViewHost(await response.arrayBuffer(), HostFormat.Json).bookmarks;
}
