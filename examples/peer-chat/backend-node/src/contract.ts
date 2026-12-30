import * as contract from "../generated/peer_chat_contract_node.js";

export { contract };
export const FORMAT = contract.HostFormat.Json;

export type {
  ChatMessage,
  PeerCommand,
  PeerEvent,
  PeerServerFrame,
} from "../generated/peer_chat_contract_node.js";

export function formatBindError(error: unknown): string {
  if (error instanceof contract.PactumBindErrorException) {
    const value = error.value;
    if (value.tag === "Invalid" || value.tag === "Host") {
      return `${value.code}: ${value.reason}`;
    }
    return value.reason;
  }
  return String(error);
}
