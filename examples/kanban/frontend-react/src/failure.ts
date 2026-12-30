import { PactumBindErrorException } from "./generated/kanban_contract.js";

export function failureText(error: unknown): string {
  if (error instanceof PactumBindErrorException) {
    const value = error.value;
    if (value.tag === "Invalid") {
      const details = value.issues
        .map((v) => `${v.field}: ${v.reason} (${v.code})`)
        .join(", ");
      return details
        ? `${value.code}: ${value.reason} [${details}]`
        : `${value.code}: ${value.reason}`;
    }
    if (value.tag === "Host") {
      return `${value.code}: ${value.reason}`;
    }
    return value.reason;
  }
  return error instanceof Error ? error.message : String(error);
}
