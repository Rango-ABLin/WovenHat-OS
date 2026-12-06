#!/usr/bin/env python3
"""G0-E: mixed PS/2 + USB tablet arbitration and held-button motion.

Boots a non-exiting pointer-diagnostic image with both an emulated PS/2 mouse
and a QEMU usb-tablet on xHCI. QMP injects absolute reports (which arm the
kernel's absolute-source latch), relative deltas (which must be swallowed),
and a held-button absolute report. Assertions use fresh kernel serial
markers. Use --reconnect to also require guest-observed QMP unplug and replug.
"""

from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import shutil
import socket
import subprocess
import sys
import time


ROOT = Path(__file__).resolve().parents[1]


def free_port() -> int:
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        return probe.getsockname()[1]


class Qmp:
    def __init__(self, port: int, deadline: float):
        while True:
            try:
                self.sock = socket.create_connection(("127.0.0.1", port), timeout=5)
                break
            except OSError:
                if time.time() > deadline:
                    raise
                time.sleep(0.2)
        self.file = self.sock.makefile("rw", encoding="utf-8", newline="\n")
        self.notifications = []
        self.file.readline()
        self.command("qmp_capabilities")

    def command(self, name: str, **arguments):
        message = {"execute": name}
        if arguments:
            message["arguments"] = arguments
        self.file.write(json.dumps(message) + "\n")
        self.file.flush()
        while True:
            line = self.file.readline()
            if not line:
                raise EOFError(f"{name}: QMP disconnected")
            reply = json.loads(line)
            if "event" in reply:
                self.notifications.append(reply)
            if "return" in reply:
                return reply["return"]
            if "error" in reply:
                raise RuntimeError(f"{name}: {reply['error']}")

    def events(self, events: list[dict]) -> None:
        self.command("input-send-event", events=events)


def absolute(x: int, y: int) -> list[dict]:
    return [
        {"type": "abs", "data": {"axis": "x", "value": x}},
        {"type": "abs", "data": {"axis": "y", "value": y}},
    ]


def relative(dx: int, dy: int) -> list[dict]:
    return [
        {"type": "rel", "data": {"axis": "x", "value": dx}},
        {"type": "rel", "data": {"axis": "y", "value": dy}},
    ]


