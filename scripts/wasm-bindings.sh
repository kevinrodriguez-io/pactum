#!/usr/bin/env bash
# Rebuild the contract BoltFFI WASM + TypeScript package staged in src/generated.
# dev: cargo's debug profile, so panic traces and names stay in the module.
# build: release profile with wasm-opt -Oz via BoltFFI.
set -euo pipefail

mode="${1:-dev}"
if [[ "$mode" != "dev" && "$mode" != "build" ]]; then
  echo "usage: wasm-bindings.sh dev|build" >&2
  exit 1
fi

app_dir="$(pwd)"
example="$(basename "$(cd .. && pwd)")"
root="$(cd "$(dirname "$0")/.." && pwd)"
crate="${example}-contract"

extra_args=()
if [[ "$example" == "todos" ]]; then
  extra_args+=(--features client)
fi
if [[ "$mode" == "build" ]]; then
  extra_args+=(--release)
fi

cargo run --manifest-path "$root/Cargo.toml" -p cargo-pactum -- \
  bindgen --lang wasm --crate "$crate" --dir "$root" --out "$app_dir/src/generated" "${extra_args[@]}"
