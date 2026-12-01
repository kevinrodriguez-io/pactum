function __pactumCreateWsSession<
  TEvent,
  SendOptions extends PactumWsSendOptions = PactumWsSendOptions,
>(options: PactumWsClientOptions<SendOptions>) {
  const transport: PactumWsTransport<SendOptions> =
    "transport" in options && options.transport !== undefined
      ? options.transport
      : (createWebSocketTransport(
          options as PactumWebSocketOptions,
        ) as unknown as PactumWsTransport<SendOptions>);

  const eventListeners = new Set<(event: TEvent) => void>();
  const errorListeners = new Set<(error: unknown) => void>();
  const closeListeners = new Set<(reason?: unknown) => void>();
  let closed = false;
  let unsubFrame: (() => void) | undefined;
  let unsubClose: (() => void) | undefined;
  let unsubError: (() => void) | undefined;
  const pending = new Map<string, { resolve: (value: unknown) => void; reject: (err: unknown) => void }>();
  let seq = 0;
  const makeId = options.makeId ?? (() => `req_${++seq}`);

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
    for (const listener of Array.from(closeListeners)) {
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
        reject(new PactumWsError("DUPLICATE_REQUEST_ID", `Request id "${id}" is already pending`, [], id));
        return;
      }
      const signal = init?.signal;
      if (signal?.aborted) {
        reject(new PactumWsError("ABORTED", `Command "${id}" was aborted`, [], id));
        return;
      }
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
        pendingEntry.reject(new PactumWsError("ABORTED", `Command "${id}" was aborted`, [], id));
      };
      if (signal) {
        signal.addEventListener("abort", onAbort, { once: true });
      }
      const timeoutMs = init?.timeoutMs ?? options.defaultTimeoutMs;
      if (timeoutMs !== undefined && Number.isFinite(timeoutMs) && timeoutMs > 0) {
        timer = setTimeout(() => {
          pendingEntry.reject(new PactumWsError("TIMEOUT", `Command "${id}" timed out after ${timeoutMs}ms`, [], id));
        }, timeoutMs);
      }
      pending.set(id, pendingEntry);
      try {
        const res = transport.send({ id, command }, init);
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
        eventListeners.add(listener);
        return () => {
          eventListeners.delete(listener);
        };
      },
      onError(listener: (error: unknown) => void): () => void {
        errorListeners.add(listener);
        return () => {
          errorListeners.delete(listener);
        };
      },
      onClose(listener: (reason?: unknown) => void): () => void {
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
