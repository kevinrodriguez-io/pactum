import assert from "node:assert/strict";
import { describe, it } from "node:test";
import {
  bindWsClient,
  createWebSocketTransport,
  createWsEventSession,
  createWsSession,
  PactumWsError,
} from "../dist/index.js";

class MockSocket {
  constructor(readyState = 0, { silentClose = false, throwOnSend = false } = {}) {
    this.readyState = readyState;
    this.silentClose = silentClose;
    this.throwOnSend = throwOnSend;
    this.sent = [];
    this.closeArgs = [];
    this.listeners = new Map();
  }
  addEventListener(type, fn) {
    if (!this.listeners.has(type)) this.listeners.set(type, new Set());
    this.listeners.get(type).add(fn);
  }
  removeEventListener(type, fn) {
    this.listeners.get(type)?.delete(fn);
  }
  emit(type, evt) {
    for (const fn of Array.from(this.listeners.get(type) ?? [])) fn(evt);
  }
  open() {
    this.readyState = 1;
    this.emit("open", {});
  }
  send(data) {
    if (this.throwOnSend) throw new Error("send boom");
    this.sent.push(data);
  }
  close(...args) {
    this.closeArgs.push(args);
    this.readyState = 3;
    if (!this.silentClose) {
      this.emit("close", { code: args[0] ?? 1000, reason: args[1] ?? "" });
    }
  }
  listenerCount() {
    let n = 0;
    for (const set of this.listeners.values()) n += set.size;
    return n;
  }
}

