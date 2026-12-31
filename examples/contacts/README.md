# Contacts Example (Rust Axum `pactum-axum` + `pactum-client` + OpenAPI 3.1)

Demonstrates **zero-WASM consumption** backed by a compile-time typed Rust Axum host (`pactum-axum`), including both:
- **`client-ts/`**: Generated transport-agnostic typed TypeScript HTTP client backed by `pactum-client`.
- **`client-openapi/`**: Static OpenAPI 3.1 consumer resolving routes by `operationId` and handling structured `422` `FieldIssue` errors.

## Key Files

- `contract/` (`contacts-contract`): Wire models, rules, `Endpoint` routes, and OpenAPI 3.1 spec generation.
- `backend-axum/`: Axum 0.8 host binding `ops::ListContacts`, `ops::CreateContact`, and `ops::DeleteContact` via `pactum_route`, `OpInput`, and `pactum_openapi("/openapi.json", ...)`.
- `client-ts/`: Generated `client.generated.ts` (`npm run generate`) + `node client.test.mjs`.
- `client-openapi/`: Checked-in `openapi.json` + zero-WASM client & test.

## Run Locally

1. Start the Axum backend (default `http://127.0.0.1:3105`, override with `PORT` and `SQLITE_PATH`):
   ```bash
   SQLITE_PATH=/tmp/contacts.sqlite PORT=3105 cargo run -p contacts-axum
   ```
   OpenAPI 3.1 is served at `http://127.0.0.1:3105/openapi.json`.
2. Regenerate or test the typed TypeScript client:
   ```bash
   cd examples/contacts/client-ts
   npm install
   npm run generate
   CONTACTS_URL=http://127.0.0.1:3105 npm test
   ```
3. Verify the full end-to-end integration suite from the repo root:
   ```bash
   bash scripts/verify-examples.sh
   ```
