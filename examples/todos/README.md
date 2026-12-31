# Todos Example (Python FastAPI C-ext + Async Scope + React WASM)

Demonstrates **split isomorphic builds** (`--features server` vs `--features client`), **host-resolved async validation** (`SqliteUserStore` implementing `UserStore` for `scope(server, ...)`), **shared business logic** (`evaluate_todo_urgency`, `validate_todo_draft`), and **typed `Endpoint` routing** (`route_of`) across Python FastAPI (CPython C-extension wheel) and React (BoltFFI WASM).

## Key Files

- `contract/` (`todos-contract`): Models, `UserStore` resolver trait (`feature = "server"`), `CreateUserBody` (`server` & `client` scopes), and `src/logic.rs` pure helpers.
- `backend-python/`: FastAPI + SQLite host (`app.py`, `handlers/create_user.py` with `SqliteUserStore`, serves `/openapi.json`).
- `frontend-react/`: React + Vite app built with `--features client` so server traits never enter the WASM bundle.

## Regenerate Bindings

```bash
bash scripts/generate-bindings.sh
```

Install the generated Python wheel into your virtualenv:

```bash
pip install --force-reinstall --no-deps --no-index examples/todos/backend-python/generated/wheelhouse/todos_contract-*.whl
```

## Run Locally

1. Start the FastAPI backend on port `3102`:
   ```bash
   cd examples/todos/backend-python
   pip install -r requirements.txt
   uvicorn app:app --host 127.0.0.1 --port 3102
   ```
2. Start the React + Vite frontend (`http://127.0.0.1:4102`):
   ```bash
   cd examples/todos/frontend-react
   npm install
   npm run dev
   ```
3. Run scoped contract tests in Rust:
   ```bash
   cargo test -p todos-contract --features boltffi,server,client
   ```
