import type { DatabaseSync } from "node:sqlite";
import type { WebSocket } from "ws";

export type Chat = {
  db: DatabaseSync;
  peers: Map<string, WebSocket>;
};

export function send(socket: WebSocket, frame: unknown) {
  socket.send(JSON.stringify(frame));
}
