export type PeerCommand =
  | { command: "identify"; handle: string }
  | { command: "sendMessage"; toPeer: string; body: string; clientId: string }
  | { command: "reactMessage"; messageId: number; emoji: string }
  | { command: "setTyping"; toPeer: string; typing: boolean }
  | { command: "loadHistory"; withPeer: string; limit: number };

export function parseCommand(raw: string): PeerCommand {
  const value: unknown = JSON.parse(raw);
  if (!value || typeof value !== "object" || !("command" in value)) {
    throw new Error("command is required");
  }
  return value as PeerCommand;
}
