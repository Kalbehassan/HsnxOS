TARGET := aarch64-unknown-none

.PHONY: build run-qemu test-security test-qemu lint audit-unsafe verify-kani run-qemu-disk test-all

build:
	cargo build --release --target $(TARGET)

run-qemu:
	qemu-system-aarch64 -M virt -cpu cortex-a72 -nographic -serial mon:stdio -kernel target/$(TARGET)/release/hsnxos

test-security:
	cargo test --manifest-path security-tests/Cargo.toml

test-qemu:
	./scripts/verify_qemu_boot.sh

lint:
	cargo fmt --check
	cargo clippy --target $(TARGET) -- -D warnings

audit-unsafe:
	@violations=$$(grep -REIn --include='*.rs' 'unsafe[[:space:]]*\{' src --exclude-dir=arch || true); if [ -n "$$violations" ]; then echo "unsafe blocks outside src/arch/:"; echo "$$violations"; exit 1; fi; echo "audit-unsafe: clean"

verify-kani:
	cargo kani --lib --features std-test

run-qemu-disk:
	truncate -s 16M hsnxos-disk.img
	qemu-system-aarch64 -M virt -cpu cortex-a72 -nographic -serial mon:stdio -drive file=hsnxos-disk.img,if=none,format=raw,id=vd0 -device virtio-blk-device,drive=vd0 -kernel target/$(TARGET)/release/hsnxos

test-all: test-security test-qemu
