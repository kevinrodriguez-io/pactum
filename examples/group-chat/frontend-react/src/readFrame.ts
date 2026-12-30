import { HostFormat, decodeGroupServerFrameHost } from "./generated/group_chat_contract";

export function readFrame(data: string | ArrayBuffer): string {
  const bytes = data instanceof ArrayBuffer ? new Uint8Array(data) : new TextEncoder().encode(data);
  try {
    return JSON.stringify(decodeGroupServerFrameHost(bytes, HostFormat.Json), (_key, value) =>
      typeof value === "bigint" ? value.toString() : value,
    );
  } catch {
    return data instanceof ArrayBuffer ? new TextDecoder().decode(data) : data;
  }
}
