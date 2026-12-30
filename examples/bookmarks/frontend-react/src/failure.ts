import { PactumBindErrorException } from "./generated/bookmarks_contract.js";

export function failureText(error: unknown): string {
  if (error instanceof PactumBindErrorException) {
    const value = error.value;
    switch (value.tag) {
      case "Invalid":
      case "Host":
        return `${value.code}: ${value.reason}`;
      case "Codec":
        return `CODEC: ${value.reason}`;
      case "FrameTooLarge":
        return `FRAME_TOO_LARGE: ${value.reason}`;
    }
  }
  return error instanceof Error ? error.message : String(error);
}
