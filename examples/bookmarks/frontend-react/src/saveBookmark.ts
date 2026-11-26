import {
  HostFormat,
  encodeCreateBookmarkBodyHost,
  type CreateBookmarkBody,
} from "./generated/bookmarks_contract.js";

const api = "http://127.0.0.1:3104";

export async function saveBookmark(body: CreateBookmarkBody): Promise<void> {
  const bytes = encodeCreateBookmarkBodyHost(body, HostFormat.Json);
  const response = await fetch(`${api}/api/bookmarks`, {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: bytes,
  });
  if (!response.ok) throw new Error(await response.text());
}
