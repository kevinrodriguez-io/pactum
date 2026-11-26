import { type SubmitEvent } from "react";

type Props = {
  url: string;
  title: string;
  tags: string;
  rating: number;
  onUrl: (value: string) => void;
  onTitle: (value: string) => void;
  onTags: (value: string) => void;
  onRating: (value: number) => void;
  onSubmit: (event: SubmitEvent) => void;
};

export function BookmarkForm(props: Props) {
  return (
    <form onSubmit={props.onSubmit}>
      <input value={props.url} onChange={(event) => props.onUrl(event.target.value)} />
      <input value={props.title} onChange={(event) => props.onTitle(event.target.value)} placeholder="title" />
      <input value={props.tags} onChange={(event) => props.onTags(event.target.value)} placeholder="tags" />
      <input
        type="number"
        min={1}
        max={5}
        value={props.rating}
        onChange={(event) => props.onRating(Number(event.target.value))}
      />
      <button>Save</button>
    </form>
  );
}