def button(name: str, down: bool) -> list[dict]:
    return [{"type": "btn", "data": {"button": name, "down": down}}]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reconnect", action="store_true")
    parser.add_argument("--hub", action="store_true", help="attach the tablet through a USB hub")
    parser.add_argument("--cpus", type=int, choices=(1, 2, 4), default=1)
    parser.add_argument("--qemu", default=shutil.which("qemu-system-x86_64") or r"C:\Program Files\qemu\qemu-system-x86_64.exe")
    parser.add_argument("--firmware", type=Path)
    parser.add_argument("--timeout", type=float, default=300)
    args = parser.parse_args()
    qemu = Path(args.qemu)
    firmware = args.firmware or qemu.parent / "share" / "edk2-x86_64-code.fd"
    if not qemu.is_file() or not firmware.is_file():
        parser.error("QEMU and firmware files must exist")
    mode = "reconnect" if args.reconnect else "mixed"
    if args.hub:
        mode += "-hub"
    tablet_port = "1.1" if args.hub else "1"
    out = ROOT / "audit-artifacts" / f"pointer-{mode}-{args.cpus}cpu-{time.time_ns()}"
    out.mkdir(parents=True)
    build = subprocess.run(
        ["cargo", "run", "--quiet", "--features", "pointer-mixed-test", "--", "--print-image"],
        cwd=ROOT, text=True, capture_output=True,
    )
    (out / "build.log").write_text(build.stdout + build.stderr, encoding="utf-8")
    if build.returncode:
        print(build.stderr, file=sys.stderr)
        return 1
    serial = out / "serial.log"
    port = free_port()
    command = [
        str(qemu), "-accel", "tcg,tb-size=128", "-machine", "q35", "-m", "256M",
        "-smp", str(args.cpus), "-display", "none", "-serial", f"file:{serial}",
        "-no-reboot", "-qmp", f"tcp:127.0.0.1:{port},server=on,wait=off",
        "-device", "isa-debug-exit,iobase=0xf4,iosize=0x04",
        "-drive", f"if=pflash,format=raw,readonly=on,file={firmware}",
        "-drive", f"if=none,id=boot,format=raw,readonly=on,file={build.stdout.strip()}",
        "-device", "virtio-blk-pci,drive=boot,bootindex=1",
        "-device", "qemu-xhci,id=xhci",
        *(["-device", "usb-hub,bus=xhci.0,port=1,id=hub"] if args.hub else []),
        "-device", f"usb-tablet,bus=xhci.0,id=tablet0,port={tablet_port}",
    ]
    # qemu-xhci numbers its four SuperSpeed ports first. The USB 2.0
    # companion of QMP bus port 1 is guest root port 5.
    flags = subprocess.CREATE_NO_WINDOW if os.name == "nt" else 0
    errors: list[str] = []
    notifications: list[dict] = []
    with (out / "qemu.log").open("w") as log:
        process = subprocess.Popen(command, cwd=ROOT, stdout=log, stderr=subprocess.STDOUT,
                                   creationflags=flags)
        started = time.time()
        try:
            qmp = Qmp(port, started + 60)
            notifications = qmp.notifications
            deadline = started + args.timeout

            def wait_marker(marker: str, label: str, minimum: int = 1) -> None:
                while time.time() < deadline:
                    text = serial.read_text(errors="replace") if serial.exists() else ""
                    if text.count(marker) >= minimum:
                        return
                    if process.poll() is not None:
                        raise RuntimeError(f"{label}: guest exited early")
                    time.sleep(0.2)
                raise RuntimeError(f"{label}: timed out waiting for {marker!r}")

            def count(marker: str) -> int:
                text = serial.read_text(errors="replace") if serial.exists() else ""
                return text.count(marker)

            wait_marker("[PTR] mixed-source ready", "pointer diagnostics ready")
            wait_marker("mice=1", "USB tablet enumeration")

            # 1. Absolute reports arm the latch.
            before_absolute = count("[PTR] absolute")
            qmp.events(absolute(8192, 24576))
            qmp.events(absolute(24576, 8192))
            wait_marker("[PTR] absolute", "absolute arming", before_absolute + 2)
            if count("[PTR] absolute") <= before_absolute:
                errors.append("absolute reports did not reach the guest")

            # 2. Relative motion is swallowed while the tablet is present.
            before_swallowed = count("relative swallowed")
            qmp.events(relative(40, -20))
            wait_marker("relative swallowed", "relative swallow", before_swallowed + 1)
            if count("relative swallowed") <= before_swallowed:
                errors.append("relative motion was not swallowed by the latch")

            # 3. Drag: absolute move with the left button held.
            qmp.events(button("left", True))
            qmp.events(absolute(16384, 16384))
            wait_marker("[PTR] absolute", "held-button move", before_absolute + 3)
            qmp.events(button("left", False))
            if count("[PTR] absolute") < before_absolute + 3:
                errors.append("held-button absolute move did not arrive")

            if count("relative delivered"):
                raise RuntimeError("relative motion leaked while the tablet was present")

            if args.reconnect:
                disconnect = "[USB] hub hotplug change" if args.hub else "[USB] disconnected on port 5"
                before_disconnect = count(disconnect)
                qmp.command("device_del", id="tablet0")
                wait_marker(disconnect, "guest unplug", before_disconnect + 1)
                while not any(event["event"] == "DEVICE_DELETED"
                              and event.get("data", {}).get("device") == "tablet0"
                              for event in notifications):
                    if time.time() >= deadline:
                        raise RuntimeError("QEMU did not confirm tablet removal")
                    qmp.command("query-status")
                    time.sleep(0.2)

                resumed_relative = "relative delivered dx=32 dy=-16"
                before_relative = count(resumed_relative)
                qmp.events(relative(32, -16))
                wait_marker(resumed_relative, "PS/2 resumed", before_relative + 1)

                reconnect = "[USB] hub hotplug change" if args.hub else "[USB] re-enumerated on port 5"
                before_reconnect = count(reconnect)
                qmp.command("device_add", driver="usb-tablet", bus="xhci.0",
                            id="tablet0", port=tablet_port)
                wait_marker(reconnect, "guest replug", before_reconnect + 1)
                resumed = "[PTR] absolute x=23000 y=12000 "
                before_absolute = count(resumed)
                qmp.events(absolute(23000, 12000))
                wait_marker(resumed, "tablet resumed", before_absolute + 1)
                swallowed_again = "relative swallowed dx=-32 dy=16 "
                before_swallowed = count(swallowed_again)
                qmp.events(relative(-32, 16))
                wait_marker(swallowed_again, "tablet regained priority", before_swallowed + 1)
        except (OSError, EOFError, RuntimeError) as error:
            errors.append(str(error))
        finally:
            process.terminate()
            try:
                process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                process.kill()

    result = {
        "schema": "wovenhat.g0-pointer-mixed/v1",
        "pass": not errors,
        "cpus": args.cpus,
        "devices": ["i8042 PS/2 mouse", "usb-tablet on xHCI"],
        "case": ["absolute", "swallow", "drag"] + (
            ["unplug", "relative resumes", "replug", "tablet resumes", "relative swallowed again"]
            if args.reconnect else []
        ),
        "reconnect": args.reconnect,
        "qmp_notifications": notifications,
        "errors": errors,
    }
    (out / "result.json").write_text(json.dumps(result, indent=2, sort_keys=True) + "\n",
                                     encoding="utf-8")
    if errors:
        print("\n".join(errors), file=sys.stderr)
        print("FAILED; evidence:", out, file=sys.stderr)
        return 1
    print(f"Pointer mixed-source gate: PASS ({args.cpus} CPU). Evidence: {out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
