#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

offline_only=false
if [[ "${1:-}" == "--offline-only" ]]; then
  offline_only=true
fi

echo "== cargo test =="
cargo test --workspace --quiet
cargo test -p todos-contract --features server,client --quiet

echo "== cargo clippy =="
cargo clippy --workspace --all-targets -- -D warnings

echo "== pactum & pactum-core feature isolation =="
cargo check -p pactum-core --no-default-features
cargo check -p pactum-core --no-default-features --features json
cargo check -p pactum-core --no-default-features --features msgpack
cargo check -p pactum --no-default-features
cargo check -p pactum --no-default-features --features json
cargo check -p pactum --no-default-features --features msgpack
cargo test -p pactum --no-default-features --features json --quiet
cargo test -p pactum --no-default-features --features msgpack --test msgpack_only --quiet
if cargo tree -p pactum --no-default-features --features msgpack -e normal | grep -q "serde_json"; then
  echo "error: msgpack-only pactum build unexpectedly depends on serde_json" >&2
  exit 1
fi
if cargo tree -p pactum --no-default-features --features json -e normal | grep -q "rmp-serde"; then
  echo "error: json-only pactum build unexpectedly depends on rmp-serde" >&2
  exit 1
fi

echo "== cargo-pactum check =="
cargo run -p cargo-pactum -- check

echo "== build host native artifacts for python & node =="
cargo build -p todos-contract --features uniffi,server --quiet
cp target/debug/libtodos_contract.dylib examples/todos/backend-python/generated/libtodos_contract.dylib 2>/dev/null || \
  cp target/debug/libtodos_contract.so examples/todos/backend-python/generated/libtodos_contract.so

cargo build -p peer-chat-node --quiet
if [[ "$(uname -s)" == "Darwin" ]]; then
  cp target/debug/libpeer_chat_node.dylib examples/peer-chat/bindings-node/peer-chat-node.darwin-arm64.node 2>/dev/null || true
fi

echo "== todos python (FastAPI TestClient) =="
(cd examples/todos/backend-python && .venv/bin/python - <<'PY'
import json
from fastapi.testclient import TestClient
import app
client = TestClient(app.app)
oa = client.get("/openapi.json")
assert oa.status_code == 200 and "/api/users" in oa.json()["paths"], oa.text
ok = client.post("/api/users", content=json.dumps({"email":"Ada@Example.com","displayName":"Ada"}))
assert ok.status_code == 201 and ok.json()["email"] == "ada@example.com", ok.text
dup = client.post("/api/users", content=json.dumps({"email":"  ADA@example.com ","displayName":"Ada 2"}))
assert dup.status_code == 422 and dup.json()["code"] == "EMAIL_TAKEN", dup.text
bad = client.post(f"/api/users/{ok.json()['id']}/todos", content=json.dumps({"title":"Ship","priority":"high","notes":""}))
assert bad.status_code == 422 and bad.json()["code"] == "DUE_DATE_REQUIRED", bad.text
import contract as todos_mod
assert not hasattr(todos_mod.contract, "encode_create_user_body_client_host"), "client scope should be stripped"
draft = todos_mod.contract.validate_todo_draft("  Ship ", "high", "2026-12-01", "  notes ")
assert draft.title == "Ship" and draft.notes == "notes", draft
urgency = todos_mod.contract.evaluate_todo_urgency("high", "2026-11-01", "2026-11-27", False)
assert urgency.is_overdue and urgency.score == 100 and urgency.label == "overdue", urgency
print("todos ok")
PY
)

echo "== typecheck node, openapi-client, ts-client, and react wasm2 frontends =="
(cd examples/peer-chat/backend-node && npx tsc --noEmit)
./examples/todos/frontend-react/node_modules/.bin/tsc -p examples/contacts/client-openapi/tsconfig.json --noEmit
./examples/todos/frontend-react/node_modules/.bin/tsc -p examples/contacts/client-ts/tsconfig.json --noEmit
for app in todos bookmarks group-chat kanban; do
  (cd "examples/$app/frontend-react" && npx tsc --noEmit)
