import {
  BoardCommand,
  BoardServerFrame,
  HostFormat,
  decodeBoardServerFrameHost,
  encodeBoardCommandHost,
} from "./generated/kanban_contract.js";

const WS_URL = "ws://127.0.0.1:3106/ws/board";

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
        ? msg.data
        : new TextEncoder().encode(String(msg.data)).buffer;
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
    BoardCommand.MoveCard.new({ id, column }),
    HostFormat.Json,
  );
  ws?.send(new TextDecoder().decode(bytes));
}

export function sendAssignCard(
  ws: WebSocket | null,
  id: bigint,
  assignee: string | undefined,
): void {
  const bytes = encodeBoardCommandHost(
    BoardCommand.AssignCard.new({ id, assignee }),
    HostFormat.Json,
  );
  ws?.send(new TextDecoder().decode(bytes));
}
