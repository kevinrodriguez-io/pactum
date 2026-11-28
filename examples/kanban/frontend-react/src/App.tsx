import { type FormEvent, useEffect, useRef, useState } from "react";
import { createCard, deleteCard, listCards } from "./api.js";
import { connectBoard, sendAssignCard, sendMoveCard } from "./boardSocket.js";
import { failureText } from "./failure.js";
import {
  BoardEvent,
  BoardServerFrame,
  type CardView,
  allowedNextColumns,
  validateCardDraft,
  wipRemaining,
} from "./generated/kanban_contract.js";

const COLUMNS = ["todo", "doing", "done"] as const;

export function App() {
  const [cards, setCards] = useState<CardView[]>([]);
  const [title, setTitle] = useState("");
  const [column, setColumn] = useState<string>("todo");
  const [assignee, setAssignee] = useState("");
  const [assignInputs, setAssignInputs] = useState<Record<string, string>>({});
  const [connected, setConnected] = useState(false);
  const [notifications, setNotifications] = useState<string[]>([]);
  const [error, setError] = useState("");
  const socketRef = useRef<WebSocket | null>(null);

  useEffect(() => {
    listCards()
      .then(setCards)
      .catch((err: unknown) => setError(failureText(err)));

    const ws = connectBoard(
      (frame) => {
        if (BoardServerFrame.Error.instanceOf(frame)) {
          setError(`${frame.inner.code}: ${frame.inner.reason}`);
          return;
        }
        if (BoardServerFrame.Event.instanceOf(frame)) {
          const ev = frame.inner.event;
          if (BoardEvent.CardCreated.instanceOf(ev)) {
            const added = ev.inner.card;
            setCards((prev) =>
              prev.some((c) => c.id === added.id) ? prev : [...prev, added],
            );
            setNotifications((log) => [
              `[WS] Created #${added.id} "${added.title}" (${added.column})`,
              ...log,
            ]);
          } else if (BoardEvent.CardUpdated.instanceOf(ev)) {
            const updated = ev.inner.card;
            setCards((prev) => prev.map((c) => (c.id === updated.id ? updated : c)));
            setNotifications((log) => [
              `[WS] Updated #${updated.id} -> ${updated.column} (${updated.assignee ?? "unassigned"})`,
              ...log,
            ]);
          } else if (BoardEvent.CardDeleted.instanceOf(ev)) {
            const deletedId = ev.inner.id;
            setCards((prev) => prev.filter((c) => c.id !== deletedId));
            setNotifications((log) => [`[WS] Deleted #${deletedId}`, ...log]);
          }
        }
      },
      setConnected,
      setError,
    );
    socketRef.current = ws;
    return () => ws.close();
  }, []);

  async function handleCreate(event: FormEvent) {
    event.preventDefault();
    try {
      const validated = validateCardDraft(
        title,
        column,
        assignee.trim() ? assignee : undefined,
        doingCount,
      );
      const created = await createCard(validated);
      setCards((prev) =>
        prev.some((c) => c.id === created.id) ? prev : [...prev, created],
      );
      setTitle("");
      setAssignee("");
      setError("");
    } catch (err) {
      setError(failureText(err));
    }
  }

  const doingCount = cards.filter((card) => card.column === "doing").length;
  const wipLeft = wipRemaining(doingCount);
  let draftHint = "";
  if (title.trim() || assignee.trim() || column === "doing") {
    try {
      validateCardDraft(title, column, assignee.trim() ? assignee : undefined, doingCount);
    } catch (err) {
      draftHint = failureText(err);
    }
  }

  async function handleDelete(id: bigint) {
    try {
      await deleteCard(id);
      setCards((prev) => prev.filter((c) => c.id !== id));
      setError("");
    } catch (err) {
      setError(failureText(err));
    }
  }

  function handleMove(id: bigint, targetColumn: string) {
    try {
      sendMoveCard(socketRef.current, id, targetColumn);
      setError("");
    } catch (err) {
      setError(failureText(err));
    }
  }

  function handleAssign(id: bigint) {
    const raw = assignInputs[id.toString()] ?? "";
    try {
      sendAssignCard(socketRef.current, id, raw.trim() ? raw : undefined);
      setError("");
    } catch (err) {
      setError(failureText(err));
    }
  }

  return (
    <main style={{ fontFamily: "system-ui, sans-serif", maxWidth: 960, margin: "2rem auto", padding: "0 1rem" }}>
      <h1>Kanban Board ({connected ? "WS live" : "WS offline"})</h1>
      <p style={{ color: wipLeft === 0 ? "crimson" : "#555", fontSize: "0.9rem" }}>
        Doing WIP remaining: {wipLeft}
      </p>
      {error ? <p style={{ color: "crimson" }}>{error}</p> : null}
      {draftHint ? <p style={{ color: "#b45309", fontSize: "0.85rem" }}>Rule check: {draftHint}</p> : null}

      <form onSubmit={handleCreate} style={{ display: "flex", gap: "0.5rem", marginBottom: "1.5rem" }}>
        <input
          value={title}
          onChange={(e) => setTitle(e.target.value)}
          placeholder="Card title"
          style={{ flex: 1 }}
        />
        <select value={column} onChange={(e) => setColumn(e.target.value)}>
          {COLUMNS.map((col) => (
            <option key={col} value={col}>
              {col}
            </option>
          ))}
        </select>
        <input
          value={assignee}
          onChange={(e) => setAssignee(e.target.value)}
          placeholder="assignee (optional)"
        />
        <button type="submit">Add Card (HTTP)</button>
      </form>

      <section style={{ display: "grid", gridTemplateColumns: "repeat(3, 1fr)", gap: "1rem" }}>
        {COLUMNS.map((col) => (
          <div key={col} style={{ border: "1px solid #ccc", borderRadius: 8, padding: "0.75rem" }}>
            <h2 style={{ textTransform: "uppercase", fontSize: "0.95rem" }}>{col}</h2>
            {cards
              .filter((card) => card.column === col)
              .map((card) => (
                <article
                  key={card.id.toString()}
                  style={{ border: "1px solid #ddd", borderRadius: 6, padding: "0.6rem", marginBottom: "0.6rem" }}
                >
                  <strong>#{card.id.toString()}</strong> {card.title}
                  <div style={{ fontSize: "0.85rem", color: "#555", margin: "0.3rem 0" }}>
                    Assignee: {card.assignee ?? "unassigned"}
                  </div>
                  <div style={{ display: "flex", gap: "0.25rem", flexWrap: "wrap", marginBottom: "0.4rem" }}>
                    {allowedNextColumns(card.column, card.assignee, doingCount).map((target) => (
                      <button key={target} type="button" onClick={() => handleMove(card.id, target)}>
                        Move -&gt; {target}
                      </button>
                    ))}
                    <button type="button" onClick={() => handleDelete(card.id)}>
                      Delete
                    </button>
                  </div>
                  <div style={{ display: "flex", gap: "0.25rem" }}>
                    <input
                      value={assignInputs[card.id.toString()] ?? ""}
                      onChange={(e) =>
                        setAssignInputs((prev) => ({
                          ...prev,
                          [card.id.toString()]: e.target.value,
                        }))
                      }
                      placeholder="handle"
                      style={{ flex: 1, minWidth: 0 }}
                    />
                    <button type="button" onClick={() => handleAssign(card.id)}>
                      Assign
                    </button>
                  </div>
                </article>
              ))}
          </div>
        ))}
      </section>

      <h3 style={{ marginTop: "1.5rem" }}>Live WebSocket Notifications</h3>
      <pre style={{ background: "#f6f6f6", padding: "0.75rem", minHeight: 80 }}>
        {notifications.join("\n")}
      </pre>
    </main>
  );
}
