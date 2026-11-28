## Security invariant review

- [ ] No ambient authority introduced
- [ ] Capability rights checked at every kernel boundary
- [ ] Cascading revoke semantics remain correct
- [ ] Mapping remains strictly W^X with PXN/UXN
- [ ] ASID and CSpace isolation preserved
- [ ] IPC badges and payload paths validated
- [ ] Unsafe blocks justified and documented

## Testing

- [ ] `cargo fmt --check`
- [ ] `cargo test --manifest-path security-tests/Cargo.toml`
- [ ] `cargo clippy --target aarch64-unknown-none -- -D warnings`
- [ ] QEMU UART boot verification
