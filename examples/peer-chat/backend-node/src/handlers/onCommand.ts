import type { RawData, WebSocket } from "ws";
import type { Chat } from "../chat.js";
import { send } from "../chat.js";
import { contract, FORMAT, formatBindError, type PeerCommand } from "../contract.js";
import { identify } from "./identify.js";
import { loadHistory } from "./loadHistory.js";
import { sendMessage } from "./sendMessage.js";
import { setTyping } from "./setTyping.js";

function payload(data: RawData): Uint8Array {
  if (Array.isArray(data)) return Buffer.concat(data);
  if (Buffer.isBuffer(data)) return data;
  return new Uint8Array(data);
}

export function onCommand(chat: Chat, socket: WebSocket, handle: string, data: RawData): string {
  let command: PeerCommand;
  try {
    command = contract.decodePeerCommandHost(payload(data), FORMAT);
  } catch (error) {
    send(socket, { tag: "Error", id: "decode", reason: formatBindError(error) });
    return handle;
  }
  if (command.tag === "Identify") {
    identify(chat, socket, command.handle);
    return command.handle;
  }
  if (!handle) {
    send(socket, { tag: "Error", id: "auth", reason: "identify first" });
    return handle;
  }
  if (command.tag === "SendMessage") {
    sendMessage(chat, socket, handle, command.toPeer, command.body, command.clientId);
    return handle;
  }
  if (command.tag === "SetTyping") {
    setTyping(chat, socket, handle, command.toPeer, command.typing);
    return handle;
  }
  if (command.tag === "LoadHistory") {
    loadHistory(chat, socket, handle, command.withPeer, command.limit);
    return handle;
  }
  send(socket, { tag: "Ok", id: command.tag });
  return handle;
}
