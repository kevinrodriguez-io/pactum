import assert from "node:assert/strict";
import { describe, it } from "node:test";
import {
  bindHttpClient,
  createFetchTransport,
  encodePathParam,
  encodeWildcard,
  normalizeHeaders,
  PactumHttpError,
  resolveHttpTransport,
} from "../dist/index.js";

describe("HTTP path & header helpers", () => {
  it("encodes path parameters and rejects traversal segments", () => {
    assert.equal(encodePathParam("id", "abc/123"), "abc%2F123");
    assert.equal(encodePathParam("id", 42), "42");
    assert.throws(() => encodePathParam("id", ""), /Invalid path parameter/);
    assert.throws(() => encodePathParam("id", "."), /Invalid path parameter/);
    assert.throws(() => encodePathParam("id", ".."), /Invalid path parameter/);
    assert.throws(() => encodePathParam("id", undefined), /Invalid path parameter/);
    assert.throws(() => encodePathParam("id", null), /Invalid path parameter/);
    assert.throws(() => encodePathParam("id", Number.NaN), /Invalid path parameter/);
    assert.throws(() => encodePathParam("id", "a\x00b"), /Invalid path parameter/);
  });

  it("encodes wildcard segments while preserving nested slashes and rejecting traversal", () => {
    assert.equal(encodeWildcard("path", "/a/b c/d.txt"), "a/b%20c/d.txt");
    assert.equal(encodeWildcard("path", "dir/file"), "dir/file");
    assert.throws(() => encodeWildcard("path", ""), /Invalid wildcard parameter/);
    assert.throws(() => encodeWildcard("path", "a/../b"), /Invalid wildcard parameter/);
    assert.throws(() => encodeWildcard("path", "a\\..\\b"), /Invalid wildcard parameter/);
    assert.throws(() => encodeWildcard("path", "a//b"), /Invalid wildcard parameter/);
    assert.throws(() => encodeWildcard("path", "."), /Invalid wildcard parameter/);
    assert.throws(() => encodeWildcard("path", undefined), /Invalid wildcard parameter/);
  });

  it("normalizes headers and drops null/undefined values", () => {
    assert.equal(normalizeHeaders(undefined), undefined);
    assert.equal(normalizeHeaders({ a: undefined, b: null }), undefined);
    assert.deepEqual(normalizeHeaders({ "x-id": 123, "x-skip": undefined, "x-ok": "yes" }), {
      "x-id": "123",
      "x-ok": "yes",
    });
  });
});

