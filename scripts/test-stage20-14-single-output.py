"""Stage 20.14S: one virtio-GPU output through the production compositor.

The kernel renders four quadrant colours through the single-output GPU path;
QMP captures the host scanout and this harness checks independent samples.
"""

import argparse
import json
import os
from pathlib import Path
import re
import shutil
import socket
import subprocess
import sys
import time


READY = "[S20.14S] ready for capture"
PASS = "[S20.14S] single-output GPU: PASSED"
RECOVERY_PASS = "[S20.14R] VirtIO presentation recovery: PASSED"
COMPLETION_FAULTS_PASS = "[S20.14R] completion faults: PASSED"
COLOURS = ((208, 64, 64), (64, 208, 112), (64, 112, 224), (224, 208, 64))
REMOVE = re.compile(r"\[S20.14H\] remove bus=(\d+) device=(\d+) bar4=(0x[0-9a-f]+)")
REMOVED = "[S20.14H] guest observed removal"
REINSERT_READY = "[S20.14H] replacement ready for capture"
REINSERT_BAR = re.compile(r"\[S20.14H\] replacement ready for capture bar4=(0x[0-9a-f]+)")
BAR_REJECTED = "[S20.14H] BAR4 "


def free_port():
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        return probe.getsockname()[1]


def read_ppm(path):
    data = path.read_bytes()
    parts = []
    index = 0
    while len(parts) < 4:
        while data[index:index + 1].isspace():
            index += 1
        start = index
        while data[index:index + 1] != b" " and not data[index:index + 1].isspace():
            index += 1
        parts.append(data[start:index])
    index += 1
    if parts[0] != b"P6" or parts[3] != b"255":
        raise ValueError(f"unexpected PPM header {parts}")
    return int(parts[1]), int(parts[2]), data[index:]


def connect(port, deadline):
    while True:
        try:
            sock = socket.create_connection(("127.0.0.1", port), timeout=10)
            return sock
        except OSError:
            if time.time() > deadline:
                raise
            time.sleep(0.2)


def qmp_session(port, deadline, event_log=None):
    sock = connect(port, deadline)
    stream = sock.makefile("rw", encoding="utf-8", newline="\n")
    stream.readline()

    def command(name, **arguments):
        message = {"execute": name}
        if arguments:
            message["arguments"] = arguments
        stream.write(json.dumps(message) + "\n")
        stream.flush()
        while True:
            reply = json.loads(stream.readline())
            if event_log is not None:
                with event_log.open("a", encoding="utf-8") as evidence:
                    evidence.write(json.dumps({"command": name, "reply": reply}) + "\n")
            if "return" in reply:
                return reply["return"]
            if "error" in reply:
                raise RuntimeError(f"{name}: {reply['error']}")

    command("qmp_capabilities")
    return sock, command


