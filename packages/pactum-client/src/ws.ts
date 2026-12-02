import type { PactumFieldIssue } from "./shared.js";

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
  readonly requestId: string | null;

  constructor(
    code: string,
    reason: string,
    issues: PactumFieldIssue[] = [],
    requestId: string | null = null,
  ) {
    super(`${code}: ${reason}`);
    this.name = "PactumWsError";
    this.code = code;
    this.reason = reason;
    this.issues = issues;
    this.requestId = requestId;
    Object.setPrototypeOf(this, new.target.prototype);
  }
}

export type PactumWsWirePayload = string | ArrayBuffer | ArrayBufferView | Blob;

export type PactumWsSocketLike = {
  readonly readyState?: number | undefined;
  binaryType?: string | undefined;
  send(data: PactumWsWirePayload): void;
  close(code?: number, reason?: string): void;
  addEventListener(type: "open", listener: (event: unknown) => void): void;
  addEventListener(type: "message", listener: (event: { data: unknown }) => void): void;
  addEventListener(type: "error", listener: (event: unknown) => void): void;
  addEventListener(type: "close", listener: (event: unknown) => void): void;
  removeEventListener(type: "open", listener: (event: unknown) => void): void;
  removeEventListener(type: "message", listener: (event: { data: unknown }) => void): void;
  removeEventListener(type: "error", listener: (event: unknown) => void): void;
  removeEventListener(type: "close", listener: (event: unknown) => void): void;
};

export type PactumWsSendOptions = {
  id?: string | undefined;
  timeoutMs?: number | undefined;
  signal?: AbortSignal | undefined;
};

export type PactumWsTransport<SendOptions = PactumWsSendOptions> = {
  send(frame: PactumClientEnvelope<unknown>, options?: SendOptions): void | Promise<void>;
  onFrame(listener: (frame: PactumServerEnvelope<unknown, unknown>) => void): () => void;
  onClose?: ((listener: (reason?: unknown) => void) => () => void) | undefined;
  onError?: ((listener: (error: unknown) => void) => () => void) | undefined;
  close?: ((code?: number, reason?: string) => void | Promise<void>) | undefined;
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
    | ((
        raw: unknown,
      ) =>
        | PactumServerEnvelope<unknown, unknown>
        | null
        | Promise<PactumServerEnvelope<unknown, unknown> | null>)
    | undefined;
};

export type PactumWsClientOptions<
  SendOptions extends PactumWsSendOptions = PactumWsSendOptions,
> =
  | {
      transport: PactumWsTransport<SendOptions>;
      defaultTimeoutMs?: number | undefined;
      makeId?: (() => string) | undefined;
    }
  | (PactumWebSocketOptions & {
      defaultTimeoutMs?: number | undefined;
      makeId?: (() => string) | undefined;
    });

export type PactumWsBaseClient<TEvent> = {
  /** Subscribe to typed server-pushed events. Returns an unsubscribe function. */
  onEvent(listener: (event: TEvent) => void): () => void;
  /** Subscribe to uncorrelated server errors (`PactumWsError`) or transport errors. Returns an unsubscribe function. */
  onError(listener: (error: unknown) => void): () => void;
  /** Subscribe to transport close notifications. Returns an unsubscribe function. */
  onClose(listener: (reason?: unknown) => void): () => void;
  /** Close the underlying transport and reject any pending commands. */
  close(code?: number, reason?: string): void | Promise<void>;
};

export type PactumWsCommandSpec = {
  readonly wire: string;
  readonly tag?: string | undefined;
  readonly content?: string | undefined;
  readonly untagged?: boolean | undefined;
  readonly hasInput: boolean;
  readonly expectsReply: boolean;
};

export type PactumWsSession<
  TEvent,
  SendOptions extends PactumWsSendOptions = PactumWsSendOptions,
> = {
  base: PactumWsBaseClient<TEvent>;
  sendEnvelope(command: unknown, init?: SendOptions): Promise<unknown>;
};

