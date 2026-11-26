import { WireBindError } from "./generated/todos_contract";

export function failureText(error: unknown): string {
  if (WireBindError.instanceOf(error)) return error.message;
  return String(error);
}
