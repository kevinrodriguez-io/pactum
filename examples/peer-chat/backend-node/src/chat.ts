import type { DatabaseSync } from "node:sqlite";
import type { WebSocket } from "ws";
import { contract } from "./contract.js";

export type Chat = {
  db: DatabaseSync;
  peers: Map<string, WebSocket>;
};

export function send(socket: WebSocket, frame: unknown) {
  const bytes = contract.encodePeerServerFrame(frame, "json");
  socket.send(Buffer.from(bytes).toString("utf8"));
}
