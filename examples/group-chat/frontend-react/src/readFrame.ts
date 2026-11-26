import { HostFormat, decodeGroupServerFrameHost } from "./generated/group_chat_contract";

export function readFrame(data: string | ArrayBuffer): string {
  const bytes = data instanceof ArrayBuffer ? data : new TextEncoder().encode(data).buffer;
  try {
    return JSON.stringify(decodeGroupServerFrameHost(bytes, HostFormat.Json));
  } catch {
    return data instanceof ArrayBuffer ? new TextDecoder().decode(data) : data;
  }
}
