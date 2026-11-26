import { createRequire } from "node:module";

const require = createRequire(import.meta.url);

export interface PeerContract {
  peerCommandCatalog(): string;
  decodePeerCommand(bytes: Uint8Array, wireFormat: string): string;
  encodePeerEvent(json: string, wireFormat: string): Uint8Array;
  encodePeerServerFrame(json: string, wireFormat: string): Uint8Array;
}

export const contract = require("../../bindings-node/index.js") as PeerContract;
