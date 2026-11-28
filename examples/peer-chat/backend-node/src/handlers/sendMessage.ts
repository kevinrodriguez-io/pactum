import type { WebSocket } from "ws";
import type { Chat } from "../chat.js";
import { send } from "../chat.js";
import { contract } from "../contract.js";

export function sendMessage(
  chat: Chat,
  socket: WebSocket,
  from: string,
  toPeer: string,
  body: string,
  clientId: string,
) {
  const info = chat.db
    .prepare("INSERT INTO messages (from_peer, to_peer, body) VALUES (?, ?, ?)")
    .run(from, toPeer, body);
  const id = Number(info.lastInsertRowid);
  send(socket, { frame: "messageAck", id: clientId, messageId: id });
  const eventBytes = contract.encodePeerEvent(
    { type: "messageReceived", id, fromPeer: from, body },
    "json",
  );
  chat.peers.get(toPeer)?.send(Buffer.from(eventBytes).toString("utf8"));
}