describe("createFetchTransport", () => {
  it("merges async default headers, operation headers, per-call HeadersInit, query params, and requestInit", async () => {
    const calls = [];
    const transport = createFetchTransport({
      baseUrl: "https://api.example.test///",
      headers: async () => [["Authorization", "Bearer tok"], ["X-Shared", "base"]],
      requestInit: { credentials: "include" },
      fetch: async (url, init) => {
        calls.push({ url, init });
        return new Response(JSON.stringify({ ok: true }), {
          status: 200,
          headers: { "content-type": "application/json" },
        });
      },
    });

    const res = await transport(
      {
        operation: "create_item",
        method: "POST",
        path: "/items",
        status: 201,
        expectsBody: true,
        query: { tag: ["a", "b"], skip: undefined, limit: 10 },
        headers: { "X-Op": "op", "X-Shared": "op-override" },
        body: { name: "widget" },
      },
      { headers: new Headers({ "X-Shared": "call-override", "X-Call": "1" }), cache: "no-store" },
    );

    assert.deepEqual(res, { ok: true });
    assert.equal(calls.length, 1);
    assert.equal(calls[0].url, "https://api.example.test/items?tag=a&tag=b&limit=10");
    assert.equal(calls[0].init.method, "POST");
    assert.equal(calls[0].init.credentials, "include");
    assert.equal(calls[0].init.cache, "no-store");
    assert.equal(calls[0].init.body, JSON.stringify({ name: "widget" }));
    assert.deepEqual(calls[0].init.headers, {
      authorization: "Bearer tok",
      "content-type": "application/json",
      "x-op": "op",
      "x-shared": "call-override",
      "x-call": "1",
    });
  });

  it("cancels response body on 204 or expectsBody=false", async () => {
    let cancelled = false;
    const transport = createFetchTransport({
      baseUrl: "https://api.example.test",
      fetch: async () => ({
        ok: true,
        status: 204,
        statusText: "No Content",
        body: {
          cancel: async () => {
            cancelled = true;
          },
        },
        text: async () => "",
      }),
    });

    const out = await transport({
      operation: "del",
      method: "DELETE",
      path: "/items/1",
      status: 204,
      expectsBody: false,
    });
    assert.equal(out, undefined);
    assert.equal(cancelled, true);
  });

  it("throws structured PactumHttpError on JSON error payload and falls back on plain text", async () => {
    const jsonTransport = createFetchTransport({
      baseUrl: "https://api.example.test",
      fetch: async () =>
        new Response(
          JSON.stringify({
            code: "VALIDATION_FAILED",
            reason: "bad input",
            issues: [{ field: "title", code: "TOO_SHORT", reason: "min 3" }],
          }),
          { status: 422, headers: { "content-type": "application/json" } },
        ),
    });

    await assert.rejects(
      () =>
        jsonTransport({
          operation: "create",
          method: "POST",
          path: "/items",
          status: 201,
          expectsBody: true,
        }),
      (err) => {
        assert.ok(err instanceof PactumHttpError);
        assert.equal(err.status, 422);
        assert.equal(err.code, "VALIDATION_FAILED");
        assert.equal(err.reason, "bad input");
        assert.equal(err.issues.length, 1);
        return true;
      },
    );

    const textTransport = createFetchTransport({
      baseUrl: "https://api.example.test",
      fetch: async () => new Response("gateway exploded", { status: 502 }),
    });

    await assert.rejects(
      () =>
        textTransport({
          operation: "get",
          method: "GET",
          path: "/items",
          status: 200,
          expectsBody: true,
        }),
      (err) => {
        assert.ok(err instanceof PactumHttpError);
        assert.equal(err.status, 502);
        assert.equal(err.code, "HTTP_502");
        assert.equal(err.body, "gateway exploded");
        return true;
      },
    );
  });

  it("resolveHttpTransport passes custom transport through unchanged", () => {
    const custom = async () => "ok";
    assert.equal(resolveHttpTransport({ transport: custom }), custom);
  });

  it("throws PactumHttpError when expectsBody is true and server returns 204, empty body, or invalid JSON", async () => {
    for (const [status, body] of [
      [204, null],
      [200, ""],
      [200, "<html>not json</html>"],
    ]) {
      const transport = createFetchTransport({
        baseUrl: "https://api.example.test",
        fetch: async () => new Response(body, { status }),
      });
      await assert.rejects(
        () =>
          transport({
            operation: "get_item",
            method: "GET",
            path: "/items/1",
            status: 200,
            expectsBody: true,
          }),
        (err) => err instanceof PactumHttpError && err.status === status,
      );
    }
  });
});

describe("bindHttpClient", () => {
  it("interpolates path/wildcard params, normalizes headers, forwards query/body/init, and returns undefined on expectsBody=false", async () => {
    const calls = [];
    const client = bindHttpClient(
      {
        transport: async (req, init) => {
          calls.push({ req, init });
          return { ok: true };
        },
      },
      {
        ping: {
          operation: "ping",
          method: "GET",
          path: "/health",
          status: 200,
          expectsBody: true,
          hasInput: false,
        },
        putFile: {
          operation: "put_file",
          method: "PUT",
          path: "/orgs/{org_id}/files/{*filepath}",
          status: 204,
          expectsBody: false,
          hasInput: true,
          segments: [
            { kind: "static", value: "orgs" },
            { kind: "param", name: "org_id", key: "org-id" },
            { kind: "static", value: "files" },
            { kind: "wildcard", name: "filepath", key: "filepath" },
          ],
          hasQuery: true,
          hasHeaders: true,
          hasBody: true,
        },
      },
    );

    assert.deepEqual(await client.ping({ retry: 2 }), { ok: true });
    assert.equal(calls[0].req.path, "/health");
    assert.deepEqual(calls[0].init, { retry: 2 });

    const voidRes = await client.putFile(
      {
        params: { "org-id": "acme", filepath: "docs/my file.txt" },
        query: { overwrite: true },
        headers: { "x-req": 7, "x-none": undefined },
        body: { content: "hello" },
      },
      { retry: 1 },
    );
    assert.equal(voidRes, undefined);
    assert.deepEqual(calls[1].req, {
      operation: "put_file",
      method: "PUT",
      path: "/orgs/acme/files/docs/my%20file.txt",
      status: 204,
      expectsBody: false,
      query: { overwrite: true },
      headers: { "x-req": "7" },
      body: { content: "hello" },
    });
    assert.deepEqual(calls[1].init, { retry: 1 });

    await assert.rejects(
      () => client.putFile({ params: { "org-id": "..", filepath: "a.txt" }, body: {} }),
      /Invalid path parameter/,
    );
  });

  it("returns an empty object when methods map is empty", () => {
    assert.deepEqual(bindHttpClient({ baseUrl: "https://example.test" }, {}), {});
  });
});
