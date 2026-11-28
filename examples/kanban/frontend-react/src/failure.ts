import { PactumBindError } from "./generated/kanban_contract.js";

export function failureText(error: unknown): string {
  if (error instanceof PactumBindError.Invalid) {
    const details = error.inner.issues
      .map((v) => `${v.field}: ${v.reason} (${v.code})`)
      .join(", ");
    return details
      ? `${error.inner.code}: ${error.inner.reason} [${details}]`
      : `${error.inner.code}: ${error.inner.reason}`;
  }
  return error instanceof Error ? error.message : String(error);
}
