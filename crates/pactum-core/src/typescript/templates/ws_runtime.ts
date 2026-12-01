export type PactumClientEnvelope<C> = {
  id: string;
  command: C;
};

export type PactumServerEnvelope<R, E> =
  | { frame: "reply"; id: string; reply: R }
  | { frame: "event"; event: E }
  | {
      frame: "error";
      id?: string | null | undefined;
      code: string;
      reason: string;
      issues?: PactumFieldIssue[] | undefined;
    };

export class PactumWsError extends Error {
  readonly code: string;
  readonly reason: string;
  readonly issues: PactumFieldIssue[];
  readonly id: string | null;

  constructor(code: string, reason: string, issues: PactumFieldIssue[] = [], id: string | null = null) {
    super(`${code}: ${reason}`);
    this.name = "PactumWsError";
    this.code = code;
    this.reason = reason;
    this.issues = issues;
    this.id = id;
    Object.setPrototypeOf(this, new.target.prototype);
  }
}

export type PactumWsWirePayload = string | ArrayBuffer | Uint8Array;

export type PactumWsSocketLike = {
  readonly readyState?: number | undefined;
  send(data: string | ArrayBuffer | ArrayBufferView): void;
  close(code?: number, reason?: string): void;
  addEventListener(type: "open", listener: (event: unknown) => void): void;
  addEventListener(type: "message", listener: (event: unknown) => void): void;
  addEventListener(type: "error", listener: (event: unknown) => void): void;
  addEventListener(type: "close", listener: (event: unknown) => void): void;
  removeEventListener(type: "open", listener: (event: unknown) => void): void;
  removeEventListener(type: "message", listener: (event: unknown) => void): void;
  removeEventListener(type: "error", listener: (event: unknown) => void): void;
  removeEventListener(type: "close", listener: (event: unknown) => void): void;
};

export type PactumWsSendOptions = {
  timeoutMs?: number | undefined;
  signal?: AbortSignal | undefined;
  id?: string | undefined;
};

export type PactumWsTransport<SendOptions = PactumWsSendOptions> = {
  send(frame: PactumClientEnvelope<unknown>, options?: SendOptions): void | Promise<void>;
  onFrame(listener: (frame: PactumServerEnvelope<unknown, unknown>) => void): () => void;
  onClose?(listener: (reason?: unknown) => void): () => void;
  onError?(listener: (error: unknown) => void): () => void;
  close?(code?: number, reason?: string): void | Promise<void>;
};

export type PactumWebSocketOptions = (
  | {
      url: string;
      protocols?: string | string[] | undefined;
      WebSocket?: (new (url: string, protocols?: string | string[]) => PactumWsSocketLike) | undefined;
      socket?: undefined;
    }
  | {
      socket: PactumWsSocketLike;
      url?: undefined;
      protocols?: undefined;
      WebSocket?: undefined;
    }
) & {
  encode?: ((frame: PactumClientEnvelope<unknown>) => PactumWsWirePayload) | undefined;
  decode?:
    | ((data: unknown) => PactumServerEnvelope<unknown, unknown> | null | Promise<PactumServerEnvelope<unknown, unknown> | null>)
    | undefined;
};

export type PactumWsClientOptions<SendOptions extends PactumWsSendOptions = PactumWsSendOptions> =
  | {
      transport: PactumWsTransport<SendOptions>;
      defaultTimeoutMs?: number | undefined;
      makeId?: (() => string) | undefined;
    }
  | (PactumWsSendOptions extends SendOptions
      ? PactumWebSocketOptions & {
          defaultTimeoutMs?: number | undefined;
          makeId?: (() => string) | undefined;
        }
      : never);

