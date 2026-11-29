import type { PeerCommand } from "./contract.generated.js";

export type {
  ChatMessage,
  PeerCommand,
  PeerCommandName,
  PeerCommandReplyMap,
  PeerEvent,
  PeerEventType,
  PeerServerFrame,
} from "./contract.generated.js";

export function parseCommand(value: unknown): PeerCommand {
  if (!value || typeof value !== "object" || !("command" in value)) {
    throw new Error("command is required");
  }
  return value as PeerCommand;
}