describe("createWebSocketTransport & createWsSession", () => {
  it("queues sends before open, preserves strict FIFO decode across Blob + rejecting Blob + sync Uint8Array, filters malformed frames, and isolates listeners", async () => {
    const sock = new MockSocket(0);
    const { base, sendEnvelope } = createWsSession({ socket: sock });
    const order = [];
    base.onEvent((e) => {
      order.push(`event:${e.type}`);
      if (e.type === "firstSlow") throw new Error("event listener boom");
    });
    base.onError((err) => order.push(`error:${err.message}`));

    const p1 = sendEnvelope({ command: "ping" });
    assert.equal(sock.sent.length, 0);
    sock.open();
    assert.equal(sock.sent.length, 1);
    const env = JSON.parse(sock.sent[0]);

    let resolveSlowBlob;
    const slowBlob = { text: () => new Promise((r) => { resolveSlowBlob = r; }) };
    const failingBlob = { text: () => Promise.reject(new Error("second frame decode failed")) };
    const replyBytes = new TextEncoder().encode(
      JSON.stringify({ frame: "reply", id: env.id, reply: { ok: true } }),
    );

    sock.emit("message", { data: slowBlob });
    sock.emit("message", { data: failingBlob }); // rejects immediately while slowBlob is still pending
    sock.emit("message", { data: replyBytes });

    // Malformed frames must be ignored cleanly
    sock.emit("message", { data: JSON.stringify({ frame: "reply", id: 123 }) });
    sock.emit("message", { data: JSON.stringify({ frame: "reply", id: "orphan-no-reply" }) });
    sock.emit("message", { data: JSON.stringify({ frame: "error", code: 42 }) });
    sock.emit("message", { data: JSON.stringify({ frame: "event" }) });

    // Waiting a macrotask before resolving slowBlob must NOT trigger UnhandledPromiseRejection
    await new Promise((r) => setTimeout(r, 20));
    assert.deepEqual(order, []);

    resolveSlowBlob(JSON.stringify({ frame: "event", event: { type: "firstSlow" } }));
    const reply = await p1;
    assert.deepEqual(reply, { ok: true });
    assert.deepEqual(order, [
      "event:firstSlow",
      "error:event listener boom",
      "error:second frame decode failed",
    ]);

    base.close();
    assert.deepEqual(sock.closeArgs, [[]]);
    assert.equal(sock.listenerCount(), 0);
  });

  it("drops in-flight async Blob decodes after close", async () => {
    const sock = new MockSocket(1);
    const { base } = createWsSession({ socket: sock });
    const seen = [];
    base.onEvent((e) => seen.push(e));

    let resolveBlob;
    sock.emit("message", { data: { text: () => new Promise((r) => { resolveBlob = r; }) } });
    base.close();
    resolveBlob(JSON.stringify({ frame: "event", event: { type: "late" } }));
    await new Promise((r) => setTimeout(r, 10));
    assert.equal(seen.length, 0);
  });

  it("rejects queued sends cleanly when socket.send throws during handleOpen", async () => {
    const sock = new MockSocket(0, { throwOnSend: true });
    const { base, sendEnvelope } = createWsSession({ socket: sock });
    const p = sendEnvelope({ command: "ping" });
    sock.open();
    await assert.rejects(p, /send boom/);
    base.close();
  });

  it("cleans up listeners and fires onClose even for silent-close mock sockets", () => {
    const sock = new MockSocket(1, { silentClose: true });
    const transport = createWebSocketTransport({ socket: sock });
    let closedCount = 0;
    transport.onClose(() => {
      closedCount += 1;
    });
    transport.close();
    assert.equal(closedCount, 1);
    assert.equal(sock.listenerCount(), 0);
  });

  it("supports timeoutMs: Infinity, AbortSignal, and isolates stale send rejections on reused request ids", async () => {
    let rejectSecondSend;
    let frameHandler;
    let callNum = 0;
    const customTransport = {
      send() {
        callNum += 1;
        if (callNum === 2) {
          return new Promise((_, rej) => {
            rejectSecondSend = rej;
          });
        }
        return Promise.resolve();
      },
      onFrame(h) {
        frameHandler = h;
        return () => {};
      },
    };
    const { base, sendEnvelope } = createWsSession({
      transport: customTransport,
      defaultTimeoutMs: 5,
    });

    const infPromise = sendEnvelope({ command: "a" }, { id: "inf-1", timeoutMs: Infinity });
    await new Promise((r) => setTimeout(r, 20));

    const ac = new AbortController();
    const c1 = sendEnvelope({ command: "b" }, { id: "same-id", signal: ac.signal, timeoutMs: Infinity });
    ac.abort();
    await assert.rejects(c1, (e) => e instanceof PactumWsError && e.code === "ABORTED");

    const c2 = sendEnvelope({ command: "c" }, { id: "same-id", timeoutMs: Infinity });
    rejectSecondSend(new Error("stale send failure"));
    await new Promise((r) => setTimeout(r, 5));

    frameHandler({ frame: "reply", id: "same-id", reply: { ok: 2 } });
    frameHandler({ frame: "reply", id: "inf-1", reply: { ok: 1 } });
    assert.deepEqual(await c2, { ok: 2 });
    assert.deepEqual(await infPromise, { ok: 1 });
    base.close();
  });

  it("dispatches events and errors on createWsEventSession without command tracking", () => {
    const sock = new MockSocket(1);
    const ev = createWsEventSession({ socket: sock });
    const events = [];
    const errors = [];
    ev.onEvent((e) => events.push(e));
    ev.onError((e) => errors.push(e));

    sock.emit("message", {
      data: JSON.stringify({ frame: "event", event: { type: "pinged", seq: 7 } }),
    });
    sock.emit("message", {
      data: JSON.stringify({ frame: "error", code: "BAD", reason: "nope" }),
    });

    assert.deepEqual(events, [{ type: "pinged", seq: 7 }]);
    assert.equal(errors.length, 1);
    assert.ok(errors[0] instanceof PactumWsError);
    assert.equal(errors[0].code, "BAD");
    ev.close();
    assert.equal(sock.listenerCount(), 0);
  });

  it("removes aborted and timed-out sends from pre-open pendingQueue and drains peer Blob reply before close", async () => {
    const sock = new MockSocket(0);
    const { base, sendEnvelope } = createWsSession({ socket: sock });

    const ac = new AbortController();
    const abortedBeforeOpen = sendEnvelope({ command: "ghost1" }, { signal: ac.signal });
    ac.abort();
    await assert.rejects(abortedBeforeOpen, (e) => e instanceof PactumWsError && e.code === "ABORTED");

    const timedOutBeforeOpen = sendEnvelope({ command: "ghost2" }, { timeoutMs: 5 });
    await assert.rejects(timedOutBeforeOpen, (e) => e instanceof PactumWsError && e.code === "TIMEOUT");

    const validBeforeOpen = sendEnvelope({ command: "real" }, { id: "req_3" });
    const autoIdBeforeOpen = sendEnvelope({ command: "real2" });
    sock.open();

    // Neither aborted nor timed-out command was transmitted, and auto makeId skipped "req_3"!
    assert.equal(sock.sent.length, 2);
    assert.equal(JSON.parse(sock.sent[0]).id, "req_3");
    assert.equal(JSON.parse(sock.sent[1]).id, "req_4");

    // Server sends async Blob replies followed immediately by peer close:
    const blob1 = {
      text: async () => JSON.stringify({ frame: "reply", id: "req_3", reply: { v: 1 } }),
    };
    const blob2 = {
      text: async () => JSON.stringify({ frame: "reply", id: "req_4", reply: { v: 2 } }),
    };
    sock.emit("message", { data: blob1 });
    sock.emit("message", { data: blob2 });
    sock.readyState = 3;
    sock.emit("close", { code: 1000, reason: "done" });

    assert.deepEqual(await validBeforeOpen, { v: 1 });
    assert.deepEqual(await autoIdBeforeOpen, { v: 2 });
    base.close();
  });
});

