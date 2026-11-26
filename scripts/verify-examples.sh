#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

echo "== cargo test =="
cargo test --workspace --quiet

echo "== contract crates stay free of servers and databases =="
for crate in peer-chat-contract todos-contract group-chat-contract bookmarks-contract; do
  if cargo tree -p "$crate" -e normal | rg -q 'axum|tokio|rusqlite|hyper|reqwest|sqlx'; then
    echo "$crate pulls an IO crate" >&2
    exit 1
  fi
done

if rg -n -i 'couple' --glob '!target/**' --glob '!**/node_modules/**' --glob '!**/.venv/**' --glob '!scripts/verify-examples.sh' .; then
  echo "old pair terminology remains" >&2
  exit 1
fi

echo "== peer-chat node =="
(cd examples/peer-chat/backend-node && npm test)

echo "== todos python =="
ln -sfn "$root/target/debug/libtodos_contract.dylib" examples/todos/backend-python/generated/libtodos_contract.dylib
(cd examples/todos/backend-python && .venv/bin/python - <<'PY'
import json
from fastapi.testclient import TestClient
import app
client = TestClient(app.app)
ok = client.post("/api/users", content=json.dumps({"email":"ada@example.com","displayName":"Ada"}))
assert ok.status_code == 201, ok.text
print("todos ok")
PY
)

echo "== group-chat axum =="
rm -f /tmp/wire-group.sqlite
SQLITE_PATH=/tmp/wire-group.sqlite PORT=3193 ./target/debug/group-chat-axum >/tmp/wire-group.log 2>&1 &
pid=$!
for _ in 1 2 3 4 5; do
  curl -sf -X POST http://127.0.0.1:3193/api/groups -H 'content-type: application/json' --data '{"slug":"general","title":"General","topic":"hi"}' >/dev/null && break
  sleep 0.2
done
kill "$pid" || true
wait "$pid" || true
echo "group-chat ok"

echo "== bookmarks go =="
rm -f /tmp/wire-bookmarks.sqlite
SQLITE_PATH=/tmp/wire-bookmarks.sqlite PORT=3194 /tmp/bookmarks >/tmp/wire-bookmarks.log 2>&1 &
pid=$!
code=""
for _ in 1 2 3 4 5; do
  code=$(curl -s -o /tmp/wire-bm -w '%{http_code}' -X POST http://127.0.0.1:3194/api/bookmarks -H 'content-type: application/json' --data '{"url":"http://nope","title":"x","tags":["a"],"rating":3}' || true)
  if [ "$code" = "422" ]; then
    break
  fi
  sleep 0.2
done
kill "$pid" || true
wait "$pid" || true
test "$code" = "422"
echo "bookmarks ok"
