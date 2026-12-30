# Bookmarks Node.js backend

Zero-dependency HTTP host (`node:http` + `node:sqlite`) sharing the exact same BoltFFI WASM package generated for `examples/bookmarks/frontend-react` (`../frontend-react/src/generated/bookmarks_contract_node.js`).

## Run

Ensure `examples/bookmarks/frontend-react` dependencies (`@boltffi/runtime`) are installed, then start the server on `http://127.0.0.1:3104`:

```bash
node examples/bookmarks/backend-node/server.mjs
```

Environment variables:
- `PORT` (default `3104`)
- `SQLITE_PATH` (default `:memory:`)
