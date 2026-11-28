#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

ext="dylib"
if [[ "$(uname -s)" == "Linux" ]]; then
  ext="so"
fi

echo "== build uniffi contract cdylibs =="
cargo build \
  -p peer-chat-contract \
  -p todos-contract \
  -p bookmarks-contract \
  -p group-chat-contract \
  -p kanban-contract \
  --features uniffi

echo "== python: todos =="
rm -f examples/todos/backend-python/generated/*.dylib examples/todos/backend-python/generated/*.so
cargo run -p uniffi-bindgen --bin uniffi-bindgen -- generate \
  --language python \
  --crate todos_contract \
  --out-dir examples/todos/backend-python/generated \
  "target/debug/libtodos_contract.$ext"
cp "target/debug/libtodos_contract.$ext" "examples/todos/backend-python/generated/libtodos_contract.$ext"

echo "== go: bookmarks =="
# Preserve library.go with custom #cgo LDFLAGS
cargo run -p uniffi-bindgen --bin uniffi-bindgen-go -- \
  --crate bookmarks_contract \
  --out-dir examples/bookmarks/backend-go/internal \
  "target/debug/libbookmarks_contract.$ext"

echo "== csharp: kanban =="
mkdir -p examples/kanban/backend-aspnet/Generated examples/kanban/backend-aspnet/native
cargo run -p uniffi-bindgen --bin uniffi-bindgen-cs -- \
  --library \
  --crate kanban_contract \
  --no-format \
  --out-dir examples/kanban/backend-aspnet/Generated \
  "target/debug/libkanban_contract.$ext"
cp "target/debug/libkanban_contract.$ext" "examples/kanban/backend-aspnet/native/libkanban_contract.$ext"

echo "== swift & kotlin: peer-chat =="
cargo run -p uniffi-bindgen --bin uniffi-bindgen-swift -- \
  --swift-sources --headers \
  "target/debug/libpeer_chat_contract.$ext" \
  examples/peer-chat/client-ios/PeerChat/Generated

cargo run -p uniffi-bindgen --bin uniffi-bindgen -- generate \
  --language kotlin \
  --crate peer_chat_contract \
  --out-dir examples/peer-chat/client-android/app/src/main/java \
  "target/debug/libpeer_chat_contract.$ext"

echo "== swift & kotlin: group-chat =="
cargo run -p uniffi-bindgen --bin uniffi-bindgen-swift -- \
  --swift-sources --headers \
  "target/debug/libgroup_chat_contract.$ext" \
  examples/group-chat/client-swiftui/Generated

cargo run -p uniffi-bindgen --bin uniffi-bindgen -- generate \
  --language kotlin \
  --crate group_chat_contract \
  --out-dir examples/group-chat/client-kotlin/generated \
  "target/debug/libgroup_chat_contract.$ext"

echo "== node napi: peer-chat =="
cargo build -p peer-chat-node
if [[ "$(uname -s)" == "Darwin" ]]; then
  arch="$(uname -m)"
  if [[ "$arch" == "arm64" ]]; then
    cp target/debug/libpeer_chat_node.dylib examples/peer-chat/bindings-node/peer-chat-node.darwin-arm64.node
  else
    cp target/debug/libpeer_chat_node.dylib examples/peer-chat/bindings-node/peer-chat-node.darwin-x64.node
  fi
else
  cp target/debug/libpeer_chat_node.so "examples/peer-chat/bindings-node/peer-chat-node.linux-$(uname -m)-gnu.node" || true
fi

echo "== wasm2 react frontends =="
for app in todos bookmarks group-chat kanban; do
  (cd "examples/$app/frontend-react" && npm run bindings:release)
done

echo "bindings generated successfully"
