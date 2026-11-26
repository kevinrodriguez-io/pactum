#!/usr/bin/env bash
# Rebuild the contract wasm staged next to the generated TypeScript.
# dev: cargo's debug profile, so panic traces and names stay in the module.
# build: the workspace `wasm` profile, then wasm-opt.
set -euo pipefail

mode="${1:-dev}"
if [[ "$mode" != "dev" && "$mode" != "build" ]]; then
  echo "usage: wasm-bindings.sh dev|build" >&2
  exit 1
fi

if [[ "$mode" == "build" ]]; then
  npx ubrn build wasm2 --config ubrn.config.yaml --profile wasm
  shopt -s nullglob
  for file in src/generated/*.wasm; do
    wasm-opt -Oz --enable-bulk-memory --enable-sign-ext --enable-nontrapping-float-to-int "$file" -o "$file.opt"
    mv "$file.opt" "$file"
  done
else
  npx ubrn build wasm2 --config ubrn.config.yaml
fi
