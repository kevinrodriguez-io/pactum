import type { WebSocket } from "ws";
import type { Chat } from "../chat.js";
import { send } from "../chat.js";

export function identify(chat: Chat, socket: WebSocket, handle: string) {
  chat.peers.set(handle, socket);
  send(socket, { frame: "session", id: "identify", handle });
}
