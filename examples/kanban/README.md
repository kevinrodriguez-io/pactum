# Kanban Board Example (ASP.NET Core + SQLite + React WASM2)

Combines **HTTP** (`GET/POST /api/cards`, `DELETE /api/cards/{id}`), **WebSocket** commands (`MoveCard`, `AssignCard`), and live **WebSocket push notifications** (`CardCreated`, `CardUpdated`, `CardDeleted`) backed by a single transport-free Rust contract (`kanban-contract`).

## Regenerate Bindings

```bash
bash scripts/generate-bindings.sh
```

This generates:
- **C# UniFFI bindings** into `examples/kanban/backend-aspnet/Generated/` (`uniffi-bindgen-cs`) and copies `libkanban_contract` into `examples/kanban/backend-aspnet/native/`.
- **React WASM2 bindings** into `examples/kanban/frontend-react/src/generated/`.

## Run Locally

1. Start the **ASP.NET Core** backend (requires .NET 8 SDK):
   ```bash
   cd examples/kanban/backend-aspnet
   PORT=3106 SQLITE_PATH=/tmp/kanban.sqlite dotnet run
   ```
2. Start the **React + Vite** client in another terminal:
   ```bash
   cd examples/kanban/frontend-react
   npm run dev
   ```
   Open `http://127.0.0.1:4106` in two browser tabs: creating or deleting a card sends HTTP requests and broadcasts live WebSocket notifications across all open tabs, while moving or assigning cards sends `BoardCommand` JSON frames over `/ws/board`.
