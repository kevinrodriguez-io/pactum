import { GroupCommand, HostFormat, encodeGroupCommandHost } from "./generated/group_chat_contract";

export function encodeJoin(name: string): string {
  return new TextDecoder().decode(encodeGroupCommandHost(GroupCommand.JoinGroup.new({ name }), HostFormat.Json));
}

export function encodeSend(body: string): string {
  return new TextDecoder().decode(
    encodeGroupCommandHost(GroupCommand.SendGroupMessage.new({ body }), HostFormat.Json),
  );
}
