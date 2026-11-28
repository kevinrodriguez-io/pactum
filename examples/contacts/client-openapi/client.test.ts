import assert from "node:assert/strict";
import { ContactsClient, ApiValidationError } from "./client.ts";

const baseUrl = process.env.CONTACTS_URL ?? "http://127.0.0.1:3195";

const client = await ContactsClient.discover(baseUrl);

// 1. Server normalizes handle, fullName, and tags via Rust contract.
const created = await client.createContact({
  handle: "  Ada_99 ",
  fullName: "  Ada Lovelace ",
  reachAt: "ada@example.com",
  tags: [" Rust ", "open-source"],
});
assert.equal(created.handle, "ada_99");
assert.equal(created.fullName, "Ada Lovelace");
assert.deepEqual(created.tags, ["rust", "open-source"]);

// 2. Listing returns the normalized record.
const list = await client.listContacts();
assert.equal(list.contacts.length, 1);

// 3. Invalid payload returns structured 422 FieldViolations from Rust.
await assert.rejects(
  () =>
    client.createContact({
      handle: "ada",
      fullName: "placeholder",
      reachAt: "bad-contact",
      tags: ["ok"],
    }),
  (err: unknown) => {
    if (!(err instanceof ApiValidationError)) return false;
    assert.equal(err.code, "PLACEHOLDER_NAME");
    assert(err.violations.some((v) => v.field === "reachAt" && v.code === "ANY_FAILED"));
    return true;
  },
);

// 4. Delete by discovered {id} route.
const deleted = await client.deleteContact(created.id);
assert.equal(deleted.ok, true);

console.log("contacts zero-WASM OpenAPI client ok");
