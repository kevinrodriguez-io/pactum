import { type SubmitEvent, useEffect, useState } from "react";
import { BookmarkForm } from "./BookmarkForm.js";
import { BookmarkList } from "./BookmarkList.js";
import { failureText } from "./failure.js";
import { loadBookmarks } from "./loadBookmarks.js";
import { saveBookmark } from "./saveBookmark.js";
import type { BookmarkView } from "./generated/bookmarks_contract.js";

export function App() {
  const [rows, setRows] = useState<BookmarkView[]>([]);
  const [url, setUrl] = useState("https://");
  const [title, setTitle] = useState("");
  const [tags, setTags] = useState("rust");
  const [rating, setRating] = useState(3);
  const [error, setError] = useState("");

  useEffect(() => {
    loadBookmarks().then(setRows).catch((err: unknown) => setError(failureText(err)));
  }, []);

  async function onSubmit(event: SubmitEvent) {
    event.preventDefault();
    try {
      await saveBookmark({
        url,
        title,
        tags: tags.split(",").map((tag) => tag.trim()).filter((tag) => tag.length > 0),
        rating,
      });
      setError("");
      setRows(await loadBookmarks());
    } catch (err) {
      setError(failureText(err));
    }
  }

  return (
    <main>
      <h1>Bookmarks</h1>
      <BookmarkForm
        url={url}
        title={title}
        tags={tags}
        rating={rating}
        onUrl={setUrl}
        onTitle={setTitle}
        onTags={setTags}
        onRating={setRating}
        onSubmit={onSubmit}
      />
      {error ? <p>{error}</p> : null}
      <BookmarkList rows={rows} />
    </main>
  );
}
