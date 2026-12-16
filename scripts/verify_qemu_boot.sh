#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

command -v qemu-system-aarch64 >/dev/null
cargo build --release --target aarch64-unknown-none --bin hsnxos

log=$(mktemp)
trap 'rm -f "$log"' EXIT
(sleep 1; printf 'help\nstatus\n') | timeout 20s qemu-system-aarch64 \
  -M virt -cpu cortex-a72 -display none -monitor none -serial stdio \
  -kernel target/aarch64-unknown-none/release/hsnxos >"$log" 2>&1 || true

for invariant in \
  "[SELFTEST] BOOT_OK" \
  "[INVARIANT] CSPACE" \
  "[INVARIANT] WX" \
  "JARVIS >" \
  "Jarvis commands:" \
  "[STATUS] HsnxOS operational"; do
  grep -F "$invariant" "$log" >/dev/null || {
    echo "Missing UART invariant: $invariant"
    cat "$log"
    exit 1
  }
done

echo "QEMU boot and shell verification passed"
