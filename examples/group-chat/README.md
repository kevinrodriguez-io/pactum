# Group Chat Example (Rust Axum + React WASM + Kotlin + SwiftUI)

Demonstrates **HTTP + WebSocket** contracts (`Endpoint::ListGroups`, `/openapi.json`, `/ws/groups/{slug}`) shared across a Rust Axum backend and **three native/web clients** (React WASM, Kotlin Desktop/Compose, and SwiftUI).

## Key Files

- `contract/` (`group-chat-contract`): Models, commands (`GroupCommand`), server frames (`GroupServerFrame`), events (`GroupEvent`), and typed `Endpoint` routes.
- `backend-axum/`: Axum 0.8 + SQLite host binding `Endpoint::ListGroups.path()` and serving `/openapi.json` and `/ws/groups/{slug}`.
- `frontend-react/`: React + Vite app consuming BoltFFI WASM bindings.
- `client-kotlin/GroupChatWindow.kt`: Kotlin OkHttp WebSocket client using BoltFFI bindings.
- `client-swiftui/GroupChatModel.swift`: SwiftUI `URLSessionWebSocketTask` client using BoltFFI bindings.

## Regenerate Bindings

```bash
bash scripts/generate-bindings.sh
```

## Run Locally

1. Start the Axum backend (default `http://127.0.0.1:3103`, override with `PORT` and `SQLITE_PATH`):
   ```bash
   SQLITE_PATH=/tmp/group-chat.sqlite PORT=3103 cargo run -p group-chat-axum
   ```
2. Start the React + Vite frontend (`http://127.0.0.1:4103`):
   ```bash
   cd examples/group-chat/frontend-react
   npm install
   npm run dev
   ```
3. Kotlin and SwiftUI clients connect to `ws://127.0.0.1:3103/ws/groups/{slug}` using their generated bindings under `client-kotlin/generated/` and `client-swiftui/Generated/`.
