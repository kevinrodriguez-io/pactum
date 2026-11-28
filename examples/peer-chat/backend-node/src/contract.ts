import { createRequire } from "node:module";
import type { PeerCommand } from "./commands.js";

const require = createRequire(import.meta.url);

export interface PeerContract {
  contractOpenapiJson(): string;
  contractOperations(): unknown[];
  peerCommandCatalog(): unknown[];
  decodePeerCommand(bytes: Uint8Array, wireFormat: string): PeerCommand;
  encodePeerEvent(event: unknown, wireFormat: string): Uint8Array;
  encodePeerServerFrame(frame: unknown, wireFormat: string): Uint8Array;
}

export const contract = require("../../bindings-node/index.js") as PeerContract;
