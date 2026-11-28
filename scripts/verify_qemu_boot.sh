#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if ! command -v qemu-system-aarch64 >/dev/null 2>&1; then
  echo "SKIP: qemu-system-aarch64 not available"; exit 0
fi
cargo build --release --target aarch64-unknown-none
log=$(mktemp)
trap 'rm -f "$log"' EXIT
timeout 15s qemu-system-aarch64 -M virt -cpu cortex-a72 -nographic -serial mon:stdio -kernel target/aarch64-unknown-none/release/hsnxos >"$log" 2>&1 || true
for invariant in "[SELFTEST] BOOT_OK" "[INVARIANT] CSPACE" "[INVARIANT] WX" "hsnx-sh>"; do
  grep -F "$invariant" "$log" >/dev/null || { echo "Missing UART invariant: $invariant"; cat "$log"; exit 1; }
done
echo "QEMU boot verification passed"
