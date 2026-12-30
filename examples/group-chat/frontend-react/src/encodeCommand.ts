import { HostFormat, encodeGroupCommandHost } from "./generated/group_chat_contract";

export function encodeJoin(name: string): string {
  return new TextDecoder().decode(
    encodeGroupCommandHost({ tag: "JoinGroup", name }, HostFormat.Json),
  );
}

export function encodeSend(body: string): string {
  return new TextDecoder().decode(
    encodeGroupCommandHost({ tag: "SendGroupMessage", body }, HostFormat.Json),
  );
}
