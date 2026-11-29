import { PactumBindError } from "./generated/todos_contract";

export function failureText(error: unknown): string {
  if (PactumBindError.Invalid.instanceOf(error)) {
    return `${error.inner.code}: ${error.inner.reason}`;
  }
  if (PactumBindError.Host.instanceOf(error)) {
    return `${error.inner.code}: ${error.inner.reason}`;
  }
  if (PactumBindError.Codec.instanceOf(error)) {
    return `CODEC: ${error.inner.reason}`;
  }
  if (PactumBindError.FrameTooLarge.instanceOf(error)) {
    return `FRAME_TOO_LARGE: ${error.inner.reason}`;
  }
  return error instanceof Error ? error.message : String(error);
}
