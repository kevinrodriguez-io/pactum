import assert from "node:assert/strict";
import { createClient, PactumHttpError } from "./client.generated.ts";

const baseUrl = process.env.CONTACTS_URL ?? "http://127.0.0.1:3195";
const client = createClient({ baseUrl });

// 1. Server normalizes handle, fullName, and tags via Rust contract.
const created = await client.createContact({
  body: {
    handle: "  Ada_99 ",
    fullName: "  Ada Lovelace ",
    reachAt: "ada@example.com",
    tags: [" Rust ", "open-source"],
  },
});
assert.equal(created.handle, "ada_99");
assert.equal(created.fullName, "Ada Lovelace");
assert.deepEqual(created.tags, ["rust", "open-source"]);

// 2. Listing returns the normalized record.
const list = await client.listContacts();
assert.equal(list.contacts.length, 1);

// 3. Invalid payload returns structured 422 PactumHttpError with FieldIssues from Rust.
await assert.rejects(
  () =>
    client.createContact({
      body: {
        handle: "ada",
        fullName: "placeholder",
        reachAt: "bad-contact",
        tags: ["ok"],
      },
    }),
  (err: unknown) => {
    if (!(err instanceof PactumHttpError)) return false;
    assert.equal(err.status, 422);
    assert.equal(err.code, "PLACEHOLDER_NAME");
    assert(err.issues.some((v) => v.field === "reachAt" && v.code === "ANY_FAILED"));
    return true;
  },
);

// 4. Delete by typed {id} path parameter.
const deleted = await client.deleteContact({ params: { id: created.id } });
assert.equal(deleted.ok, true);

console.log("contacts @pactum/client generated client ok");