class PcieFixture:
    """Program PCI assignments from the host fixture while the guest is stopped."""

    def __init__(self, stream, qmp, power_cycle):
        self.stream = stream
        self.qmp = qmp
        self.power_cycle = power_cycle

    def io(self, command):
        self.stream.write(command + "\n")
        self.stream.flush()
        reply = self.stream.readline().split()
        while reply and reply[0] == "IRQ":
            reply = self.stream.readline().split()
        if not reply or reply[0] != "OK":
            raise RuntimeError(f"qtest {command}: {reply}")
        return int(reply[1], 0) if len(reply) > 1 else None

    def config(self, bus, slot, offset, value=None, size="l"):
        self.io(f"outl 0xcf8 {0x80000000 | bus << 16 | slot << 11 | offset & ~3:#x}")
        port = 0xcfc + (offset & 3)
        if value is None:
            return self.io(f"in{size} {port:#x}")
        self.io(f"out{size} {port:#x} {value:#x}")

    def power(self, on):
        pointer = self.config(0, 5, 0x34) & 0xfc
        for _ in range(48):
            if not pointer:
                break
            header = self.config(0, 5, pointer)
            if header & 0xff == 0x10:
                offset = pointer + 0x18
                control = self.config(0, 5, offset, size="w")
                power = 0x100 if on else (0x500 if self.power_cycle else 0x700)
                self.config(0, 5, offset, (control & ~0x700) | power, size="w")
                return
            pointer = (header >> 8) & 0xfc
        raise RuntimeError("root port has no PCIe slot capability")

    def remove(self, bus, slot):
        self.qmp("stop")
        try:
            bars = [self.config(bus, slot, 0x10 + index * 4) for index in range(6)]
            if not self.power_cycle:
                self.qmp("device_del", id="gpu0")
            self.power(False)
            if self.config(bus, slot, 0) & 0xffff != 0xffff:
                raise RuntimeError("PCIe slot did not eject its GPU")
            return bars
        finally:
            self.qmp("cont")

    def insert(self, bus, slot, bars, old_base):
        self.qmp("stop")
        try:
            if not self.power_cycle:
                self.qmp("device_add", driver="virtio-gpu-pci", id="gpu1", bus="gpu-port", addr="0x0", max_outputs=1)
            self.power(True)
            if self.config(bus, slot, 0) != 0x10501af4:
                raise RuntimeError("replacement GPU is missing at the original PCI address")
            self.config(bus, slot, 4, 0, size="w")
            windows = self.config(0, 5, 0x24)
            base = (windows & 0xfff0) << 16
            limit = (windows & 0xfff00000) | 0xfffff
            if windows & 0x000f000f == 0x00010001:
                base |= self.config(0, 5, 0x28) << 32
                limit |= self.config(0, 5, 0x2c) << 32
            self.config(bus, slot, 0x20, 0xffffffff)
            self.config(bus, slot, 0x24, 0xffffffff)
            mask = (self.config(bus, slot, 0x24) << 32) | (self.config(bus, slot, 0x20) & ~0xf)
            size = (1 << 64) - mask
            if size == 0 or size & (size - 1):
                raise RuntimeError(f"unexpected replacement BAR4 sizing mask {mask:#x}")
            new_base = old_base + size if old_base + 2 * size - 1 <= limit else old_base - size
            if new_base < base or new_base + size - 1 > limit:
                raise RuntimeError("bridge window has no distinct BAR4 placement")
            for index, value in enumerate(bars[:4]):
                self.config(bus, slot, 0x10 + index * 4, value)
            invalid_base = (limit + size) & ~(size - 1)
            self.write_bar4(bus, slot, invalid_base, bars[4] & 0xf)
            return invalid_base, new_base
        finally:
            self.qmp("cont")

    def write_bar4(self, bus, slot, base, flags):
        self.config(bus, slot, 0x20, (base & 0xffffffff) | flags)
        self.config(bus, slot, 0x24, base >> 32)

    def correct_bar(self, bus, slot, base, flags):
        self.qmp("stop")
        try:
            if self.config(bus, slot, 4, size="w") & 6:
                raise RuntimeError("guest enabled the replacement before validating BAR4")
            self.write_bar4(bus, slot, base, flags)
        finally:
            self.qmp("cont")

    def leave_bars_unassigned(self, bus, slot, bars, old_base):
        self.qmp("stop")
        try:
            self.power(True)
            if self.config(bus, slot, 0) != 0x10501af4:
                raise RuntimeError("GPU did not reappear after power-on")
            self.config(bus, slot, 4, 0, size="w")
            for index in range(len(bars)):
                self.config(bus, slot, 0x10 + index * 4, 0)
            # Reserve a different part of the dedicated port's existing
            # aperture. Leave all endpoint BAR programming to the guest.
            window = self.config(0, 5, 0x24)
            limit = (self.config(0, 5, 0x2c) << 32) | (window & 0xfff00000) | 0xfffff
            base = (old_base & ~0xfffff) + 0x100000
            if base + 0xfffff > limit:
                raise RuntimeError("bridge has no alternate 1 MiB prefetch aperture")
            self.config(0, 5, 0x28, base >> 32)
            self.config(0, 5, 0x24, (window & ~0xfff0) | ((base >> 16) & 0xfff0))
            return base
        finally:
            self.qmp("cont")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--cpus", type=int, choices=(1, 2, 4), default=1)
    parser.add_argument("--qemu", default=shutil.which("qemu-system-x86_64") or r"C:\Program Files\qemu\qemu-system-x86_64.exe")
    parser.add_argument("--firmware", type=Path)
    parser.add_argument("--timeout", type=float, default=300)
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--recovery", action="store_true",
                        help="run the fault-injected VirtIO recovery gate")
    modes.add_argument("--pcie-reinsert", action="store_true", help="verify a replacement with a changed PCI BAR")
    modes.add_argument("--pcie-power-cycle", action="store_true", help="verify changed-BAR recovery across a PCIe slot power cycle")
    modes.add_argument("--pcie-auto-bar", action="store_true", help="verify guest assignment of unconfigured GPU BARs")
    args = parser.parse_args()
    test_pcie = args.pcie_reinsert or args.pcie_power_cycle or args.pcie_auto_bar
    root = Path(__file__).resolve().parents[1]
    qemu = Path(args.qemu)
    firmware = args.firmware or qemu.parent / "share" / "edk2-x86_64-code.fd"
    if not qemu.is_file() or not firmware.is_file():
        parser.error("QEMU and firmware files must exist")
    out = root / "audit-artifacts" / f"stage20.14s-{args.cpus}cpu-{time.time_ns()}"
    out.mkdir(parents=True)
    feature = "stage20-14-single-test"
    if args.recovery:
        feature = "stage20-14-recovery-test"
    if test_pcie:
        feature = "stage20-14-reinsert-test"
    build = subprocess.run(
        ["cargo", "run", "--quiet", "--features",
         feature,
         "--", "--print-image"],
        cwd=root, text=True, capture_output=True,
    )
    (out / "build.log").write_text(build.stdout + build.stderr, encoding="utf-8")
    if build.returncode:
        print(build.stderr, file=sys.stderr)
        return 1
    serial = out / "serial.log"
    port = free_port()
    command = [str(qemu), "-accel", "tcg,tb-size=128", "-machine", "q35", "-m", "256M",
               "-smp", str(args.cpus), "-display", "none", "-serial", f"file:{serial}",
               "-no-reboot", "-qmp", f"tcp:127.0.0.1:{port},server=on,wait=off",
               "-device", "isa-debug-exit,iobase=0xf4,iosize=0x04",
               "-drive", f"if=pflash,format=raw,readonly=on,file={firmware}",
               "-drive", f"if=none,id=boot,format=raw,readonly=on,file={build.stdout.strip()}",
               "-device", "virtio-blk-pci,drive=boot,bootindex=1", "-vga", "std",
               "-device", "virtio-gpu-pci,id=gpu0,max_outputs=1"]
    if args.recovery:
        command += ["-device", "virtio-gpu-pci,id=gpu-spare,max_outputs=1"]
    qtest_port = None
    if test_pcie:
        qtest_port = free_port()
        command[-2:] = ["-global", "ICH9-LPC.acpi-pci-hotplug-with-bridge-support=off",
                        "-device", "pcie-root-port,id=gpu-port,bus=pcie.0,addr=0x5,chassis=5,pref64-reserve=4M",
                        "-device", "virtio-gpu-pci,id=gpu0,bus=gpu-port,addr=0x0,max_outputs=1",
                        "-qtest", f"tcp:127.0.0.1:{qtest_port},server=on,wait=off", "-qtest-log", str(out / "qtest.log")]
    flags = subprocess.CREATE_NO_WINDOW if os.name == "nt" else 0
    errors = []
    captured = False
    with (out / "qemu.log").open("w") as output:
        process = subprocess.Popen(command, cwd=root, stdout=output, stderr=output, creationflags=flags)
        started = time.time()
        try:
            sock, qmp = qmp_session(port, started + 30, out / "qmp.jsonl" if test_pcie else None)
            fixture_socket = None
            fixture = None
            removal = None
            replacement = None
            invalid_base = None
            bar_corrected = False
            replacement_captured = False
            if qtest_port is not None:
                fixture_socket = connect(qtest_port, started + 30)
                fixture = PcieFixture(fixture_socket.makefile("rw", encoding="utf-8", newline="\n"), qmp, not args.pcie_reinsert)
            while process.poll() is None:
                if time.time() - started > args.timeout:
                    errors.append("timeout")
                    break
                log = serial.read_text(errors="replace") if serial.exists() else ""
                if not args.recovery and not captured and READY in log:
                    captured = True
                    qmp("screendump", filename=str(out / "head0.ppm"), device="gpu0", head=0)
                if fixture is not None:
                    match = REMOVE.search(log)
                    if match and removal is None:
                        bus, slot = map(int, match.group(1, 2))
                        old_base = int(match[3], 16)
                        removal = (bus, slot, fixture.remove(bus, slot), old_base)
                    if removal and REMOVED in log and replacement is None:
                        if args.pcie_auto_bar:
                            replacement = fixture.leave_bars_unassigned(*removal)
                            bar_corrected = True
                        else:
                            invalid_base, replacement = fixture.insert(*removal)
                            (out / "bar-addresses.txt").write_text(
                                f"old BAR4={old_base:#x}\ninvalid BAR4={invalid_base:#x}\nnew BAR4={replacement:#x}\n",
                                encoding="utf-8",
                            )
                    if replacement and not bar_corrected and f"{BAR_REJECTED}{invalid_base:#x}.." in log:
                        fixture.correct_bar(bus, slot, replacement, removal[2][4] & 0xf)
                        bar_corrected = True
                    ready = REINSERT_BAR.search(log)
                    if bar_corrected and not replacement_captured and ready and int(ready[1], 16) == replacement:
                        qmp("screendump", filename=str(out / "replacement.ppm"), device="gpu1" if args.pcie_reinsert else "gpu0", head=0)
                        replacement_captured = True
                        if args.pcie_auto_bar:
                            (out / "bar-addresses.txt").write_text(
                                f"old BAR4={old_base:#x}\nguest-assigned BAR4={replacement:#x}\n",
                                encoding="utf-8",
                            )
                time.sleep(0.2)
            sock.close()
            if fixture_socket is not None:
                fixture_socket.close()
        except Exception as error:  # noqa: BLE001 - recorded as a failure
            errors.append(f"QMP: {error}")
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
    log = serial.read_text(errors="replace") if serial.exists() else ""
    if process.returncode != 33:
        errors.append(f"exit code {process.returncode}, expected 33")
    if args.recovery:
        for marker in (COMPLETION_FAULTS_PASS, RECOVERY_PASS):
            if marker not in log:
                errors.append(f"missing {marker!r}")
    elif PASS not in log:
        errors.append(f"missing {PASS!r}")
    if test_pcie:
        path = out / "replacement.ppm"
        if not path.is_file():
            errors.append("replacement scanout was not captured")
        else:
            width, height, pixels = read_ppm(path)
            if not width or not height or pixels != bytes((32, 196, 144)) * (width * height):
                errors.append("replacement scanout does not match the expected frame")
    if args.pcie_reinsert:
        trace = out / "qmp.jsonl"
        events = []
        if trace.is_file():
            events = [json.loads(line)["reply"] for line in trace.read_text(encoding="utf-8").splitlines()]
        if not any(event.get("event") == "DEVICE_DELETED" and event.get("data", {}).get("device") == "gpu0" for event in events):
            errors.append("missing QMP DEVICE_DELETED event for gpu0")
    if not args.recovery and (not captured or not (out / "head0.ppm").exists()):
        errors.append("single-output scanout was not captured")
    elif not args.recovery:
        width, height, pixels = read_ppm(out / "head0.ppm")
        for x, y, expected in ((width // 4, height // 4, COLOURS[0]),
                               (3 * width // 4, height // 4, COLOURS[1]),
                               (width // 4, 3 * height // 4, COLOURS[2]),
                               (3 * width // 4, 3 * height // 4, COLOURS[3])):
            offset = (y * width + x) * 3
            got = tuple(pixels[offset:offset + 3])
            if got != expected:
                errors.append(f"pixel ({x},{y}) captured {got}, expected {expected}")
    if errors:
        print("\n".join(errors), file=sys.stderr)
        print("FAILED; evidence:", out, file=sys.stderr)
        return 1
    detail = "recovery verified" if args.recovery else "single-output pixels verified"
    if args.pcie_reinsert:
        detail = "guest-observed PCIe reinsertion and changed-BAR pixels verified"
    if args.pcie_power_cycle:
        detail = "PCIe slot power cycle and changed-BAR pixels verified"
    if args.pcie_auto_bar:
        detail = "guest BAR assignment and replacement pixels verified"
    print(f"Stage 20.14S: PASS ({args.cpus} CPU, {detail}). Evidence: {out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
