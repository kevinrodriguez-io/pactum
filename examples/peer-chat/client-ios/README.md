# Peer chat iOS

SwiftUI client. Outgoing commands go through `encodePeerCommandHost` in the generated UniFFI Swift, so the phone runs the same Rust validation as the Node server.

```bash
cargo build -p peer-chat-contract --features uniffi \
  --target aarch64-apple-ios --target aarch64-apple-ios-sim
cargo run -q --manifest-path uniffi-bindgen/Cargo.toml --bin uniffi-bindgen-swift -- \
  target/debug/libpeer_chat_contract.dylib \
  examples/peer-chat/client-ios/PeerChat/Generated \
  --swift-sources --headers
cd examples/peer-chat/client-ios
xcodebuild -project PeerChat.xcodeproj -scheme PeerChat \
  -destination 'platform=iOS Simulator,name=iPhone 16' build
```

Open `PeerChat.xcodeproj` and run it. The simulator uses `ws://127.0.0.1:3101`.
