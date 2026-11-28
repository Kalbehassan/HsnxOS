# HsnxOS

[![CI](https://github.com/Kalbehassan/HsnxOS/actions/workflows/ci.yml/badge.svg)](https://github.com/Kalbehassan/HsnxOS/actions)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
[![AArch64](https://img.shields.io/badge/target-AArch64-green.svg)](rust-toolchain.toml)

**HsnxOS is a free, open-source Rust AArch64 operating system and capability-based microkernel.** It targets QEMU `virt` and is designed for hardware-isolated EL0 userspace, EL1 exception containment, GIC/timer preemption, strict W^X memory, capability-gated IPC, encrypted storage, and security research.

HsnxOS is a Rust no_std capability microkernel targeting AArch64 QEMU `virt`, with EL1 exception isolation, hardware preemption, strict W^X memory, unforgeable capability derivation, and badge-authenticated synchronous IPC.

```text
                    ┌──────────────────────────┐
                    │   hsnx-sh> UART shell    │
                    └───────┬──────────┬───────┘
                            │ IPC  │ IPC
              ┌─────────────▼──┐ ┌─▼─────────────┐
              │ isolated VFS   │ │ Audit server  │
              └────────┬───────┘ └────────┬──────┘
                       │ separate CSpace/ASID│
                 ┌─────▼────────────────────▼─────┐
                 │ HsnxOS EL1 capability kernel  │
                 │ GIC • Timer • MMU • W^X • IPC│
                 └──────────────┬────────────────┘
                                │ exception vectors
                         ┌──────▼──────┐
                         │ AArch64 virt│
                         └─────────────┘
```

## Threat comparison

| Property | Unix monolithic | Linux-style containers | HsnxOS |
|---|---|---|---|
| Ambient authority | High | Shared kernel + namespaces | None: explicit capabilities only |
| Kernel boundary | Privileged syscall | Privileged shared kernel | EL1 microkernel |
| Memory execution | Policy-dependent | Policy-dependent | Strict W^X + PXN/UXN |
| Revocation | Process/session based | Namespace/cgroups | Cascading capability lineage |
| IPC identity | UID/PID | Socket credentials | Unforgeable badge |

## Quickstart

```bash
make build
make run-qemu
make test-security
make test-qemu
make lint
make audit-unsafe
```

Inside QEMU, use `help`, `status`, `invariants`, `sim-wx`, `sim-ipc`, `sim-revoke`, `vfs-write`, `vfs-read`, `attack-tamper`, `attack-el0-priv`, `asid-status`, or `reboot` at the `hsnx-sh>` prompt.

## Search terms

Free operating system · open-source microkernel · Rust OS · AArch64 OS · ARM64 QEMU OS · capability OS · capability-based security · seL4-inspired microkernel · zero-ambient-authority OS · W^X kernel · Kani formal verification · ChaCha20-Poly1305 encrypted filesystem

## Download

- Download source archives and release assets from [GitHub Releases](https://github.com/Kalbehassan/HsnxOS/releases).
- Clone the free source: `git clone https://github.com/Kalbehassan/HsnxOS.git`
- Release builds package verified source metadata and Apache-2.0 licensing.