function parseDefaultWsJson(text: string): PactumServerEnvelope<unknown, unknown> | null {
  const parsed: unknown = JSON.parse(text);
  if (parsed === null || typeof parsed !== "object") return null;
  const record = parsed as Record<string, unknown>;
  if (record.frame === "reply") {
    return typeof record.id === "string" && "reply" in record
      ? (parsed as PactumServerEnvelope<unknown, unknown>)
      : null;
  }
  if (record.frame === "event") {
    return "event" in record ? (parsed as PactumServerEnvelope<unknown, unknown>) : null;
  }
  if (record.frame === "error") {
    return typeof record.code === "string" && typeof record.reason === "string"
      ? (parsed as PactumServerEnvelope<unknown, unknown>)
      : null;
  }
  return null;
}

function decodeDefaultWsFrame(
  raw: unknown,
):
  | PactumServerEnvelope<unknown, unknown>
  | null
  | Promise<PactumServerEnvelope<unknown, unknown> | null> {
  if (typeof raw === "string") {
    return parseDefaultWsJson(raw);
  }
  if (raw instanceof ArrayBuffer) {
    return parseDefaultWsJson(new TextDecoder().decode(new Uint8Array(raw)));
  }
  if (ArrayBuffer.isView(raw)) {
    return parseDefaultWsJson(
      new TextDecoder().decode(new Uint8Array(raw.buffer, raw.byteOffset, raw.byteLength)),
    );
  }
  if (
    raw !== null &&
    typeof raw === "object" &&
    typeof (raw as { text?: unknown }).text === "function"
  ) {
    return (raw as { text: () => Promise<string> })
      .text()
      .then((text) => parseDefaultWsJson(text));
  }
  return null;
}

