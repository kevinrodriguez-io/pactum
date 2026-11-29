import type { DatabaseSync } from "node:sqlite";
import type { WebSocket } from "ws";
import { contract } from "./contract.js";
import type { PeerServerFrame } from "./contract.generated.js";

export type Chat = {
  db: DatabaseSync;
  peers: Map<string, WebSocket>;
};

export function send(socket: WebSocket, frame: PeerServerFrame) {
  const bytes = contract.encodePeerServerFrame(frame, "json");
  socket.send(Buffer.from(bytes).toString("utf8"));
}
