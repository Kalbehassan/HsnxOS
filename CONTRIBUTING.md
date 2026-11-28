# Contributing

## Setup
Install Rust stable, the `aarch64-unknown-none` target, and optionally QEMU. Run `make lint`, `make test-security`, and `make test-qemu` before submission.

## Unsafe code
Unsafe is limited to explicitly documented hardware access and control-flow operations. Every unsafe block requires: an invariant, aliasing/lifetime proof, hardware-state precondition, and panic/recovery behavior. Prefer typed wrappers and keep unsafe sections adjacent to the hardware register write.

## Pull requests
Include tests for every invariant changed, a threat-model impact statement, a QEMU boot log for AArch64 changes, and a completed security checklist.