describe("bindWsClient", () => {
  it("marshals internal, adjacent, and untagged commands with tag-overwrite protection, optional defaults, and void replies", async () => {
    const sent = [];
    let onFrameCb;
    const client = bindWsClient(
      {
        transport: {
          send(env) {
            sent.push(env);
            queueMicrotask(() => onFrameCb({ frame: "reply", id: env.id, reply: { ok: true } }));
          },
          onFrame(cb) {
            onFrameCb = cb;
            return () => {};
          },
        },
      },
      {
        post: { wire: "post", tag: "command", hasInput: true, expectsReply: true },
        adj: { wire: "submit", tag: "op", content: "payload", hasInput: true, expectsReply: false },
        unitTag: { wire: "ping", tag: "command", hasInput: false, expectsReply: true },
        untaggedStruct: { wire: "raw", untagged: true, hasInput: true, expectsReply: true },
        untaggedUnit: { wire: "beat", untagged: true, hasInput: false, expectsReply: true },
        allOptional: { wire: "list", tag: "command", hasInput: true, expectsReply: true },
      },
    );

    // Internal tag cannot be overwritten by caller input
    assert.deepEqual(await client.post({ text: "hi", command: "evil" }), { ok: true });
    assert.deepEqual(sent[0].command, { text: "hi", command: "post" });

    // Adjacent tag + void reply -> undefined
    assert.equal(await client.adj({ id: "1" }), undefined);
    assert.deepEqual(sent[1].command, { op: "submit", payload: { id: "1" } });

    // Unit tagged command
    assert.deepEqual(await client.unitTag({ id: "u1" }), { ok: true });
    assert.equal(sent[2].id, "u1");
    assert.deepEqual(sent[2].command, { command: "ping" });

    // Untagged struct & unit commands
    await client.untaggedStruct({ body: "raw" });
    assert.deepEqual(sent[3].command, { body: "raw" });
    await client.untaggedUnit();
    assert.equal(sent[4].command, null);

    // Omitted all-optional input defaults to {}
    await client.allOptional();
    assert.deepEqual(sent[5].command, { command: "list" });

    // Raw send method
    await client.send({ command: "custom" });
    assert.deepEqual(sent[6].command, { command: "custom" });

    client.close();
  });
});
