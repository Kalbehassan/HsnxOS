# Jarvis User Guide

This guide explains how to build HsnxOS, launch it safely in QEMU, and use **Jarvis** as a voice agent connected to the guest operating system.

> **This does not replace or boot your Mac's operating system.** HsnxOS runs as a guest in QEMU. Jarvis is a host-side Python program that connects microphone audio and OpenAI services to that guest over its emulated serial console.

## What Jarvis does

Jarvis captures a spoken utterance from your microphone, sends it to OpenAI for transcription, uses the OpenAI Responses API to answer conversationally, and optionally speaks the answer with OpenAI text-to-speech. When you ask about the running guest, the model may request one of a small number of fixed HsnxOS status or security-check tools.

The model cannot execute host shell commands, browse your files, or send arbitrary commands to the guest. The only guest actions are fixed, zero-argument UART commands defined in `scripts/jarvis_voice.py`. HsnxOS is still an early OS/demo: some shell output describes simulated security checks rather than monitoring live hardware.

OpenAI API use may incur charges. Microphone audio is sent to OpenAI for transcription; generated replies are sent to OpenAI for speech synthesis unless text-to-speech is disabled. Your OpenAI API key is used by the host agent and is excluded from the QEMU guest environment.

## Requirements

- macOS with microphone access
- Xcode Command Line Tools (including a C compiler) for native packages if required
- Rust toolchain and AArch64 target from `rust-toolchain.toml`
- QEMU with `qemu-system-aarch64`
- Python 3.10 or later
- An OpenAI API key with access to the configured models
- Microphone and speakers/headphones
- PortAudio may be needed to install PyAudio on macOS

## 1. Build the kernel

From the HsnxOS repository root:

```sh
make build
```

This produces the AArch64 kernel ELF at `target/aarch64-unknown-none/release/hsnxos`. If the build fails, install the repository's Rust toolchain and AArch64 target first. The voice agent does not install system boot components or write an OS image to your drive.

## 2. Configure OpenAI access

Set your API key in the current terminal session. Do not paste it into source files, README text, or Git commits.

```sh
export OPENAI_API_KEY="your-key"
```

You may select models and speech voice with environment variables. Defaults are:

| Setting | Default | Purpose |
|---|---|---|
| `JARVIS_TRANSCRIPTION_MODEL` | `gpt-4o-mini-transcribe` | Speech-to-text |
| `JARVIS_TEXT_MODEL` | `gpt-4.1-mini` | Conversation and OS tool selection |
| `JARVIS_SPEECH_MODEL` | `gpt-4o-mini-tts` | Text-to-speech |
| `JARVIS_VOICE` | `alloy` | TTS voice |

For example, set a different supported text model for this session:

```sh
export JARVIS_TEXT_MODEL="gpt-4.1-mini"
```

Model availability depends on your OpenAI account. The application also accepts `--text-model`, `--transcription-model`, `--speech-model`, and `--voice` command-line options. Run `python3 scripts/jarvis_voice.py --help` to see them.

## 3. Allow microphone access

The first time Python or Terminal opens the microphone, macOS may display a permission prompt. Allow access for the app launching the guide (usually Terminal or VS Code). If you previously denied it, change Microphone permission under **System Settings → Privacy & Security → Microphone**, then restart that terminal application.

## 4. Start Jarvis

From the repository root, with `OPENAI_API_KEY` set, run:

```sh
make jarvis
```

On first launch the command creates the ignored project-local `.venv`, installs `scripts/voice-requirements.txt`, builds the kernel, starts it in QEMU, waits for the `JARVIS >` guest prompt, and begins listening. Later launches reuse the environment. The compatibility alias `make run-voice` does the same. You can pass supported script arguments through `JARVIS_ARGS`, for example:

```sh
make jarvis JARVIS_ARGS="--no-tts"
```

On macOS, PyAudio may report a missing PortAudio dependency during first-time setup. Install PortAudio using your package manager and rerun `make jarvis`. This is a host microphone dependency; it is not installed into HsnxOS.

Jarvis listens for speech, detects pauses, and submits each utterance for transcription. Speak naturally; no wake word is required. After Jarvis responds, it resumes listening for your next request.

## 6. Talk to Jarvis

Examples:

- “Hi Jarvis, explain what HsnxOS is.”
- “Jarvis, what is the system status?”
- “Summarize the security invariants.”
- “Check memory protection.”
- “Check IPC security.”
- “Check capability revocation.”
- “Check encrypted storage.”
- “Check address-space isolation.”
- “Stop listening.”

For live guest information, Jarvis can use these fixed tools:

| User intent | Guest operation |
|---|---|
| Ask for current status | `status` |
| Ask for diagnostics | `diagnostics` |
| Ask for security invariants | `invariants` |
| Check memory protection | `sim-wx` |
| Check IPC security | `sim-ipc` |
| Check capability revocation | `sim-revoke` |
| Check encrypted storage | `vfs-read` |
| Check address-space isolation | `asid-status` |

Tool calls are restricted to these predefined commands and accept no arguments. Requests to reboot or run arbitrary commands are not enabled in the voice agent. Use the QEMU serial shell directly if you intentionally need another supported demo command.

## Text-only mode

To keep Jarvis replies on screen without playing generated speech:

```sh
make jarvis JARVIS_ARGS="--no-tts"
```

Microphone audio is still transcribed using the configured OpenAI transcription model.

## Stop Jarvis

Say “stop listening” or press **Ctrl-C**. Jarvis terminates its QEMU guest when it exits. This does not shut down or reboot your Mac.

## Troubleshooting

### `OPENAI_API_KEY` is missing

Export the key in the same terminal session used to launch Jarvis. Never commit the key or put it in this guide.

### Missing Python module

Activate `.venv` and reinstall `scripts/voice-requirements.txt` there. Confirm `python3` resolves to the environment's interpreter (`which python3`).

### PyAudio / PortAudio installation fails

Make sure Xcode Command Line Tools and PortAudio are available, then retry `python3 -m pip install PyAudio`. The OpenAI client and PyAudio are host-only dependencies.

### Microphone is not detected or there is no transcription

Grant microphone permission to Terminal/VS Code in macOS privacy settings, restart the application, and check the selected input device in macOS Sound settings. Reduce background noise and speak clearly. Jarvis only sends an utterance after detecting speech and a pause.

### QEMU executable or kernel is missing

Install QEMU with the AArch64 system emulator available on `PATH`, then run `make build`. Confirm the kernel exists at `target/aarch64-unknown-none/release/hsnxos`.

### OpenAI request fails

Check your network connection, API key, account model access, and billing/usage limits. You can override the model environment variables listed above. Jarvis prints request errors in the terminal.

### No sound from Jarvis

Check macOS output-device/volume settings. Try `--no-tts` to verify that transcription and text replies work separately. TTS failures are reported in the terminal.

### Jarvis says the guest did not reach its prompt

Run `make test-qemu` to verify the kernel's QEMU boot and UART shell. Review QEMU's boot output shown in the terminal.

## Developer checks

The user-facing boot and security checks can be run with:

```sh
make test-qemu
make test-security
make lint
```

The OpenAI interaction and restricted-tool mapping also have local unit tests:

```sh
make test-jarvis
```
