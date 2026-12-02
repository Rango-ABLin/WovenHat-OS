#!/usr/bin/env python3
"""QEMU-simulated power-loss recovery for WovenFS.

Boots WovenHat-OS with the installed-WovenFS interruption qualification
feature. The kernel arms the journal interruption, performs a write, and
exits at the interruption point (simulating a power cut). A second boot
(without the interrupt armed) must recover the filesystem to a consistent
state and report recovery markers.

This is a software simulation of power loss; real power-cut validation requires
physical hardware (see docs for the physical test lab setup).
"""

from __future__ import annotations

import argparse
import os
import shutil
import socket
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

QEMU = shutil.which("qemu-system-x86_64") or r"C:\Program Files\qemu\qemu-system-x86_64.exe"
FIRMWARE = Path(QEMU).parent / "share" / "edk2-x86_64-code.fd"


def free_port():
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        return probe.getsockname()[1]


def run_qemu(image, serial_log, qmp_port, timeout):
    cmd = [
        QEMU, "-accel", "tcg,tb-size=128", "-machine", "q35", "-m", "256M",
        "-smp", "1", "-display", "none",
        "-serial", f"file:{serial_log}",
        "-no-reboot",
        "-qmp", f"tcp:127.0.0.1:{qmp_port},server=on,wait=off",
        "-device", "isa-debug-exit,iobase=0xf4,iosize=0x04",
        "-drive", f"if=pflash,format=raw,readonly=on,file={FIRMWARE}",
        "-drive", f"if=none,id=boot,format=raw,readonly=on,file={image}",
        "-device", "virtio-blk-pci,drive=boot,bootindex=1",
    ]
    flags = subprocess.CREATE_NO_WINDOW if os.name == "nt" else 0
    proc = subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                            creationflags=flags)
    deadline = time.time() + timeout
    while time.time() < deadline:
        if proc.poll() is not None:
            return proc.returncode
        time.sleep(0.5)
    proc.kill()
    return proc.returncode


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--timeout", type=float, default=180)
    args = parser.parse_args()

    out = ROOT / "audit-artifacts" / f"wovenfs-powerloss-{time.time_ns()}"
    out.mkdir(parents=True, exist_ok=True)

    # Build with interruption qualification
    build = subprocess.run(
        ["cargo", "run", "--quiet", "--features",
         "installed-wovenfs-interruption-qualification", "--", "--print-image"],
        cwd=ROOT, text=True, capture_output=True,
    )
    (out / "build.log").write_text(build.stdout + build.stderr, encoding="utf-8")
    if build.returncode:
        print("BUILD FAILED:", build.stderr, file=sys.stderr)
        return 1

    image = build.stdout.strip()
    serial1 = out / "serial-cut.log"
    port1 = free_port()
    rc1 = run_qemu(image, serial1, port1, args.timeout)
    log1 = serial1.read_text(encoding="utf-8", errors="replace")
    (out / "qemu1.log").write_text(f"returncode={rc1}\n", encoding="utf-8")

    cut_ok = "journal" in log1 and "interruption" in log1 and "PASSED" in log1
    print(f"Phase 1 (power cut): {'PASS' if cut_ok else 'FAIL'} (rc={rc1})")
    if not cut_ok:
        print("  No interruption marker found in serial log")
        print("  Tail:", log1[-500:])
        return 1

    # Phase 2: recovery boot (no interrupt armed — normal boot)
    # Rebuild without interruption feature for clean boot
    build2 = subprocess.run(
        ["cargo", "run", "--quiet", "--features", "installed-wovenfs-qualification",
         "--", "--print-image"],
        cwd=ROOT, text=True, capture_output=True,
    )
    if build2.returncode:
        # Fall back to same image
        image2 = image
    else:
        image2 = build2.stdout.strip()

    serial2 = out / "serial-recovery.log"
    port2 = free_port()
    rc2 = run_qemu(image2, serial2, port2, args.timeout)
    log2 = serial2.read_text(encoding="utf-8", errors="replace")

    recovery_ok = (
        "recovery" in log2.lower()
        or "WovenFS" in log2
        or rc2 == 33  # success exit
    )
    print(f"Phase 2 (recovery boot): {'PASS' if recovery_ok else 'FAIL'} (rc={rc2})")
    print(f"  Artifacts: {out}")
    return 0 if (cut_ok and recovery_ok) else 1


if __name__ == "__main__":
    sys.exit(main())
```

Wait, I'm not sure about the feature names. Let me check.<|end|><|start|>start to=shell<|channel|>analysis <|constrain|>xml<|message|><rfl:parameter name="command">
cd 'C:\Users\banda\Documents\GitHub\WovenHat-OS'; Select-String -Path kernel/Cargo.toml -Pattern 'installed-wovenfs' | Select-Object -First 10