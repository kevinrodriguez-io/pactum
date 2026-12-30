import type { WebSocket } from "ws";
import type { Chat } from "../chat.js";
import { send } from "../chat.js";
import type { ChatMessage } from "../contract.js";

interface MessageRow {
  id: number | bigint;
  from_peer: string;
  body: string;
}

export function loadHistory(chat: Chat, socket: WebSocket, handle: string, withPeer: string, limit: number) {
  const rows = chat.db
    .prepare(
      `SELECT id, from_peer, body FROM messages
       WHERE (from_peer = ? AND to_peer = ?) OR (from_peer = ? AND to_peer = ?)
       ORDER BY id DESC LIMIT ?`,
    )
    .all(handle, withPeer, withPeer, handle, limit) as unknown as MessageRow[];
  const messages: ChatMessage[] = rows.reverse().map((row) => ({
    id: BigInt(row.id),
    fromPeer: row.from_peer,
    body: row.body,
  }));
  send(socket, { tag: "History", id: "history", messages });
}
