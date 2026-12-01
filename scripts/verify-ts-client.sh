#!/usr/bin/env bash
# Typecheck, build, and test @pactum/client, then generate and verify real
# workspace contract clients end-to-end against it.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

offline_flag=""
if [[ "${1:-}" == "--offline" ]]; then
  offline_flag="--offline"
fi

pkg_dir="$root/packages/pactum-client"
gen_dir="$pkg_dir/.e2e-generated"
dist_dir="$pkg_dir/.e2e-dist"

if [[ -x "$pkg_dir/node_modules/.bin/tsc" ]]; then
  TSC="$pkg_dir/node_modules/.bin/tsc"
elif [[ -x "$root/examples/todos/frontend-react/node_modules/.bin/tsc" ]]; then
  TSC="$root/examples/todos/frontend-react/node_modules/.bin/tsc"
elif command -v tsc >/dev/null 2>&1; then
  TSC="$(command -v tsc)"
else
  echo "error: tsc not found; run 'npm install' in packages/pactum-client" >&2
  exit 1
fi

cleanup() {
  rm -rf "$gen_dir" "$dist_dir"
}
trap cleanup EXIT

echo "=== Typecheck, build & unit test @pactum/client ==="
"$TSC" -p "$pkg_dir/tsconfig.json" --noEmit
"$TSC" -p "$pkg_dir/tsconfig.build.json"
node --test "$pkg_dir/test/http.test.mjs" "$pkg_dir/test/ws.test.mjs"

echo "=== Generate real contract clients ==="
rm -rf "$gen_dir" "$dist_dir"
mkdir -p "$gen_dir" "$dist_dir"

cargo_ts() {
  # shellcheck disable=SC2086
  cargo run -q -p cargo-pactum $offline_flag -- ts $offline_flag "$@"
}

cargo_ts -p todos-contract --client --out "$gen_dir/todos-client.ts"
cargo_ts -p peer-chat-contract --client --out "$gen_dir/peer-chat-client.ts"
cargo_ts -p peer-chat-contract --out "$gen_dir/peer-chat-types.d.ts"
cargo_ts -p peer-chat-contract --client --types-import ./peer-chat-types --out "$gen_dir/peer-chat-split.ts"
cargo_ts -p group-chat-contract --client --out "$gen_dir/group-chat-client.ts"
cargo_ts -p group-chat-contract --out "$gen_dir/group-chat-types.d.ts"
cargo_ts -p group-chat-contract --client --types-import ./group-chat-types --out "$gen_dir/group-chat-split.ts"
cargo_ts -p kanban-contract --client --out "$gen_dir/kanban-client.ts"

echo "=== Strict typecheck generated clients against @pactum/client ==="
"$TSC" -p "$pkg_dir/test/tsconfig.e2e.json"

echo "=== Emit & run Node.js end-to-end tests ==="
cargo_ts -p todos-contract --client --runtime-import ../dist/index.js --out "$gen_dir/todos-e2e.ts"
cargo_ts -p group-chat-contract --client --runtime-import ../dist/index.js --out "$gen_dir/group-chat-e2e.ts"
"$TSC" -p "$pkg_dir/test/tsconfig.e2e-emit.json"
node --test "$pkg_dir/test/e2e.test.mjs"

echo "=== Verify examples/contacts/client-ts is up to date & typechecks ==="
cargo_ts -p contacts-contract --client --out "$gen_dir/contacts-client.ts"
diff -u "$root/examples/contacts/client-ts/client.generated.ts" "$gen_dir/contacts-client.ts"
"$TSC" -p "$root/examples/contacts/client-ts/tsconfig.json" --noEmit

echo "TS_CLIENT_VERIFY_OK"
