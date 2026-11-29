import type { WebSocket } from "ws";
import type { Chat } from "../chat.js";
import { send } from "../chat.js";
import type { ChatMessage } from "../contract.generated.js";

export function loadHistory(chat: Chat, socket: WebSocket, handle: string, withPeer: string, limit: number) {
  const messages = chat.db
    .prepare(
      `SELECT id, from_peer, body FROM messages
       WHERE (from_peer = ? AND to_peer = ?) OR (from_peer = ? AND to_peer = ?)
       ORDER BY id DESC LIMIT ?`,
    )
    .all(handle, withPeer, withPeer, handle, limit) as ChatMessage[];
  send(socket, { frame: "history", id: "history", messages: messages.reverse() });
}
