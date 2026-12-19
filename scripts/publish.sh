#!/usr/bin/env bash
# Publish all pactum crates to crates.io in topological dependency order.
# Automatically skips already-published crate versions and waits/retries on HTTP 429 rate limits.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

CRATES=(
  "pactum-syntax"
  "pactum-annotations-macros"
  "pactum-annotations"
  "pactum-core"
  "pactum-macros"
  "pactum"
  "pactum-axum"
  "cargo-pactum"
)

print_usage() {
  cat <<'EOF'
Usage:
  bash scripts/publish.sh [options]

Options:
  --from <crate>   Start publishing from <crate> in topological order
  --dry-run        Verify packaged file manifests & leaf tarball without uploading
  --offline        Pass --offline during --dry-run
  --allow-dirty    Pass --allow-dirty to cargo publish
  -h, --help       Show this help message
EOF
}

dry_run=false
offline_flag=""
allow_dirty_flag=""
from_crate=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --dry-run)
      dry_run=true
      shift
      ;;
    --offline)
      offline_flag="--offline"
      shift
      ;;
    --allow-dirty)
      allow_dirty_flag="--allow-dirty"
      shift
      ;;
    --from)
      if [[ $# -lt 2 || -z "${2:-}" ]]; then
        echo "error: --from requires a crate name" >&2
        exit 1
      fi
      from_crate="$2"
      shift 2
      ;;
    -h|--help)
      print_usage
      exit 0
      ;;
    *)
      echo "error: unknown argument \`$1\`" >&2
      print_usage >&2
      exit 1
      ;;
  esac
done

start_idx=0
if [[ -n "$from_crate" ]]; then
  found=false
  for i in "${!CRATES[@]}"; do
    if [[ "${CRATES[$i]}" == "$from_crate" ]]; then
      start_idx="$i"
      found=true
      break
    fi
  done
  if [[ "$found" != "true" ]]; then
    echo "error: unknown crate \`$from_crate\`. Valid crates: ${CRATES[*]}" >&2
    exit 1
  fi
fi

if [[ "$dry_run" == "true" ]]; then
  echo "== Dry-run: verifying packaged file manifests for all ${#CRATES[@]} crates =="
  for ((i = start_idx; i < ${#CRATES[@]}; i++)); do
    pkg="${CRATES[$i]}"
    echo "-> cargo package --list -p $pkg"
    cargo package --list -p "$pkg" --allow-dirty >/dev/null
  done
  echo "-> full tarball build & verify on leaf crate pactum-syntax"
  cargo package -p pactum-syntax --allow-dirty ${offline_flag:+"$offline_flag"}
  echo "dry-run packaging passed!"
  exit 0
fi

compute_wait_seconds() {
  local output="$1"
  local ts=""
  ts="$(printf '%s\n' "$output" | sed -n 's/.*Please try again after \([A-Za-z0-9,: ]*GMT\).*/\1/p' | head -n1)"
  if [[ -n "$ts" ]] && command -v python3 >/dev/null 2>&1; then
    python3 - "$ts" <<'PY' || echo "605"
import sys, time
from email.utils import parsedate_to_datetime
try:
    target = parsedate_to_datetime(sys.argv[1]).timestamp()
    wait = int(target - time.time()) + 5
    print(max(15, wait))
except Exception:
    print(605)
PY
  else
    echo "605"
  fi
}

publish_one() {
  local pkg="$1"
  local max_attempts=3
  local attempt=1
  while [[ "$attempt" -le "$max_attempts" ]]; do
    local output=""
    local status=0
    set +e
    output="$(cargo publish -p "$pkg" ${allow_dirty_flag:+"$allow_dirty_flag"} 2>&1)"
    status=$?
    set -e
    printf '%s\n' "$output"

    if [[ "$status" -eq 0 ]]; then
      return 0
    fi

    if printf '%s' "$output" | grep -qiE "already uploaded|already exists"; then
      echo "-> $pkg is already published at this version; skipping."
      return 2
    fi

    if printf '%s' "$output" | grep -qi "429 Too Many Requests"; then
      if [[ "$attempt" -lt "$max_attempts" ]]; then
        local wait_secs
        wait_secs="$(compute_wait_seconds "$output")"
        echo "-> Rate limited (429) on $pkg. Waiting ${wait_secs}s before retry ($attempt/$max_attempts)..."
        sleep "$wait_secs"
        attempt=$((attempt + 1))
        continue
      fi
    fi

    return "$status"
  done
  return 1
}

echo "== Publishing pactum crates in topological order =="
for ((i = start_idx; i < ${#CRATES[@]}; i++)); do
  pkg="${CRATES[$i]}"
  echo "[$((i + 1))/${#CRATES[@]}] Publishing $pkg..."
  set +e
  publish_one "$pkg"
  rc=$?
  set -e
  if [[ "$rc" -eq 0 ]]; then
    if [[ "$i" -lt $((${#CRATES[@]} - 1)) ]]; then
      echo "Waiting 20s for crates.io index propagation..."
      sleep 20
    fi
  elif [[ "$rc" -eq 2 ]]; then
    # Already published; no need to wait 20s for sparse index propagation.
    continue
  else
    echo "error: failed to publish $pkg (resume later with: bash scripts/publish.sh --from $pkg)" >&2
    exit "$rc"
  fi
done

echo "All pactum crates published successfully!"
