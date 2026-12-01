function __pactumCreateWsEventSession<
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
  };
}
