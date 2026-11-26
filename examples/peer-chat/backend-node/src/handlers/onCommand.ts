import type { RawData, WebSocket } from "ws";
import type { Chat } from "../chat.js";
import { send } from "../chat.js";
import { contract } from "../contract.js";
import { parseCommand } from "../commands.js";
import { identify } from "./identify.js";
import { loadHistory } from "./loadHistory.js";
import { sendMessage } from "./sendMessage.js";
import { setTyping } from "./setTyping.js";

function payload(data: RawData): Buffer {
  if (Array.isArray(data)) return Buffer.concat(data);
  if (Buffer.isBuffer(data)) return data;
  return Buffer.from(data);
}

export function onCommand(chat: Chat, socket: WebSocket, handle: string, data: RawData): string {
  let command;
  try {
    command = parseCommand(contract.decodePeerCommand(payload(data), "json"));
  } catch (error) {
    send(socket, { frame: "error", id: "decode", reason: String(error) });
    return handle;
  }
  if (command.command === "identify") {
    identify(chat, socket, command.handle);
    return command.handle;
  }
  if (!handle) {
    send(socket, { frame: "error", id: "auth", reason: "identify first" });
    return handle;
  }
  if (command.command === "sendMessage") {
    sendMessage(chat, socket, handle, command.toPeer, command.body, command.clientId);
    return handle;
  }
  if (command.command === "setTyping") {
    setTyping(chat, socket, handle, command.toPeer, command.typing);
    return handle;
  }
  if (command.command === "loadHistory") {
    loadHistory(chat, socket, handle, command.withPeer, command.limit);
    return handle;
  }
  send(socket, { frame: "ok", id: command.command });
  return handle;
}
