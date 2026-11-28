import { WireBindError } from "./generated/bookmarks_contract.js";

export function failureText(error: unknown): string {
  if (WireBindError.Invalid.instanceOf(error)) {
    return `${error.inner.code}: ${error.inner.reason}`;
  }
  if (WireBindError.Codec.instanceOf(error)) {
    return `CODEC: ${error.inner.reason}`;
  }
  if (WireBindError.FrameTooLarge.instanceOf(error)) {
    return `FRAME_TOO_LARGE: ${error.inner.reason}`;
  }
  return error instanceof Error ? error.message : String(error);
}