done

if command -v dotnet >/dev/null 2>&1; then
  echo "== kanban aspnet (dotnet build) =="
  dotnet build examples/kanban/backend-aspnet/KanbanBackend.csproj --nologo -v quiet
fi

if [[ "$offline_only" == "true" ]]; then
  echo "offline verification passed"
  exit 0
fi

echo "== peer-chat node (live WS) =="
(cd examples/peer-chat/backend-node && npm test)

echo "== group-chat axum (live HTTP) =="
cargo build -p group-chat-axum --quiet
rm -f /tmp/pactum-group.sqlite
SQLITE_PATH=/tmp/pactum-group.sqlite PORT=3193 ./target/debug/group-chat-axum >/tmp/pactum-group.log 2>&1 &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT
for _ in 1 2 3 4 5 6 7 8 9 10; do
  curl -sf http://127.0.0.1:3193/openapi.json >/dev/null && break
  sleep 0.2
done
curl -sf -X POST http://127.0.0.1:3193/api/groups -H 'content-type: application/json' --data '{"slug":"general","title":"General","topic":"hi"}' >/dev/null
kill "$pid" || true
wait "$pid" || true
echo "group-chat ok"

echo "== bookmarks go (live HTTP) =="
cargo build -p bookmarks-contract --features uniffi --quiet
(cd examples/bookmarks/backend-go && go build -o /tmp/bookmarks .)
rm -f /tmp/pactum-bookmarks.sqlite
SQLITE_PATH=/tmp/pactum-bookmarks.sqlite PORT=3194 /tmp/bookmarks >/tmp/pactum-bookmarks.log 2>&1 &
pid=$!
code=""
for _ in 1 2 3 4 5 6 7 8 9 10; do
  code=$(curl -s -o /tmp/pactum-bm -w '%{http_code}' -X POST http://127.0.0.1:3194/api/bookmarks -H 'content-type: application/json' --data '{"url":"http://nope","title":"x","tags":["a"],"rating":3}' || true)
  if [ "$code" = "422" ]; then
    break
  fi
  sleep 0.2
done
oa_code=$(curl -s -o /dev/null -w '%{http_code}' http://127.0.0.1:3194/openapi.json || true)
kill "$pid" || true
wait "$pid" || true
test "$code" = "422"
test "$oa_code" = "200"
grep -q "INVALID_URL" /tmp/pactum-bm
echo "bookmarks ok"

echo "== contacts zero-WASM OpenAPI consumer (live HTTP) =="
cargo build -p contacts-axum --quiet
rm -f /tmp/pactum-contacts.sqlite
SQLITE_PATH=/tmp/pactum-contacts.sqlite PORT=3195 ./target/debug/contacts-axum >/tmp/pactum-contacts.log 2>&1 &
pid=$!
for _ in 1 2 3 4 5 6 7 8 9 10; do
  curl -sf http://127.0.0.1:3195/openapi.json >/dev/null && break
  sleep 0.2
done
CONTACTS_URL=http://127.0.0.1:3195 node examples/contacts/client-openapi/client.test.ts
./examples/todos/frontend-react/node_modules/.bin/tsc -p packages/pactum-client/tsconfig.build.json
created_ts_link=false
if [ ! -e examples/contacts/client-ts/node_modules/@pactum/client ]; then
  mkdir -p examples/contacts/client-ts/node_modules/@pactum
  ln -s "$root/packages/pactum-client" examples/contacts/client-ts/node_modules/@pactum/client
  created_ts_link=true
fi
CONTACTS_URL=http://127.0.0.1:3195 node examples/contacts/client-ts/client.test.mjs
if [ "$created_ts_link" = "true" ]; then
  rm -rf examples/contacts/client-ts/node_modules
fi
kill "$pid" || true
wait "$pid" || true

echo "all examples verified!"
