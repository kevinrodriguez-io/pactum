#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

ext="dylib"
if [[ "$(uname -s)" == "Linux" ]]; then
  ext="so"
fi

echo "== build cargo-pactum CLI =="
cargo build -p cargo-pactum --bin cargo-pactum

echo "== python: todos =="
rm -f examples/todos/backend-python/generated/*.dylib examples/todos/backend-python/generated/*.so
./target/debug/cargo-pactum pactum bindgen --lang python --crate todos-contract --features server --out examples/todos/backend-python/generated

echo "== go: bookmarks =="
# Preserve library.go with custom #cgo LDFLAGS
./target/debug/cargo-pactum pactum bindgen --lang go --crate bookmarks-contract --out examples/bookmarks/backend-go/internal

echo "== csharp: kanban =="
mkdir -p examples/kanban/backend-aspnet/Generated examples/kanban/backend-aspnet/native
cargo build -p kanban-contract --features uniffi
cargo run --manifest-path uniffi-bindgen/Cargo.toml --bin uniffi-bindgen-cs -- \
  --library \
  --crate kanban_contract \
  --no-format \
  --out-dir examples/kanban/backend-aspnet/Generated \
  "target/debug/libkanban_contract.$ext"
cp "target/debug/libkanban_contract.$ext" "examples/kanban/backend-aspnet/native/libkanban_contract.$ext"

echo "== swift & kotlin: peer-chat =="
./target/debug/cargo-pactum pactum bindgen --lang swift --crate peer-chat-contract --out examples/peer-chat/client-ios/PeerChat/Generated
./target/debug/cargo-pactum pactum bindgen --lang kotlin --crate peer-chat-contract --out examples/peer-chat/client-android/app/src/main/java

echo "== swift & kotlin: group-chat =="
./target/debug/cargo-pactum pactum bindgen --lang swift --crate group-chat-contract --out examples/group-chat/client-swiftui/Generated
./target/debug/cargo-pactum pactum bindgen --lang kotlin --crate group-chat-contract --out examples/group-chat/client-kotlin/generated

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
