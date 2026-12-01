import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { createClient } from "../.e2e-dist/todos-e2e.js";
import { createWsClient } from "../.e2e-dist/group-chat-e2e.js";

describe("generated client end-to-end smoke", () => {
  it("runs generated HTTP client against @pactum/client fetch transport and rejects path traversal", async () => {
    const api = createClient({
      baseUrl: "https://api.example.test",
      fetch: async (url) => {
        assert.equal(url, "https://api.example.test/api/users/u1/todos");
        return new Response(JSON.stringify({ todos: [] }), { status: 200 });
      },
    });

    assert.deepEqual(await api.listTodos({ params: { user_id: "u1" } }), { todos: [] });
    await assert.rejects(
      () => api.listTodos({ params: { user_id: ".." } }),
      /Invalid path parameter/,
    );
  });

  it("runs generated WS client against @pactum/client bindWsClient with tag-overwrite protection", async () => {
    const sent = [];
    let onFrameCb;
    const ws = createWsClient({
      transport: {
        send(env) {
          sent.push(env);
          queueMicrotask(() => {
            if (env.id === "r1") {
              onFrameCb({ frame: "reply", id: "r1", reply: { messageId: 9, groupId: "g1" } });
            } else {
              onFrameCb({ frame: "reply", id: env.id, reply: { ok: true } });
            }
          });
        },
        onFrame(cb) {
          onFrameCb = cb;
          return () => {};
        },
      },
    });

    const msgAck = await ws.sendGroupMessage(
      { body: "hello", command: "evil" },
      { id: "r1" },
    );
    assert.deepEqual(msgAck, { messageId: 9, groupId: "g1" });
    assert.equal(sent[0].command.command, "sendGroupMessage");

    assert.deepEqual(await ws.leaveGroup({ id: "r2" }), { ok: true });
    assert.deepEqual(sent[1].command, { command: "leaveGroup" });
    ws.close();
  });
});
