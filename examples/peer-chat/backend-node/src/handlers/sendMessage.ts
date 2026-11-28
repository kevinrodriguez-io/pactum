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
  let cleanBody: string;
  try {
    cleanBody = contract.validateDirectMessage(from, toPeer, body);
  } catch (error) {
    send(socket, { frame: "error", id: clientId, reason: String(error) });
    return;
  }
  const info = chat.db
    .prepare("INSERT INTO messages (from_peer, to_peer, body) VALUES (?, ?, ?)")
    .run(from, toPeer, cleanBody);
  const id = Number(info.lastInsertRowid);
  send(socket, { frame: "messageAck", id: clientId, messageId: id });
  const eventBytes = contract.encodePeerEvent(
    { type: "messageReceived", id, fromPeer: from, body: cleanBody },
    "json",
  );
  chat.peers.get(toPeer)?.send(Buffer.from(eventBytes).toString("utf8"));
}
