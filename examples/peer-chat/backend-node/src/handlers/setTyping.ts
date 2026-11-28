import type { WebSocket } from "ws";
import type { Chat } from "../chat.js";
import { send } from "../chat.js";
import { contract } from "../contract.js";

export function setTyping(chat: Chat, socket: WebSocket, from: string, toPeer: string, typing: boolean) {
  send(socket, { frame: "ok", id: "typing" });
  const eventBytes = contract.encodePeerEvent(
    { type: "peerTyping", fromPeer: from, typing },
    "json",
  );
  chat.peers.get(toPeer)?.send(Buffer.from(eventBytes).toString("utf8"));
}
