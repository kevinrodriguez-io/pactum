# Kanban Board Example (ASP.NET Core + SQLite + React WASM2)

Combines **HTTP** (`GET/POST /api/cards`, `DELETE /api/cards/{id}`), **WebSocket** commands (`MoveCard`, `AssignCard`), live **WebSocket push notifications** (`CardCreated`, `CardUpdated`, `CardDeleted`), and **shared domain logic outside the contract** (`examples/kanban/logic`, `kanban-logic`) backed by a single transport-free Rust workspace.

## Shared Business Logic (`kanban-logic`)

`examples/kanban/logic` lives **outside** `pactum::contract!` and defines pure, zero-IO Kanban policies reused identically by `kanban-contract`, ASP.NET Core (C# UniFFI), and React (WASM2):

- **WIP limit (`DOING_WIP_LIMIT = 3`):** `wip_remaining(doing_count)` computes open capacity and blocks creating or moving a 4th card into `doing` (`WIP_LIMIT_REACHED`).
- **Ownership policy:** Cards created in or moved to `doing` require an assignee (`ASSIGNEE_REQUIRED`).
- **Workflow state machine:** Cards cannot skip `doing` by moving directly from `todo` to `done` (`SKIP_DOING`). `allowed_next_columns` drives valid React move buttons while `validate_card_move` enforces the exact same rule on the ASP.NET Core WebSocket server.
- **Live client-side draft validation:** `validate_card_draft` runs in-memory on React form edits before any HTTP request is sent.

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
