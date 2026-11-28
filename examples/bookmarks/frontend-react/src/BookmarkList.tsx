import { bookmarkDomain, type BookmarkView } from "./generated/bookmarks_contract.js";

export function BookmarkList({ rows }: { rows: BookmarkView[] }) {
  return (
    <ul>
      {rows.map((row) => (
        <li key={row.id.toString()}>
          <a href={row.url}>{row.title}</a> [{bookmarkDomain(row.url)}] {row.tags.join(", ")} ({row.rating})
        </li>
      ))}
    </ul>
  );
}
