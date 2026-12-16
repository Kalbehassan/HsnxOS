#!/usr/bin/env python3
"""JARVIS: OpenAI-backed voice companion for HsnxOS running in QEMU.

The language model never receives a shell or host-process tool. It can only
request fixed HsnxOS UART commands from the explicit allowlist below.
"""

from __future__ import annotations

import argparse
from collections import deque
import importlib
import io
import json
import os
import shutil
import struct
import subprocess
import sys
import threading
import time
import wave
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_KERNEL = ROOT / "target/aarch64-unknown-none/release/hsnxos"
SAMPLE_RATE = 16_000
FRAME_SAMPLES = 1_024
SILENCE_SECONDS = 0.8
MAX_UTTERANCE_SECONDS = 15
MAX_TOOL_ROUNDS = 3

# Descriptions and commands are deliberately fixed; model-generated strings
# are never passed to a shell or sent as arbitrary UART input.
OS_TOOLS = {
    "get_status": ("status", "Read the current HsnxOS boot and subsystem status."),
    "get_diagnostics": ("diagnostics", "Read HsnxOS CPU, memory, interrupt, capability and storage diagnostics."),
    "get_invariants": ("invariants", "Read the HsnxOS security invariant summary."),
    "check_memory_protection": ("sim-wx", "Run the non-destructive W^X policy demonstration."),
    "check_ipc_security": ("sim-ipc", "Run the non-destructive IPC authorization demonstration."),
    "check_capability_revocation": ("sim-revoke", "Run the non-destructive capability revocation demonstration."),
    "check_storage": ("vfs-read", "Run the encrypted storage read/authentication demonstration."),
    "check_address_spaces": ("asid-status", "Read ASID/address-space isolation status."),
}

TOOL_SPECS = [
    {
        "type": "function",
        "name": name,
        "description": description,
        "parameters": {
            "type": "object",
            "properties": {},
            "required": [],
            "additionalProperties": False,
        },
        "strict": True,
    }
    for name, (_, description) in OS_TOOLS.items()
]


class QemuGuest:
    """Manage QEMU's UART streams and collect complete guest response lines."""

    def __init__(self, executable: str, kernel: Path):
        self.process = subprocess.Popen(
            [executable, "-M", "virt", "-cpu", "cortex-a72", "-display", "none",
             "-monitor", "none", "-serial", "stdio", "-kernel", str(kernel)],
            cwd=ROOT,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            env={key: value for key, value in os.environ.items() if key != "OPENAI_API_KEY"},
            bufsize=0,
        )
        self.ready = threading.Event()
        self.output = ""
        self.condition = threading.Condition()
        if self.process.stdout is None:
            raise RuntimeError("could not open QEMU UART output")
        self.reader = threading.Thread(target=self._read_uart, daemon=True)
        self.reader.start()

    def _read_uart(self) -> None:
        assert self.process.stdout is not None
        prompt_tail = ""
        while True:
            chunk = os.read(self.process.stdout.fileno(), 1024)
            if not chunk:
                break
            text = chunk.decode("utf-8", errors="replace")
            print(text, end="", flush=True)
            with self.condition:
                self.output += text
                self.condition.notify_all()
            prompt_tail = (prompt_tail + text)[-128:]
            if "JARVIS >" in prompt_tail:
                self.ready.set()

    def command(self, uart_command: str, timeout: float = 6.0) -> str:
        if self.process.poll() is not None:
            return "The HsnxOS QEMU guest has stopped."
        if self.process.stdin is None:
            return "The HsnxOS UART input is unavailable."
        with self.condition:
            start = len(self.output)
            self.process.stdin.write((uart_command + "\n").encode("ascii"))
            self.process.stdin.flush()
            end_time = time.monotonic() + timeout
            while True:
                result = self.output[start:]
                prompt = result.find("JARVIS >")
                if prompt >= 0:
                    return result[:prompt].replace("\r", "").strip()
                remaining = end_time - time.monotonic()
                if remaining <= 0:
                    return result.strip() or "No response received from HsnxOS."
                self.condition.wait(remaining)

    def close(self) -> None:
        if self.process.poll() is None:
            self.process.terminate()
            try:
                self.process.wait(timeout=3)
            except subprocess.TimeoutExpired:
                self.process.kill()
        self.reader.join(timeout=1)