export function createWebSocketTransport(
  options: PactumWebSocketOptions,
): PactumWsTransport<PactumWsSendOptions> {
  let socket: PactumWsSocketLike;
  if ("socket" in options && options.socket !== undefined) {
    socket = options.socket;
  } else {
    const WsCtor =
      options.WebSocket ??
      ((globalThis as { WebSocket?: unknown }).WebSocket as
        | (new (url: string, protocols?: string | string[]) => PactumWsSocketLike)
        | undefined);
    if (!WsCtor) {
      throw new PactumWsError(
        "WS_UNAVAILABLE",
        "No WebSocket constructor available; pass `WebSocket` or `socket`.",
      );
    }
    socket =
      options.protocols !== undefined
        ? new WsCtor(options.url, options.protocols)
        : new WsCtor(options.url);
  }
  if (!options.decode && socket.binaryType === "blob") {
    try {
      socket.binaryType = "arraybuffer";
    } catch {
      // Read-only mock or non-standard socket; fall back to Blob decoding.
    }
  }

  const frameListeners = new Set<(frame: PactumServerEnvelope<unknown, unknown>) => void>();
  const closeListeners = new Set<(reason?: unknown) => void>();
  const errorListeners = new Set<(error: unknown) => void>();
  type QueueEntry = {
    payload: PactumWsWirePayload;
    resolve: () => void;
    reject: (err: unknown) => void;
    cleanup?: (() => void) | undefined;
  };
  const pendingQueue: QueueEntry[] = [];
  let closing = socket.readyState === 2 || socket.readyState === 3;
  let socketClosed = socket.readyState === 3;
  let closed = socket.readyState === 3;
  let callerClosed = false;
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
      if (item) {
        item.cleanup?.();
        item.reject(err);
      }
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
      if (closed || closing || socketClosed || socket.readyState === 2 || socket.readyState === 3) {
        rejectPendingQueue(new PactumWsError("SOCKET_CLOSED", "WebSocket is closed"));
        return;
      }
      const next = pendingQueue.shift();
      if (!next) continue;
      next.cleanup?.();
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
    if (closed || socketClosed) return;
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

  const finalizeClose = (ev: unknown) => {
    if (closed) return;
    closed = true;
    const listeners = Array.from(closeListeners);
    frameListeners.clear();
    errorListeners.clear();
    closeListeners.clear();
    for (const listener of listeners) {
      try {
        listener(ev);
      } catch {
        // Isolate close listener failures.
      }
    }
  };

  const handleClose = (ev: unknown) => {
    if (closed) return;
    if (!socketClosed) {
      socketClosed = true;
      closing = true;
      rejectPendingQueue(new PactumWsError("SOCKET_CLOSED", "WebSocket is closed"));
      socket.removeEventListener("open", handleOpen);
      socket.removeEventListener("message", handleMessage);
      socket.removeEventListener("error", handleError);
      socket.removeEventListener("close", handleClose);
    }
    if (pendingDecodes > 0 && !callerClosed) {
      decodeTail = decodeTail.then(() => finalizeClose(ev));
    } else {
      finalizeClose(ev);
    }
  };

  if (!closed) {
    socket.addEventListener("open", handleOpen);
    socket.addEventListener("message", handleMessage);
    socket.addEventListener("error", handleError);
    socket.addEventListener("close", handleClose);
  }

  return {
    send(frame: PactumClientEnvelope<unknown>, sendOptions?: PactumWsSendOptions) {
      if (closed || closing || socketClosed || socket.readyState === 2 || socket.readyState === 3) {
        throw new PactumWsError("SOCKET_CLOSED", "WebSocket is closed");
      }
      const signal = sendOptions?.signal;
      if (signal?.aborted) {
        return Promise.reject(
          new PactumWsError("ABORTED", `Command "${frame.id}" was aborted`, [], frame.id),
        );
      }
      const payload: PactumWsWirePayload = options.encode
        ? options.encode(frame)
        : JSON.stringify(frame);
      if (socket.readyState === 0) {
        return new Promise<void>((resolve, reject) => {
          const entry: QueueEntry = { payload, resolve, reject };
          if (signal) {
            const onAbort = () => {
              const idx = pendingQueue.indexOf(entry);
              if (idx >= 0) {
                pendingQueue.splice(idx, 1);
              }
              entry.cleanup?.();
              reject(
                new PactumWsError("ABORTED", `Command "${frame.id}" was aborted`, [], frame.id),
              );
            };
            entry.cleanup = () => {
              signal.removeEventListener("abort", onAbort);
            };
            signal.addEventListener("abort", onAbort, { once: true });
          }
          pendingQueue.push(entry);
        });
      }
      socket.send(payload);
    },
    onFrame(listener) {
      if (!closed) frameListeners.add(listener);
      return () => {
        frameListeners.delete(listener);
      };
    },
    onClose(listener) {
      if (closed) {
        queueMicrotask(() => {
          try {
            listener(undefined);
          } catch {
            // Isolate close listener failures.
          }
        });
        return () => {};
      }
      closeListeners.add(listener);
      return () => {
        closeListeners.delete(listener);
      };
    },
    onError(listener) {
      if (!closed) errorListeners.add(listener);
      return () => {
        errorListeners.delete(listener);
      };
    },
    close(code?: number, reason?: string) {
      callerClosed = true;
      if (closed || closing) {
        if (!closed) {
          finalizeClose(reason);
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

function resolveWsTransport<SendOptions extends PactumWsSendOptions>(
  options: PactumWsClientOptions<SendOptions>,
): { transport: PactumWsTransport<SendOptions>; isBuiltin: boolean } {
  if ("transport" in options && options.transport !== undefined) {
    return { transport: options.transport, isBuiltin: false };
  }
  return {
    transport: createWebSocketTransport(
      options as PactumWebSocketOptions,
    ) as unknown as PactumWsTransport<SendOptions>,
    isBuiltin: true,
  };
}

export function createWsSession<
  TEvent,
  SendOptions extends PactumWsSendOptions = PactumWsSendOptions,
>(options: PactumWsClientOptions<SendOptions>): PactumWsSession<TEvent, SendOptions> {
  const { transport, isBuiltin } = resolveWsTransport(options);

  const eventListeners = new Set<(event: TEvent) => void>();
  const errorListeners = new Set<(error: unknown) => void>();
  const closeListeners = new Set<(reason?: unknown) => void>();
  let closed = false;
  let unsubFrame: (() => void) | undefined;
  let unsubClose: (() => void) | undefined;
  let unsubError: (() => void) | undefined;
  const pending = new Map<
    string,
    { resolve: (value: unknown) => void; reject: (err: unknown) => void }
  >();
  let seq = 0;
  const makeId =
    options.makeId ??
    (() => {
      let candidate = `req_${++seq}`;
      while (pending.has(candidate)) {
        candidate = `req_${++seq}`;
      }
      return candidate;
    });

  const rejectAllPending = (err: PactumWsError) => {
    for (const entry of Array.from(pending.values())) {
      entry.reject(err);
    }
    pending.clear();
  };

  const emitError = (err: unknown) => {
    for (const listener of Array.from(errorListeners)) {
      try {
        listener(err);
      } catch {
        // Isolate error listener failures.
      }
    }
  };

  const detachTransport = () => {
    if (unsubFrame) {
      const fn = unsubFrame;
      unsubFrame = undefined;
      fn();
    }
    if (unsubClose) {
      const fn = unsubClose;
      unsubClose = undefined;
      fn();
    }
    if (unsubError) {
      const fn = unsubError;
      unsubError = undefined;
      fn();
    }
  };

  const handleClosed = (reason?: unknown) => {
    if (closed) return;
    closed = true;
    detachTransport();
    rejectAllPending(new PactumWsError("SOCKET_CLOSED", "WebSocket transport closed"));
    const listeners = Array.from(closeListeners);
    eventListeners.clear();
    errorListeners.clear();
    closeListeners.clear();
    for (const listener of listeners) {
      try {
        listener(reason);
      } catch {
        // Isolate close listener failures.
      }
    }
  };

  unsubFrame = transport.onFrame((frame) => {
    if (closed) return;
    if (frame.frame === "reply") {
      if (typeof frame.id === "string") {
        const entry = pending.get(frame.id);
        if (entry) {
          entry.resolve(frame.reply);
        }
      }
      return;
    }
    if (frame.frame === "event") {
      for (const listener of Array.from(eventListeners)) {
        try {
          listener(frame.event as TEvent);
        } catch (err) {
          emitError(err);
        }
      }
      return;
    }
    if (frame.frame === "error") {
      const errCode = typeof frame.code === "string" ? frame.code : "WS_ERROR";
      const errReason = typeof frame.reason === "string" ? frame.reason : errCode;
      const errIssues = Array.isArray(frame.issues) ? frame.issues : [];
      const errId = typeof frame.id === "string" ? frame.id : null;
      const err = new PactumWsError(errCode, errReason, errIssues, errId);
      if (errId !== null) {
        const entry = pending.get(errId);
        if (entry) {
          entry.reject(err);
          return;
        }
      }
      emitError(err);
    }
  });

  if (!closed && transport.onClose) {
    unsubClose = transport.onClose(handleClosed);
  }
  if (!closed && transport.onError) {
    unsubError = transport.onError(emitError);
  }
  if (closed) {
    detachTransport();
  }

  const sendEnvelope = (command: unknown, init?: SendOptions): Promise<unknown> => {
    if (closed) {
      return Promise.reject(new PactumWsError("SOCKET_CLOSED", "WebSocket transport is closed"));
    }
    return new Promise((resolve, reject) => {
      const id = init?.id ?? makeId();
      if (pending.has(id)) {
        reject(
          new PactumWsError("DUPLICATE_REQUEST_ID", `Request id "${id}" is already pending`, [], id),
        );
        return;
      }
      const signal = init?.signal;
      if (signal?.aborted) {
        reject(new PactumWsError("ABORTED", `Command "${id}" was aborted`, [], id));
        return;
      }
      const builtinCancel = isBuiltin ? new AbortController() : undefined;
      let timer: ReturnType<typeof setTimeout> | undefined;
      const cleanup = () => {
        if (pending.get(id) === pendingEntry) {
          pending.delete(id);
        }
        if (timer !== undefined) clearTimeout(timer);
        if (signal) signal.removeEventListener("abort", onAbort);
      };
      const pendingEntry = {
        resolve: (value: unknown) => {
          cleanup();
          resolve(value);
        },
        reject: (err: unknown) => {
          cleanup();
          reject(err);
        },
      };
      const onAbort = () => {
        builtinCancel?.abort();
        pendingEntry.reject(new PactumWsError("ABORTED", `Command "${id}" was aborted`, [], id));
      };
      if (signal) {
        signal.addEventListener("abort", onAbort, { once: true });
      }
      const timeoutMs = init?.timeoutMs ?? options.defaultTimeoutMs;
      if (timeoutMs !== undefined && Number.isFinite(timeoutMs) && timeoutMs > 0) {
        timer = setTimeout(() => {
          builtinCancel?.abort();
          pendingEntry.reject(
            new PactumWsError("TIMEOUT", `Command "${id}" timed out after ${timeoutMs}ms`, [], id),
          );
        }, timeoutMs);
      }
      pending.set(id, pendingEntry);
      try {
        const transportOpts =
          builtinCancel !== undefined
            ? ({ ...(init ?? {}), signal: builtinCancel.signal } as SendOptions)
            : init;
        const res = transport.send({ id, command }, transportOpts);
        if (res && typeof (res as Promise<void>).then === "function") {
          (res as Promise<void>).catch((err) => {
            if (pending.get(id) === pendingEntry) {
              pendingEntry.reject(err);
            }
          });
        }
      } catch (err) {
        if (pending.get(id) === pendingEntry) {
          pendingEntry.reject(err);
        }
      }
    });
  };

  return {
    base: {
      onEvent(listener: (event: TEvent) => void): () => void {
        if (!closed) eventListeners.add(listener);
        return () => {
          eventListeners.delete(listener);
        };
      },
      onError(listener: (error: unknown) => void): () => void {
        if (!closed) errorListeners.add(listener);
        return () => {
          errorListeners.delete(listener);
        };
      },
      onClose(listener: (reason?: unknown) => void): () => void {
        if (closed) {
          queueMicrotask(() => {
            try {
              listener(undefined);
            } catch {
              // Isolate close listener failures.
            }
          });
          return () => {};
        }
        closeListeners.add(listener);
        return () => {
          closeListeners.delete(listener);
        };
      },
      close(code?: number, reason?: string): void | Promise<void> {
        try {
          handleClosed(reason);
        } finally {
          detachTransport();
        }
        return transport.close ? transport.close(code, reason) : undefined;
      },
    },
    sendEnvelope,
  };
}

export function createWsEventSession<
  TEvent,
  SendOptions extends PactumWsSendOptions = PactumWsSendOptions,
>(options: PactumWsClientOptions<SendOptions>): PactumWsBaseClient<TEvent> {
  const { transport } = resolveWsTransport(options);

  const eventListeners = new Set<(event: TEvent) => void>();
  const errorListeners = new Set<(error: unknown) => void>();
  const closeListeners = new Set<(reason?: unknown) => void>();
  let closed = false;
  let unsubFrame: (() => void) | undefined;
  let unsubClose: (() => void) | undefined;
  let unsubError: (() => void) | undefined;

  const emitError = (err: unknown) => {
    for (const listener of Array.from(errorListeners)) {
      try {
        listener(err);
      } catch {
        // Isolate error listener failures.
      }
    }
  };

  const detachTransport = () => {
    if (unsubFrame) {
      const fn = unsubFrame;
      unsubFrame = undefined;
      fn();
    }
    if (unsubClose) {
      const fn = unsubClose;
      unsubClose = undefined;
      fn();
    }
    if (unsubError) {
      const fn = unsubError;
      unsubError = undefined;
      fn();
    }
  };

  const handleClosed = (reason?: unknown) => {
    if (closed) return;
    closed = true;
    detachTransport();
    const listeners = Array.from(closeListeners);
    eventListeners.clear();
    errorListeners.clear();
    closeListeners.clear();
    for (const listener of listeners) {
      try {
        listener(reason);
      } catch {
        // Isolate close listener failures.
      }
    }
  };

  unsubFrame = transport.onFrame((frame) => {
    if (closed) return;
    if (frame.frame === "event") {
      for (const listener of Array.from(eventListeners)) {
        try {
          listener(frame.event as TEvent);
        } catch (err) {
          emitError(err);
        }
      }
      return;
    }
    if (frame.frame === "error") {
      const errCode = typeof frame.code === "string" ? frame.code : "WS_ERROR";
      const errReason = typeof frame.reason === "string" ? frame.reason : errCode;
      const errIssues = Array.isArray(frame.issues) ? frame.issues : [];
      const errId = typeof frame.id === "string" ? frame.id : null;
      emitError(new PactumWsError(errCode, errReason, errIssues, errId));
    }
  });

  if (!closed && transport.onClose) {
    unsubClose = transport.onClose(handleClosed);
  }
  if (!closed && transport.onError) {
    unsubError = transport.onError(emitError);
  }
  if (closed) {
    detachTransport();
  }

  return {
    onEvent(listener: (event: TEvent) => void): () => void {
      if (!closed) eventListeners.add(listener);
      return () => {
        eventListeners.delete(listener);
      };
    },
    onError(listener: (error: unknown) => void): () => void {
      if (!closed) errorListeners.add(listener);
      return () => {
        errorListeners.delete(listener);
      };
    },
    onClose(listener: (reason?: unknown) => void): () => void {
      if (closed) {
        queueMicrotask(() => {
          try {
            listener(undefined);
          } catch {
            // Isolate close listener failures.
          }
        });
        return () => {};
      }
      closeListeners.add(listener);
      return () => {
        closeListeners.delete(listener);
      };
    },
    close(code?: number, reason?: string): void | Promise<void> {
      try {
        handleClosed(reason);
      } finally {
        detachTransport();
      }
      return transport.close ? transport.close(code, reason) : undefined;
    },
  };
}

export function bindWsClient<
  TEvent,
  SendOptions extends PactumWsSendOptions = PactumWsSendOptions,
  Client extends PactumWsBaseClient<TEvent> = PactumWsBaseClient<TEvent>,
>(
  options: PactumWsClientOptions<SendOptions>,
  commands: Record<string, PactumWsCommandSpec>,
): Client {
  const { base, sendEnvelope } = createWsSession<TEvent, SendOptions>(options);
  const client: Record<string, unknown> = {
    ...base,
    async send(command: unknown, init?: SendOptions): Promise<unknown> {
      return sendEnvelope(command, init);
    },
  };
  for (const [methodName, spec] of Object.entries(commands)) {
    client[methodName] = async (arg0?: unknown, arg1?: unknown): Promise<unknown> => {
      const input = spec.hasInput ? (arg0 ?? {}) : undefined;
      const init = (spec.hasInput ? arg1 : arg0) as SendOptions | undefined;

      let payload: unknown;
      if (!spec.hasInput) {
        payload = spec.untagged ? null : { [spec.tag ?? "command"]: spec.wire };
      } else if (spec.untagged) {
        payload = input;
      } else if (spec.content !== undefined) {
        payload = { [spec.tag ?? "command"]: spec.wire, [spec.content]: input };
      } else {
        payload = {
          ...(input as Record<string, unknown>),
          [spec.tag ?? "command"]: spec.wire,
        };
      }

      const res = await sendEnvelope(payload, init);
      return spec.expectsReply ? res : undefined;
    };
  }
  return client as Client;
}
