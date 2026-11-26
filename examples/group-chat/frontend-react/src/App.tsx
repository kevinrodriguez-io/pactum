import { type SubmitEvent, useEffect, useState } from "react";
import { encodeJoin, encodeSend } from "./encodeCommand";
import { failureText } from "./failure";
import { loadGroups } from "./loadGroups";
import { readFrame } from "./readFrame";
import type { GroupView } from "./generated/group_chat_contract";

export function App() {
  const [groups, setGroups] = useState<GroupView[]>([]);
  const [slug, setSlug] = useState("general");
  const [name, setName] = useState("");
  const [body, setBody] = useState("");
  const [log, setLog] = useState<string[]>([]);
  const [socket, setSocket] = useState<WebSocket | null>(null);
  const [error, setError] = useState("");

  useEffect(() => {
    loadGroups().then(setGroups).catch((err: unknown) => setError(failureText(err)));
  }, []);

  function join(event: SubmitEvent) {
    event.preventDefault();
    let text: string;
    try {
      text = encodeJoin(name);
    } catch (err) {
      setError(failureText(err));
      return;
    }
    const next = new WebSocket(`ws://127.0.0.1:3103/ws/groups/${slug}`);
    next.binaryType = "arraybuffer";
    next.onmessage = (message) => {
      const data = message.data instanceof ArrayBuffer ? message.data : String(message.data);
      setLog((lines) => [...lines, readFrame(data)]);
    };
    next.onopen = () => next.send(text);
    setSocket(next);
    setError("");
  }

  function send(event: SubmitEvent) {
    event.preventDefault();
    try {
      socket?.send(encodeSend(body));
      setBody("");
      setError("");
    } catch (err) {
      setError(failureText(err));
    }
  }

  return (
    <main>
      <h1>Group chat</h1>
      {error ? <p>{error}</p> : null}
      <ul>
        {groups.map((group) => (
          <li key={group.slug}>{group.title}</li>
        ))}
      </ul>
      <form onSubmit={join}>
        <input value={slug} onChange={(event) => setSlug(event.target.value)} />
        <input value={name} onChange={(event) => setName(event.target.value)} placeholder="name" />
        <button>Join</button>
      </form>
      <form onSubmit={send}>
        <input value={body} onChange={(event) => setBody(event.target.value)} placeholder="message" />
        <button>Send</button>
      </form>
      <pre>{log.join("\n")}</pre>
    </main>
  );
}
