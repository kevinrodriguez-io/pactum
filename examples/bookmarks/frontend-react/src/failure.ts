import { WireBindError } from "./generated/bookmarks_contract.js";

export function failureText(error: unknown): string {
  if (WireBindError.instanceOf(error)) return error.message;
  return String(error);
}
