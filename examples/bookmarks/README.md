# Bookmarks Example (Node.js Shared WASM + SQLite + React WASM)

Demonstrates **HTTP** endpoints, `/openapi.json`, direct `#[boltffi::export]` pure functions (`bookmark_domain`), and **one shared BoltFFI WASM package** reused by both a React browser frontend and a zero-dependency Node.js backend (`node:http` + `node:sqlite`).

## Key Files

- `contract/` (`bookmarks-contract`): Wire models, rules, `Endpoint` routes, and direct `#[boltffi::export] pub fn bookmark_domain`.
- `backend-node/server.mjs`: Zero-dependency Node.js host importing `../frontend-react/src/generated/bookmarks_contract_node.js` (see [backend-node/README.md](backend-node/README.md)).
- `frontend-react/`: React + Vite app sharing the exact same generated WASM directory.

## Regenerate Bindings

```bash
bash scripts/generate-bindings.sh
```

## Run Locally

1. Install frontend dependencies (`@boltffi/runtime` is also used by the Node.js server):
   ```bash
   cd examples/bookmarks/frontend-react
   npm install
   ```
2. Start the Node.js backend (default `http://127.0.0.1:3104`, override with `PORT` and `SQLITE_PATH`):
   ```bash
   node examples/bookmarks/backend-node/server.mjs
   ```
3. Start the React + Vite frontend (`http://127.0.0.1:4104`):
   ```bash
   cd examples/bookmarks/frontend-react
   npm run dev
   ```
