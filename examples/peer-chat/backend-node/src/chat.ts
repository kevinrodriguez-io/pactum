import type { DatabaseSync } from "node:sqlite";
import type { WebSocket } from "ws";
import { contract, FORMAT, type PeerServerFrame } from "./contract.js";

export type Chat = {
  db: DatabaseSync;
  peers: Map<string, WebSocket>;
};

export function send(socket: WebSocket, frame: PeerServerFrame) {
  const bytes = contract.encodePeerServerFrameHost(frame, FORMAT);
  socket.send(Buffer.from(bytes).toString("utf8"));
}
