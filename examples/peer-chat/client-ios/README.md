# Peer chat iOS

SwiftUI client. Outgoing commands go through `encodePeerCommandHost` in the generated BoltFFI Swift bindings, so the phone runs the same Rust validation as the Node server.

```bash
cargo pactum bindgen --lang swift --crate peer-chat-contract \
  --out examples/peer-chat/client-ios/PeerChat/Generated
cargo build -p peer-chat-contract --features boltffi \
  --target aarch64-apple-ios --target aarch64-apple-ios-sim
cd examples/peer-chat/client-ios
xcodebuild -project PeerChat.xcodeproj -scheme PeerChat \
  -destination 'platform=iOS Simulator,name=iPhone 16' build
```

Open `PeerChat.xcodeproj` and run it. The simulator uses `ws://127.0.0.1:3101`.
