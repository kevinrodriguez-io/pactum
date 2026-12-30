import type { DatabaseSync } from "node:sqlite";
import type { WebSocket } from "ws";
import { contract, FORMAT, type PeerServerFrame } from "./contract.js";

const utf8Decoder = new TextDecoder();

export type Chat = {
  db: DatabaseSync;
  peers: Map<string, WebSocket>;
};

export function decodeUtf8(bytes: Uint8Array): string {
  return utf8Decoder.decode(bytes);
}

export function send(socket: WebSocket, frame: PeerServerFrame) {
  const bytes = contract.encodePeerServerFrameHost(frame, FORMAT);
  socket.send(decodeUtf8(bytes));
}
