#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

echo "== build cargo-pactum CLI =="
cargo build -p cargo-pactum --bin cargo-pactum

echo "== clear stale Python native libs =="
rm -f examples/todos/backend-python/generated/*.dylib examples/todos/backend-python/generated/*.so

echo "== generate all configured bindings via pactum.toml =="
./target/debug/cargo-pactum pactum bindgen --all

echo "bindings generated successfully"
