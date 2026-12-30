import {
  HostFormat,
  decodeGroupServerFrameHost,
  type GroupServerFrame,
} from "./generated/group_chat_contract";

const utf8Encoder = new TextEncoder();
const utf8Decoder = new TextDecoder();

function formatFrame(frame: GroupServerFrame): string {
  switch (frame.tag) {
    case "Joined":
      return `joined as ${frame.member}`;
    case "Ack":
      return `ack #${frame.messageId}`;
    case "Ok":
      return `ok (${frame.id})`;
    case "Error":
      return `error: ${frame.reason}`;
    case "Event": {
      const ev = frame.event;
      switch (ev.tag) {
        case "MemberJoined":
          return `* ${ev.name} joined`;
        case "MessagePosted":
          return `#${ev.id} ${ev.name}: ${ev.body}`;
        case "MessagePinChanged":
          return `* message #${ev.id} ${ev.pinned ? "pinned" : "unpinned"}`;
        case "MemberLeft":
          return `* ${ev.name} left`;
      }
    }
  }
}

export function readFrame(data: string | ArrayBuffer): string {
  const bytes = data instanceof ArrayBuffer ? new Uint8Array(data) : utf8Encoder.encode(data);
  try {
    return formatFrame(decodeGroupServerFrameHost(bytes, HostFormat.Json));
  } catch {
    return data instanceof ArrayBuffer ? utf8Decoder.decode(data) : data;
  }
}