function parseDefaultWsJson(text: string): PactumServerEnvelope<unknown, unknown> | null {
  if (!text) return null;
  const parsed: unknown = JSON.parse(text);
  if (parsed === null || typeof parsed !== "object") return null;
  const obj = parsed as Record<string, unknown>;
  if (obj.frame === "reply" && typeof obj.id === "string" && "reply" in obj) {
    return parsed as PactumServerEnvelope<unknown, unknown>;
  }
  if (obj.frame === "event" && "event" in obj) {
    return parsed as PactumServerEnvelope<unknown, unknown>;
  }
  if (obj.frame === "error" && typeof obj.code === "string" && typeof obj.reason === "string") {
    return parsed as PactumServerEnvelope<unknown, unknown>;
  }
  return null;
}

function decodeDefaultWsFrame(
  data: unknown,
): PactumServerEnvelope<unknown, unknown> | null | Promise<PactumServerEnvelope<unknown, unknown> | null> {
  if (typeof data === "string") {
    return parseDefaultWsJson(data);
  }
  if (data instanceof ArrayBuffer) {
    return parseDefaultWsJson(new TextDecoder().decode(new Uint8Array(data)));
  }
  if (ArrayBuffer.isView(data)) {
    return parseDefaultWsJson(
      new TextDecoder().decode(new Uint8Array(data.buffer, data.byteOffset, data.byteLength)),
    );
  }
  if (data !== null && typeof data === "object" && typeof (data as { text?: unknown }).text === "function") {
    return (data as { text(): Promise<string> }).text().then(parseDefaultWsJson);
  }
  return null;
}

