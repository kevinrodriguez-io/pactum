import {
  HostFormat,
  decodeBoardServerFrameHost,
  encodeBoardCommandHost,
  type BoardServerFrame,
} from "./generated/kanban_contract.js";

const WS_URL = "ws://127.0.0.1:3106/ws/board";
const utf8Encoder = new TextEncoder();
const utf8Decoder = new TextDecoder();

export function connectBoard(
  onFrame: (frame: BoardServerFrame) => void,
  onStatus: (connected: boolean) => void,
  onError: (message: string) => void,
): WebSocket {
  const ws = new WebSocket(WS_URL);
  ws.binaryType = "arraybuffer";
  ws.onopen = () => onStatus(true);
  ws.onclose = () => onStatus(false);
  ws.onerror = () => onError("WebSocket connection error");
  ws.onmessage = (msg) => {
    const bytes =
      msg.data instanceof ArrayBuffer
        ? new Uint8Array(msg.data)
        : utf8Encoder.encode(String(msg.data));
    try {
      onFrame(decodeBoardServerFrameHost(bytes, HostFormat.Json));
    } catch (err) {
      onError(String(err));
    }
  };
  return ws;
}

export function sendMoveCard(ws: WebSocket | null, id: bigint, column: string): void {
  const bytes = encodeBoardCommandHost(
    { tag: "MoveCard", id, column },
    HostFormat.Json,
  );
  ws?.send(utf8Decoder.decode(bytes));
}

export function sendAssignCard(
  ws: WebSocket | null,
  id: bigint,
  assignee: string | null,
): void {
  const bytes = encodeBoardCommandHost(
    { tag: "AssignCard", id, assignee },
    HostFormat.Json,
  );
  ws?.send(utf8Decoder.decode(bytes));
}
