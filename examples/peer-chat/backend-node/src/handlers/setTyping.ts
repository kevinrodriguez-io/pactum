import type { WebSocket } from "ws";
import type { Chat } from "../chat.js";
import { send } from "../chat.js";

export function setTyping(chat: Chat, socket: WebSocket, from: string, toPeer: string, typing: boolean) {
  send(socket, { frame: "ok", id: "typing" });
  chat.peers.get(toPeer)?.send(
    JSON.stringify({ type: "peerTyping", fromPeer: from, typing }),
  );
}