export function createWebSocketTransport(
  options: PactumWebSocketOptions,
): PactumWsTransport<PactumWsSendOptions> {
  const socket: PactumWsSocketLike =
    options.socket !== undefined
      ? options.socket
      : (() => {
          const WsCtor =
            options.WebSocket ??
            ((globalThis as { WebSocket?: unknown }).WebSocket as
              | (new (url: string, protocols?: string | string[]) => PactumWsSocketLike)
              | undefined);
          if (!WsCtor) {
            throw new PactumWsError(
              "WEBSOCKET_UNAVAILABLE",
              "No WebSocket implementation available; pass options.WebSocket or options.socket",
            );
          }
          return options.protocols !== undefined
            ? new WsCtor(options.url, options.protocols)
            : new WsCtor(options.url);
        })();

  const frameListeners = new Set<(frame: PactumServerEnvelope<unknown, unknown>) => void>();
  const closeListeners = new Set<(reason?: unknown) => void>();
  const errorListeners = new Set<(error: unknown) => void>();
  const pendingQueue: Array<{
    payload: PactumWsWirePayload;
    resolve: () => void;
    reject: (err: unknown) => void;
  }> = [];
  let closing = socket.readyState === 2 || socket.readyState === 3;
  let closed = socket.readyState === 3;
  let decodeTail: Promise<void> = Promise.resolve();
  let pendingDecodes = 0;

  const emitError = (err: unknown) => {
    for (const listener of Array.from(errorListeners)) {
      try {
        listener(err);
      } catch {
        // Isolate error listener failures.
      }
    }
  };

  const rejectPendingQueue = (err: PactumWsError) => {
    while (pendingQueue.length > 0) {
      const item = pendingQueue.shift();
      if (item) item.reject(err);
    }
  };

  const dispatchFrame = (frame: PactumServerEnvelope<unknown, unknown> | null) => {
    if (closed || !frame) return;
    for (const listener of Array.from(frameListeners)) {
      try {
        listener(frame);
      } catch (err) {
        emitError(err);
      }
    }
  };

  const handleOpen = () => {
    while (pendingQueue.length > 0) {
      if (closed || closing || socket.readyState === 2 || socket.readyState === 3) {
        rejectPendingQueue(new PactumWsError("SOCKET_CLOSED", "WebSocket is closed"));
        return;
      }
      const next = pendingQueue.shift();
      if (!next) continue;
      try {
        socket.send(next.payload);
        next.resolve();
      } catch (err) {
        next.reject(err);
        emitError(err);
      }
    }
  };

  const handleMessage = (ev: unknown) => {
    if (closed) return;
    const raw =
      ev !== null && typeof ev === "object" && "data" in ev
        ? (ev as { data: unknown }).data
        : ev;
    try {
      const decoded = options.decode ? options.decode(raw) : decodeDefaultWsFrame(raw);
      if (decoded && typeof (decoded as Promise<unknown>).then === "function") {
        const settled = (
          decoded as Promise<PactumServerEnvelope<unknown, unknown> | null>
        ).then(
          (frame) => ({ ok: true as const, frame }),
          (error: unknown) => ({ ok: false as const, error }),
        );
        pendingDecodes += 1;
        decodeTail = decodeTail.then(async () => {
          try {
            const res = await settled;
            if (closed) return;
            if (res.ok) {
              dispatchFrame(res.frame);
            } else {
              emitError(res.error);
            }
          } finally {
            pendingDecodes -= 1;
          }
        });
      } else if (pendingDecodes > 0) {
        const syncFrame = decoded as PactumServerEnvelope<unknown, unknown> | null;
        pendingDecodes += 1;
        decodeTail = decodeTail.then(() => {
          pendingDecodes -= 1;
          if (!closed) dispatchFrame(syncFrame);
        });
      } else {
        dispatchFrame(decoded as PactumServerEnvelope<unknown, unknown> | null);
      }
    } catch (err) {
      if (!closed) emitError(err);
    }
  };

  const handleError = (ev: unknown) => {
    if (!closed) emitError(ev);
  };

  const handleClose = (ev: unknown) => {
    if (closed) return;
    closed = true;
    closing = true;
    rejectPendingQueue(new PactumWsError("SOCKET_CLOSED", "WebSocket is closed"));
    socket.removeEventListener("open", handleOpen);
    socket.removeEventListener("message", handleMessage);
    socket.removeEventListener("error", handleError);
    socket.removeEventListener("close", handleClose);
    for (const listener of Array.from(closeListeners)) {
      try {
        listener(ev);
      } catch {
        // Isolate close listener failures.
      }
    }
  };

  if (!closed) {
    socket.addEventListener("open", handleOpen);
    socket.addEventListener("message", handleMessage);
    socket.addEventListener("error", handleError);
    socket.addEventListener("close", handleClose);
  }

  return {
    send(frame: PactumClientEnvelope<unknown>) {
      if (closed || closing || socket.readyState === 2 || socket.readyState === 3) {
        throw new PactumWsError("SOCKET_CLOSED", "WebSocket is closed");
      }
      const payload: PactumWsWirePayload = options.encode
        ? options.encode(frame)
        : JSON.stringify(frame);
      if (socket.readyState === 0) {
        return new Promise<void>((resolve, reject) => {
          pendingQueue.push({ payload, resolve, reject });
        });
      }
      socket.send(payload);
    },
    onFrame(listener) {
      frameListeners.add(listener);
      return () => {
        frameListeners.delete(listener);
      };
    },
    onClose(listener) {
      closeListeners.add(listener);
      return () => {
        closeListeners.delete(listener);
      };
    },
    onError(listener) {
      errorListeners.add(listener);
      return () => {
        errorListeners.delete(listener);
      };
    },
    close(code?: number, reason?: string) {
      if (closed || closing) {
        if (!closed && (socket.readyState === 3 || socket.readyState === undefined)) {
          handleClose(reason);
        }
        return;
      }
      closing = true;
      rejectPendingQueue(new PactumWsError("SOCKET_CLOSED", "WebSocket is closed"));
      try {
        if (code !== undefined && reason !== undefined) {
          socket.close(code, reason);
        } else if (code !== undefined) {
          socket.close(code);
        } else {
          socket.close();
        }
      } finally {
        if (!closed && (socket.readyState === 3 || socket.readyState === undefined)) {
          handleClose(reason);
        }
      }
    },
  };
}
