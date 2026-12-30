import type { WebSocket } from "ws";
import type { Chat } from "../chat.js";
import { send } from "../chat.js";
import { contract, FORMAT } from "../contract.js";

export function setTyping(chat: Chat, socket: WebSocket, from: string, toPeer: string, typing: boolean) {
  send(socket, { tag: "Ok", id: "typing" });
  const eventBytes = contract.encodePeerEventHost(
    { tag: "PeerTyping", fromPeer: from, typing },
    FORMAT,
  );
  chat.peers.get(toPeer)?.send(Buffer.from(eventBytes).toString("utf8"));
}
