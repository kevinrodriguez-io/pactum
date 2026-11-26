import { WireBindError } from "./generated/group_chat_contract";

export function failureText(error: unknown): string {
  if (WireBindError.instanceOf(error)) return error.message;
  return String(error);
}
