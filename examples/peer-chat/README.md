# Peer Chat Example (Node.js BoltFFI WASM + Android Kotlin + iOS SwiftUI)

Demonstrates **WebSocket** commands/events and **shared pure business logic** (`validate_direct_message`, `extract_mentions`) running identically on a Node.js Express + `ws` server (via BoltFFI WASM), Android (Jetpack Compose, direct JNI), and iOS (SwiftUI).

## Key Files

- `contract/` (`peer-chat-contract`): Command/reply/event enums, `src/logic.rs` pure helpers, and snapshot tests (`tests/roundtrip.rs`).
- `backend-node/`: Express 5 + `ws` server importing `generated/peer_chat_contract_node.js` (`PORT=3101`).
- `client-android/`: Jetpack Compose app using direct JNI bindings (see [client-android/README.md](client-android/README.md)).
- `client-ios/`: SwiftUI app using generated Swift BoltFFI bindings (see [client-ios/README.md](client-ios/README.md)).

## Regenerate Bindings

```bash
bash scripts/generate-bindings.sh
```

For Android native `.so` libraries (`boltffi pack android`), follow [client-android/README.md](client-android/README.md). For iOS XCFramework/device builds, follow [client-ios/README.md](client-ios/README.md).

## Run Locally

1. Start the Node.js WebSocket backend (`http://127.0.0.1:3101` / `ws://127.0.0.1:3101`):
   ```bash
   cd examples/peer-chat/backend-node
   npm install
   npm start
   ```
2. Run the Android client (`ws://10.0.2.2:3101` on emulator) or iOS Simulator client (`ws://127.0.0.1:3101`).
