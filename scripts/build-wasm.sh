#!/usr/bin/env bash
# Build the test contracts to WASM and check each one against the size budget.
# Usage: scripts/build-wasm.sh [OUT_DIR]   (default: target/contracts)
set -euo pipefail
cd "$(dirname "$0")/.."

out="${1:-target/contracts}"
budget=8192 # Bytes. They are small on purpose, so that people can read them.
contracts=(bait_shop fake_token safe shop)

command -v stellar >/dev/null || {
  echo "stellar-cli is missing: https://developers.stellar.org/docs/tools/cli/install-cli" >&2
  exit 1
}
mkdir -p "$out"
stellar contract build --locked --optimize --out-dir "$out"

status=0
for name in "${contracts[@]}"; do
  file="$out/$name.wasm"
  if [ ! -f "$file" ]; then
    echo "missing: $file" >&2
    status=1
    continue
  fi
  size=$(wc -c <"$file" | tr -d ' ')
  hash=$(sha256sum "$file" | cut -d' ' -f1)
  echo "$name $size bytes $hash"
  if [ "$size" -gt "$budget" ]; then
    echo "$name is over the budget of $budget bytes" >&2
    status=1
  fi
done
exit "$status"
