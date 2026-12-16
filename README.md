# HsnxOS

[![CI](https://github.com/Kalbehassan/HsnxOS/actions/workflows/ci.yml/badge.svg)](https://github.com/Kalbehassan/HsnxOS/actions)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
[![AArch64](https://img.shields.io/badge/target-AArch64-green.svg)](rust-toolchain.toml)

**HsnxOS is a free, open-source Rust AArch64 operating system and capability-based microkernel.** It targets QEMU `virt` and is designed for hardware-isolated EL0 userspace, EL1 exception containment, GIC/timer preemption, strict W^X memory, capability-gated IPC, encrypted storage, and security research.

HsnxOS is a Rust no_std capability microkernel targeting AArch64 QEMU `virt`, with EL1 exception isolation, hardware preemption, strict W^X memory, unforgeable capability derivation, and badge-authenticated synchronous IPC.

```text
                    ┌──────────────────────────┐
                    │         JARVIS          │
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

Inside QEMU, use the `JARVIS >` UART prompt. Start with `briefing`, `diagnostics`, or `status`; existing commands include `help`, `invariants`, `sim-wx`, `sim-ipc`, `sim-revoke`, `vfs-write`, `vfs-read`, `attack-tamper`, `attack-el0-priv`, `asid-status`, and `reboot`.

### Jarvis voice agent

Jarvis runs on the host and connects its voice conversation to HsnxOS in QEMU; it does not run inside the `no_std` kernel or change your Mac's boot settings. The end-to-end loop captures speech from your microphone, transcribes it with OpenAI, generates a conversational response with the OpenAI Responses API, speaks the reply with OpenAI text-to-speech, and can call fixed HsnxOS status/security tools. The model has no host shell, filesystem, or arbitrary UART-command access. API usage is billed by OpenAI; audio is sent to OpenAI for transcription and speech generation.

Run `make jarvis` to automatically create a repository-local Python environment, install voice dependencies, build HsnxOS, and start Jarvis in QEMU. Set `OPENAI_API_KEY` in the same terminal first. The launch does not change host boot settings. Use `make jarvis JARVIS_ARGS="--no-tts"` for text-only replies. See the [Jarvis User Guide](JARVIS_USER_GUIDE.md) for prerequisites, voice usage, privacy notes, and troubleshooting.

1. Build the kernel with `make build`.
2. Create and activate a project-local Python virtual environment, then install `scripts/voice-requirements.txt` into it:

      ```bash
      python3 -m venv .venv
      source .venv/bin/activate
      python3 -m pip install -r scripts/voice-requirements.txt
      ```

      PyAudio may require PortAudio to be installed on macOS. This is a host audio prerequisite; it is not part of HsnxOS.
3. Set `OPENAI_API_KEY` in your terminal environment and grant Terminal microphone permission when macOS asks.
4. Run `make run-voice`.

Speak naturally; no fixed wake-word prefix is required. Ask for a status or a security check, or have a conversation. Say “stop listening” or press Ctrl-C to exit. Default models are `gpt-4o-mini-transcribe` for transcription, `gpt-4.1-mini` for conversation/tool calls, and `gpt-4o-mini-tts` for speech. Override them with `JARVIS_TRANSCRIPTION_MODEL`, `JARVIS_TEXT_MODEL`, and `JARVIS_SPEECH_MODEL`; select the speech voice using `JARVIS_VOICE`. Use `--no-tts` for text-only replies. The agent's identity/name is Jarvis.

## Search terms

Free operating system · open-source microkernel · Rust OS · AArch64 OS · ARM64 QEMU OS · capability OS · capability-based security · seL4-inspired microkernel · zero-ambient-authority OS · W^X kernel · Kani formal verification · ChaCha20-Poly1305 encrypted filesystem

## Download

- Download source archives and release assets from [GitHub Releases](https://github.com/Kalbehassan/HsnxOS/releases).
- Clone the free source: `git clone https://github.com/Kalbehassan/HsnxOS.git`
- Release builds package verified source metadata and Apache-2.0 licensing.
