import type { WebSocket } from "ws";
import type { Chat } from "../chat.js";
import { send } from "../chat.js";
import { contract, FORMAT, formatBindError } from "../contract.js";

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
    send(socket, { tag: "Error", id: clientId, reason: formatBindError(error) });
    return;
  }
  const info = chat.db
    .prepare("INSERT INTO messages (from_peer, to_peer, body) VALUES (?, ?, ?)")
    .run(from, toPeer, cleanBody);
  const id = BigInt(info.lastInsertRowid);
  send(socket, { tag: "MessageAck", id: clientId, messageId: id });
  const eventBytes = contract.encodePeerEventHost(
    { tag: "MessageReceived", id, fromPeer: from, body: cleanBody },
    FORMAT,
  );
  chat.peers.get(toPeer)?.send(Buffer.from(eventBytes).toString("utf8"));
}
