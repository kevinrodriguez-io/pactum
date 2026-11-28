#!/usr/bin/env bash
# Publish all pactum crates to crates.io in topological dependency order.
# Usage:
#   bash scripts/publish.sh --dry-run [--offline]  # verify package file lists & leaf tarball
#   bash scripts/publish.sh                        # live publish to crates.io
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

dry_run=false
offline_flag=""
for arg in "$@"; do
  case "$arg" in
    --dry-run) dry_run=true ;;
    --offline) offline_flag="--offline" ;;
  esac
done

CRATES=(
  "pactum-syntax"
  "pactum-annotations-macros"
  "pactum-annotations"
  "pactum-core"
  "pactum-macros"
  "pactum"
  "cargo-pactum"
)

if [[ "$dry_run" == "true" ]]; then
  echo "== Dry-run: verifying packaged file manifests for all 7 crates =="
  for pkg in "${CRATES[@]}"; do
    echo "-> cargo package --list -p $pkg"
    cargo package --list -p "$pkg" --allow-dirty >/dev/null
  done
  echo "-> full tarball build & verify on leaf crate pactum-syntax"
  cargo package -p pactum-syntax --allow-dirty ${offline_flag:+"$offline_flag"}
  echo "dry-run packaging passed!"
  exit 0
fi

echo "== Publishing pactum crates in topological order =="
for i in "${!CRATES[@]}"; do
  pkg="${CRATES[$i]}"
  echo "[$((i + 1))/${#CRATES[@]}] Publishing $pkg..."
  cargo publish -p "$pkg"
  if [[ "$i" -lt $((${#CRATES[@]} - 1)) ]]; then
    echo "Waiting 20s for crates.io index propagation..."
    sleep 20
  fi
done

echo "All pactum crates published successfully!"