def resolve_tool_call(name: str, arguments: str) -> str:
    """Validate a model tool request and return the corresponding fixed UART command."""
    if name not in OS_TOOLS:
        return "Denied: this tool is not available."
    try:
        parsed = json.loads(arguments or "{}")
    except json.JSONDecodeError:
        return "Denied: malformed tool arguments."
    if parsed != {}:
        return "Denied: this tool accepts no arguments."
    return OS_TOOLS[name][0]


def capture_utterance(stream: Any) -> bytes | None:
    """Record until speech followed by silence, with a hard maximum duration."""
    frames: list[bytes] = []
    pre_roll: deque[bytes] = deque(maxlen=5)
    speaking = False
    quiet_frames = 0
    max_frames = int(MAX_UTTERANCE_SECONDS * SAMPLE_RATE / FRAME_SAMPLES)
    silence_limit = int(SILENCE_SECONDS * SAMPLE_RATE / FRAME_SAMPLES)
    threshold = 450

    for _ in range(max_frames):
        frame = stream.read(FRAME_SAMPLES, exception_on_overflow=False)
        samples = struct.unpack("<" + "h" * (len(frame) // 2), frame)
        rms = int((sum(sample * sample for sample in samples) / max(1, len(samples))) ** 0.5)
        if rms >= threshold:
            if not speaking:
                frames.extend(pre_roll)
            speaking = True
            quiet_frames = 0
        elif speaking:
            quiet_frames += 1
        else:
            pre_roll.append(frame)
        if speaking:
            frames.append(frame)
        if speaking and quiet_frames >= silence_limit:
            break

    if not frames:
        return None
    audio = io.BytesIO()
    with wave.open(audio, "wb") as wav:
        wav.setnchannels(1)
        wav.setsampwidth(2)
        wav.setframerate(SAMPLE_RATE)
        wav.writeframes(b"".join(frames))
    return audio.getvalue()


def play_pcm(audio: bytes, pyaudio: Any) -> None:
    player = pyaudio.PyAudio()
    output = player.open(format=pyaudio.paInt16, channels=1, rate=24_000, output=True)
    try:
        for offset in range(0, len(audio), 8_192):
            output.write(audio[offset:offset + 8_192])
    finally:
        output.stop_stream()
        output.close()
        player.terminate()


def ask_jarvis(client: Any, guest: QemuGuest, history: list[dict[str, Any]], user_text: str,
               text_model: str) -> str:
    """Have OpenAI answer conversationally, servicing only registered OS tools."""
    history.append({"role": "user", "content": user_text})
    for _ in range(MAX_TOOL_ROUNDS):
        response = client.responses.create(
            model=text_model,
            instructions=(
                "Your name is Jarvis. Speak naturally and concisely. You are a voice "
                "interface to the HsnxOS kernel running in QEMU. Use a registered HsnxOS "
                "read/check tool when the user asks for live OS facts. The tools are the "
                "only actions you can take. Never claim a command ran unless its tool "
                "result confirms it. If a request cannot be performed by an available "
                "tool, explain that limitation. Never ask for secrets or expose API keys."
            ),
            input=history,
            tools=TOOL_SPECS,
        )
        history += [item.model_dump() for item in response.output]
        calls = [item for item in response.output if item.type == "function_call"]
        if not calls:
            answer = response.output_text.strip()
            return answer or "I do not have a response for that yet."
        for call in calls:
            uart_command = resolve_tool_call(call.name, call.arguments)
            output = uart_command if uart_command.startswith("Denied:") else guest.command(uart_command)
            history.append({
                "type": "function_call_output",
                "call_id": call.call_id,
                "output": output,
            })
    return "I reached the limit for OS checks on that request. Please try a simpler question."


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--kernel", type=Path, default=DEFAULT_KERNEL,
                        help="release kernel ELF to boot in QEMU")
    parser.add_argument("--qemu", default="qemu-system-aarch64", help="QEMU executable")
    parser.add_argument("--text-model", default=os.environ.get("JARVIS_TEXT_MODEL", "gpt-4.1-mini"),
                        help="OpenAI Responses API model for conversational reasoning")
    parser.add_argument("--transcription-model",
                        default=os.environ.get("JARVIS_TRANSCRIPTION_MODEL", "gpt-4o-mini-transcribe"),
                        help="OpenAI audio transcription model")
    parser.add_argument("--speech-model", default=os.environ.get("JARVIS_SPEECH_MODEL", "gpt-4o-mini-tts"),
                        help="OpenAI text-to-speech model")
    parser.add_argument("--voice", default=os.environ.get("JARVIS_VOICE", "alloy"),
                        help="OpenAI TTS voice")
    parser.add_argument("--no-tts", action="store_true", help="print replies without speaking them")
    args = parser.parse_args()

    if not os.environ.get("OPENAI_API_KEY"):
        parser.error("set OPENAI_API_KEY before starting Jarvis")
    if not args.kernel.is_file():
        print("Kernel image is missing. Build it first with: make build", file=sys.stderr)
        return 2
    if shutil.which(args.qemu) is None:
        print(f"QEMU executable not found: {args.qemu}", file=sys.stderr)
        return 2
    try:
        openai = importlib.import_module("openai")
        pyaudio = importlib.import_module("pyaudio")
    except ImportError as exc:
        print(f"Missing voice dependency: {exc}. Install scripts/voice-requirements.txt in your venv.",
              file=sys.stderr)
        return 2

    guest: QemuGuest | None = None
    audio = None
    stream = None
    try:
        print("Starting HsnxOS in QEMU; this does not change host boot settings.")
        guest = QemuGuest(args.qemu, args.kernel)
        if not guest.ready.wait(timeout=30):
            raise RuntimeError("HsnxOS did not reach the UART prompt within 30 seconds")
        client = openai.OpenAI()
        audio = pyaudio.PyAudio()
        stream = audio.open(format=pyaudio.paInt16, channels=1, rate=SAMPLE_RATE,
                            input=True, frames_per_buffer=FRAME_SAMPLES)
        history: list[dict[str, Any]] = []
        print("\nJARVIS is ready. Speak naturally; say 'stop listening' to quit.\n")

        while guest.process.poll() is None:
            print("Listening…")
            wav_audio = capture_utterance(stream)
            if wav_audio is None:
                continue
            try:
                transcript = client.audio.transcriptions.create(
                    model=args.transcription_model,
                    file=("utterance.wav", wav_audio, "audio/wav"),
                ).text.strip()
            except Exception as exc:
                print(f"Transcription request failed: {exc}", file=sys.stderr)
                continue
            if not transcript:
                continue
            print(f"You: {transcript}")
            if transcript.lower().strip(" .!?") in {"stop listening", "quit", "exit"}:
                break
            try:
                answer = ask_jarvis(client, guest, history, transcript, args.text_model)
            except Exception as exc:
                answer = f"I could not complete that request: {exc}"
            print(f"Jarvis: {answer}")
            if not args.no_tts:
                try:
                    speech = client.audio.speech.create(
                        model=args.speech_model,
                        voice=args.voice,
                        input=answer,
                        response_format="pcm",
                    )
                    play_pcm(speech.content, pyaudio)
                except Exception as exc:
                    print(f"Speech playback failed: {exc}", file=sys.stderr)
    except KeyboardInterrupt:
        print("\nStopping Jarvis.")
    except Exception as exc:
        print(f"Jarvis stopped: {exc}", file=sys.stderr)
        return 1
    finally:
        if stream is not None:
            stream.stop_stream()
            stream.close()
        if audio is not None:
            audio.terminate()
        if guest is not None:
            guest.close()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
