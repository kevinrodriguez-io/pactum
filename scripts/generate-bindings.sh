#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

echo "== build cargo-pactum CLI =="
cargo build -p cargo-pactum --bin cargo-pactum

echo "== generate all configured BoltFFI bindings via pactum.toml =="
py_args=()
if [[ -x "$root/examples/todos/backend-python/.venv/bin/python" ]]; then
  py_args=(--python "$root/examples/todos/backend-python/.venv/bin/python")
fi
./target/debug/cargo-pactum pactum bindgen --all "${py_args[@]}"

if [[ -x "$root/examples/todos/backend-python/.venv/bin/pip" ]]; then
  echo "== install generated todos_contract wheel into .venv =="
  "$root/examples/todos/backend-python/.venv/bin/pip" install --force-reinstall --no-deps --no-index \
    "$root"/examples/todos/backend-python/generated/wheelhouse/todos_contract-*.whl
fi

echo "bindings generated successfully"
