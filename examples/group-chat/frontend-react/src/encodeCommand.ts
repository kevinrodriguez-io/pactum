import { HostFormat, encodeGroupCommandHost } from "./generated/group_chat_contract";

const utf8Decoder = new TextDecoder();

export function encodeJoin(name: string): string {
  return utf8Decoder.decode(
    encodeGroupCommandHost({ tag: "JoinGroup", name }, HostFormat.Json),
  );
}

export function encodeSend(body: string): string {
  return utf8Decoder.decode(
    encodeGroupCommandHost({ tag: "SendGroupMessage", body }, HostFormat.Json),
  );
}
