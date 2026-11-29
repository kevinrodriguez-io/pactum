import { createRequire } from "node:module";
import type { PeerCommand, PeerEvent, PeerServerFrame } from "./contract.generated.js";

const require = createRequire(import.meta.url);

export interface PeerContract {
  contractOpenapiJson(): string;
  contractOperations(): unknown[];
  peerCommandCatalog(): unknown[];
  decodePeerCommand(bytes: Uint8Array, wireFormat: string): PeerCommand;
  encodePeerEvent(event: PeerEvent, wireFormat: string): Uint8Array;
  encodePeerServerFrame(frame: PeerServerFrame, wireFormat: string): Uint8Array;
  extractMentions(body: string): string[];
  validateDirectMessage(fromPeer: string, toPeer: string, body: string): string;
}

export const contract = require("../../bindings-node/index.js") as PeerContract;
