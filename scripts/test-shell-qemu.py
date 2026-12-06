"""Exercise normal-boot PS/2 input through IOAPIC using QMP key events."""
import argparse
import json
import os
from pathlib import Path
import re
import runpy
import shutil
import socket
import struct
import subprocess
import sys
import time


def build_woven_shell(root):
    """Build WovenShell, the desktop session a system-apps image embeds
    (Stage 20.15), in its own target directory; returns the image path."""
    app_dir = root / 'apps' / 'woven-shell'
    env = os.environ.copy()
    env.pop('CARGO_BUILD_BUILD_DIR', None)
    env['CARGO_TARGET_DIR'] = str(app_dir / 'target')
    subprocess.run(['cargo', 'build', '--release'], cwd=app_dir, env=env, check=True)
    return app_dir / 'target' / 'x86_64-unknown-none' / 'release' / 'wovenhat-woven-shell'

def apps_installed_marker(app_count: int) -> str:
    """Kernel marker for a fully installed signed system-app catalog."""
    return (f'[APPS] {app_count} signed applications, licensed wallpaper, and licensed font installed; '
            'wallpaper VFS readback 43254 bytes, font VFS readback 621572 bytes')


def normal_boot_serial_errors(
    log: str, system_apps: bool, app_count: int | None = None, *, diagnostic: bool = True
) -> list[str]:
    """Reject fatal evidence even when all positive boot markers appeared.

    `app_count` is the number of applications in the packaged catalog
    manifest; it is required for a system-apps boot, so the expected install
    marker follows the catalog instead of a hard-coded count.
    """
    errors = []
    normalized = log.lower()
    for marker in ('kernel panic', 'panicked at', 'security violation', 'security: failed'):
        if marker in normalized:
            errors.append(f'Guest serial contains fatal evidence: {marker}')
    for line in log.splitlines():
        if line.startswith(('[BOOT]', '[SESSION]', '[APPS]', '[SMP]')) and ('FAILED' in line or ' FAIL' in line):
            errors.append(f'Contradictory normal boot failure marker: {line}')
    expected = ('[BOOT] desktop-first runtime ready' if system_apps
                else '[BOOT] shell-first runtime ready')
    if expected not in log:
        errors.append(f'Missing normal boot marker: {expected}')
    if system_apps:
        if app_count is None:
            raise ValueError('a system-apps boot needs the packaged app count')
        markers = [apps_installed_marker(app_count), '[SESSION] WovenShell desktop started']
        if diagnostic:
            markers.extend(('[SESSION] diagnostic console', '[SESSION] back to the desktop'))
        for marker in markers:
            if marker not in log:
                errors.append(f'Missing system-apps marker: {marker}')
    if diagnostic and '[SMP] acknowledged TLB shootdowns: PASSED' not in log:
        errors.append('Missing keyboard-driven SMP shell acceptance marker')
    return errors



def read_ppm(path: Path) -> tuple[int, int, bytes]:
    """Require a complete, non-uniform QEMU P6 framebuffer capture.

    A successful screendump command can still capture a blank screen. Keep
    the PPM as evidence and fail the normal desktop boot acceptance if it
    contains no visible content.
    """
    data = path.read_bytes()
    # QEMU's screendump uses binary P6 with an optional comment in its header.
    offset = 0
    tokens = []
    while len(tokens) < 4:
        while offset < len(data) and data[offset] in b' \t\r\n':
            offset += 1
        if offset < len(data) and data[offset] == ord('#'):
            end = data.find(b'\n', offset)
            if end < 0:
                raise ValueError('Unterminated PPM header comment')
            offset = end + 1
            continue
        start = offset
        while offset < len(data) and data[offset] not in b' \t\r\n#':
            offset += 1
        if start == offset:
            raise ValueError('Incomplete PPM header')
        tokens.append(data[start:offset])
    try:
        magic, width_raw, height_raw, maximum_raw = tokens
        width, height, maximum = int(width_raw), int(height_raw), int(maximum_raw)
    except ValueError as error:
        raise ValueError('Invalid PPM dimensions or color depth') from error
    if magic != b'P6' or width < 64 or height < 64 or maximum != 255:
        raise ValueError('Invalid QEMU desktop framebuffer format or dimensions')
    if offset >= len(data) or data[offset] not in b' \t\r\n':
        raise ValueError('Missing PPM pixel separator')
    # Exactly one delimiter follows maxval; further bytes are pixel content
    # and may legitimately start with whitespace.
    if data[offset:offset + 2] == b'\r\n':
        offset += 2
    else:
        offset += 1
    pixels = data[offset:]
    if len(pixels) != width * height * 3:
        raise ValueError('Truncated or oversized desktop framebuffer')
    return width, height, pixels


def validate_desktop_frame(path: Path) -> tuple[int, int]:
    """Require a complete, non-uniform QEMU P6 framebuffer capture."""
    width, height, pixels = read_ppm(path)
    first = pixels[:3]
    if all(pixels[index:index + 3] == first for index in range(0, len(pixels), 3)):
        raise ValueError('Desktop framebuffer is a uniform blank image')
    return width, height


def validate_splash_frame(path: Path) -> tuple[int, int, bytes]:
    """Require the production splash palette and substantial background."""
    width, height, pixels = read_ppm(path)
    colors = [pixels[index:index + 3] for index in range(0, len(pixels), 3)]
    background = sum(color == bytes((4, 12, 28)) for color in colors)
    gold = sum(color == bytes((255, 205, 96)) for color in colors)
    teal = sum(color == bytes((40, 220, 230)) for color in colors)
    if background < width * height * 3 // 4:
        raise ValueError('Splash does not retain the branded dark background')
    if gold < 100 or teal < 100:
        raise ValueError('Splash is missing its gold mark or teal wordmark')
    return width, height, pixels


def validate_phase_d_timing(log: str) -> None:
    """Require truthful pre-timer labeling and monotonic post-timer totals."""
    if '[BOOT PROFILE] KERNEL BOOT [1/7]: graphics surface ready timing=pre-timer' not in log:
        raise ValueError('The pre-timer graphics stage is not labeled truthfully')
    if 'scope=kernel-post-timer' not in log:
        raise ValueError('The kernel timer origin is missing')
    samples = re.findall(r'\[BOOT PROFILE\] KERNEL BOOT \[([^]]+)\]: .* '
                         r'delta_ticks=(\d+) total_ticks=(\d+)', log)
    stages = [stage for stage, _, _ in samples]
    for required in ('2/7', '3/7', '4/7', '5/7', '6/7', '7/7'):
        if required not in stages:
            raise ValueError(f'Missing timed kernel boot stage {required}')
    totals = [int(total) for _, _, total in samples]
    if totals != sorted(totals):
        raise ValueError('Kernel boot profile totals moved backwards')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--qemu', default=shutil.which('qemu-system-x86_64') or r'C:\Program Files\qemu\qemu-system-x86_64.exe')
    parser.add_argument('--firmware', type=Path)
    parser.add_argument('--firmware-vars', type=Path, help='matching writable OVMF VARS template')
    parser.add_argument('--cpus', type=int, choices=(1, 2, 4, 8, 12, 16), default=4)
    parser.add_argument('--memory', default='5G',
                        help='guest RAM passed to QEMU (5G configured to leave the 4 GiB usable floor after firmware reservations)')
    parser.add_argument('--system-apps', action='store_true',
                        help='build the production system-app image and verify normal-boot installation')
    parser.add_argument('--hardware-demo', action='store_true',
                        help='build the disposable demo image and verify demo sign-in')
    parser.add_argument('--accelerator', choices=('tcg', 'whpx'), default='tcg')
    parser.add_argument('--usb-boot', action='store_true',
                        help='boot the image as USB mass storage on a q35 xHCI controller')
    parser.add_argument('--usb-boot-diagnostics', action='store_true')
    parser.add_argument('--late-usb-storage', action='store_true',
                        help='attach a read-only USB disk after boot on an empty controller')
    parser.add_argument('--check-usb-browser', action='store_true')
    parser.add_argument('--ntfs-fixture', type=Path,
                        help='512-byte-sector NTFS volume with HELLO.TXT containing the second USB fixture payload')
    parser.add_argument('--usb-boot-preflight', action='store_true',
                        help='verify USB boot and demo sign-in through the first desktop frame')
    parser.add_argument('--supervisor-test', action='store_true',
                        help='run the signed-service crash/restart acceptance image')
    parser.add_argument('--woven-init-failure-test', action='store_true',
                        help='run WovenInit readiness-failure rollback acceptance')
    parser.add_argument('--phase-d-splash-test', action='store_true',
                        help='capture and verify splash-to-desktop framebuffer ownership')
    args = parser.parse_args()
    if args.ntfs_fixture and not args.check_usb_browser:
        parser.error('--ntfs-fixture requires --check-usb-browser')
    if args.check_usb_browser and not args.late_usb_storage:
        parser.error('--check-usb-browser requires --late-usb-storage')
    if args.late_usb_storage and (not args.usb_boot_preflight or args.usb_boot):
        parser.error('--late-usb-storage requires --usb-boot-preflight and a separate boot disk')
    if args.usb_boot_preflight:
        if args.supervisor_test or args.woven_init_failure_test or args.phase_d_splash_test:
            parser.error('--usb-boot-preflight requires the normal hardware-demo runtime')
        args.hardware_demo = True
        args.usb_boot = not args.late_usb_storage
    if (args.hardware_demo or args.supervisor_test or args.woven_init_failure_test
            or args.phase_d_splash_test):
        args.system_apps = True
    root = Path(__file__).resolve().parents[1]
    qemu = Path(args.qemu)
    firmware = args.firmware or qemu.parent / 'share' / 'edk2-x86_64-code.fd'
    firmware_vars = args.firmware_vars
    if not qemu.is_file() or not firmware.is_file() or (firmware_vars is not None and not firmware_vars.is_file()):
        parser.error('Set --qemu and --firmware to existing files.')
    # bootloader runs a nested `cargo install` in release mode. Sharing the
    # parent's release artifact/build directories deadlocks on Cargo's locks.
    # Keep the main build in the launcher-selected directories; only the nested
    # installer inherits dedicated project-local subdirectories.
    build_env = os.environ.copy()
    feature_arguments = []
    app_count = None
    if args.system_apps:
        # Acceptance only: production images must replace this deterministic
        # root with a provisioned release public key.
        test_public_key = 'd75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a'
        package_env = os.environ.copy()
        package_env.setdefault('WOVENHAT_APP_TRUSTED_PUBLIC_KEY_HEX', test_public_key)
        subprocess.run(
            [sys.executable, str(root / 'scripts' / 'package-system-apps.py'), '--version', '0.8.0'],
            cwd=root,
            env=package_env,
            check=True,
        )
        output = root / 'target' / 'system-apps' / '0.8.0'
        manifest = json.loads((output / 'manifest.json').read_text(encoding='utf-8'))
        packages = {item['id']: output / item['package'] for item in manifest['apps']}
        app_count = len(manifest['apps'])
        build_env['WOVENHAT_CALCULATOR_IMAGE'] = str(packages['woven-calculator'])
        build_env['WOVENHAT_TERMINAL_IMAGE'] = str(packages['woven-terminal'])
        build_env['WOVENHAT_FILES_IMAGE'] = str(packages['woven-files'])
        build_env['WOVENHAT_MONITOR_IMAGE'] = str(packages['woven-monitor'])
        build_env['WOVENHAT_SETTINGS_IMAGE'] = str(packages['woven-settings'])
        build_env['WOVENHAT_SECURITY_IMAGE'] = str(packages['woven-security'])
        build_env['WOVENHAT_EDITOR_IMAGE'] = str(packages['woven-editor'])
        build_env['WOVENHAT_IMAGES_IMAGE'] = str(packages['woven-images'])
        build_env['WOVENHAT_UPDATE_IMAGE'] = str(packages['woven-update'])
        build_env['WOVENHAT_STORE_IMAGE'] = str(packages['woven-store'])
        build_env['WOVENHAT_INSTALLER_IMAGE'] = str(packages['woven-installer'])
        package_service = subprocess.check_output(
            [sys.executable, str(root / 'scripts' / 'build-package-service.py')],
            cwd=root,
            env=package_env,
            text=True,
        ).strip()
        build_env['WOVENHAT_PACKAGE_IMAGE'] = package_service
        build_env['WOVENHAT_SEARCH_IMAGE'] = subprocess.check_output(
            [sys.executable, str(root / 'scripts' / 'build-search-service.py')],
            cwd=root,
            env=package_env,
            text=True,
        ).strip()
        build_env.setdefault('WOVENHAT_APP_TRUSTED_PUBLIC_KEY_HEX', test_public_key)
        build_env['WOVENHAT_SHELL_IMAGE'] = str(build_woven_shell(root))
        feature = ('woven-init-failure-test' if args.woven_init_failure_test
                   else 'stage31-service-supervisor-test' if args.supervisor_test
                   else 'hardware-demo' if args.hardware_demo else 'system-apps')
        feature_arguments = ['--features', feature]
    if args.usb_boot_diagnostics:
        feature_arguments += ['--features', 'usb-boot-diagnostics']
    cargo_command = ['cargo']
    target_arguments = []
    for variable, setting, default in (
            ('CARGO_TARGET_DIR', 'build.target-dir', 'target'),
            ('CARGO_BUILD_BUILD_DIR', 'build.build-dir', '.cargo-build')):
        directory = Path(build_env.get(variable, str(root / default)))
        if not directory.is_absolute():
            directory = root / directory
        if variable == 'CARGO_TARGET_DIR':
            target_arguments = ['--target-dir', str(directory)]
        else:
            cargo_command.extend(['--config', setting + '=' + json.dumps(str(directory))])
        build_env[variable] = str(directory / 'bootloader')
    image = subprocess.check_output(
        cargo_command + ['run', '--quiet', '--release'] + feature_arguments + target_arguments + ['--', '--print-image'],
        cwd=root, env=build_env, text=True).strip()
    # Keep evidence for each CPU/boot mode distinct; a later run must not
    # silently overwrite the previous run's serial or QEMU logs.
    out = root / 'target' / 'shell-regression' / (
        f'{"phase-d" if args.phase_d_splash_test else "system-apps" if args.system_apps else "diagnostic"}'
        f'{"-usb" if args.usb_boot else ""}-{args.cpus}cpu-{time.time_ns()}'
    )
    out.mkdir(parents=True, exist_ok=False)
    if args.usb_boot_preflight:
        tested_image = out / 'wovenhat-usb-preflight.img'
        shutil.copyfile(image, tested_image)
        image = str(tested_image)
    serial = out / 'serial.log'
    serial.write_text('')
    vars_copy = None
    if firmware_vars is not None:
        vars_copy = out / 'OVMF_VARS.fd'
        shutil.copyfile(firmware_vars, vars_copy)
    with socket.socket() as reservation:
        reservation.bind(('127.0.0.1', 0))
        port = reservation.getsockname()[1]
    boot_devices = (['-device', 'qemu-xhci,id=boot-xhci',
                     '-device', 'usb-storage,bus=boot-xhci.0,drive=boot,bootindex=1']
                    if args.usb_boot else ['-device', 'virtio-blk-pci,drive=boot,bootindex=1'])
    accelerator = 'whpx' if args.accelerator == 'whpx' else 'tcg,tb-size=128'
    if args.late_usb_storage:
        external = out / 'external.img'
        fixture = runpy.run_path(str(root / 'scripts' / 'test-stage13-17-foreign-disk.py'))
        fixture['foreign_fat32'](external)
        second = out / 'external-second.img'
        data = b'USB disk two payload!\n'
        if args.ntfs_fixture:
            volume = args.ntfs_fixture.read_bytes()
            if volume[3:11] != b'NTFS    ' or len(volume) % 512 or len(volume) > (80000 - 2048) * 512:
                parser.error('the NTFS fixture must be a standalone volume that fits in the test partition')
            partition_kind = 0x07
        else:
            fixture['foreign_fat32'](second)
            volume = bytearray(second.read_bytes())
            reserved, = struct.unpack_from('<H', volume, 14)
            fat_size, = struct.unpack_from('<I', volume, 36)
            root_offset = (reserved + 2 * fat_size) * 512
            file_size = 257 * 1024
            struct.pack_into('<I', volume, root_offset + 28, file_size)
            last_cluster = 2 + file_size // 512
            for fat_sector in (reserved, reserved + fat_size):
                for cluster in range(3, last_cluster + 1):
                    next_cluster = cluster + 1 if cluster < last_cluster else 0x0fffffff
                    struct.pack_into('<I', volume, fat_sector * 512 + cluster * 4, next_cluster)
            file_offset = root_offset + 512
            volume[file_offset:file_offset + file_size] = data.ljust(file_size, b' ')
            partition_kind = 0x0c
        # The first FAT32-typed partition has no filesystem. Explorer must
        # find the next valid partition and read its file past the VFS limit.
        mbr = bytearray(512)
        struct.pack_into('<B3xB3xII', mbr, 446, 0, 0x0c, 1, 2047)
        struct.pack_into('<B3xB3xII', mbr, 462, 0, partition_kind, 2048, len(volume) // 512)
        mbr[510:] = b'\x55\xaa'
        with second.open('wb') as disk:
            disk.write(mbr)
            disk.seek(2048 * 512)
            disk.write(volume)
            disk.truncate(80000 * 512)
        data = data.ljust(8192, b' ')
        raw_only = out / 'external-raw.img'
        with raw_only.open('xb') as disk:
            disk.truncate(2 * 1024 * 1024)
        boot_devices += ['-device', 'qemu-xhci,id=external-xhci',
                         '-drive', f'if=none,id=external,format=raw,readonly=on,file={external}',
                         '-drive', f'if=none,id=external-second,format=raw,readonly=on,file={second}',
                         '-drive', f'if=none,id=external-raw,format=raw,readonly=on,file={raw_only}']
    command = [str(qemu), '-accel', accelerator, '-machine',
               'q35' if args.usb_boot or args.late_usb_storage else 'pc', '-m', args.memory, '-smp', str(args.cpus),
               '-display', 'none', '-serial', f'file:{serial}', '-no-reboot',
               '-qmp', f'tcp:127.0.0.1:{port},server=on,wait=off',
               '-drive', f'if=pflash,unit=0,format=raw,readonly=on,file={firmware}',
               *(['-drive', f'if=pflash,unit=1,format=raw,file={vars_copy}'] if vars_copy is not None else []),
               '-drive', f'if=none,id=boot,format=raw,readonly=on,file={image}',
               *boot_devices]
    if args.supervisor_test or args.woven_init_failure_test:
        command.insert(command.index('-drive'), '-device')
        command.insert(command.index('-drive'), 'isa-debug-exit,iobase=0xf4,iosize=0x04')
    flags = subprocess.CREATE_NO_WINDOW if os.name == 'nt' else 0
    with (out / 'qemu.log').open('w') as errors:
        process = subprocess.Popen(command, cwd=root, stdout=errors, stderr=errors, creationflags=flags)
        try:
            if args.phase_d_splash_test:
                splash_marker = '[PHASE D] splash visible owner=terminal'
                deadline = time.monotonic() + 180
                while splash_marker not in serial.read_text(errors='replace'):
                    if process.poll() is not None or time.monotonic() > deadline:
                        raise RuntimeError('Splash ownership marker was not reached')
                    time.sleep(0.05)
                with socket.create_connection(('127.0.0.1', port), timeout=5) as connection:
                    stream = connection.makefile('rwb')
                    json.loads(stream.readline())

                    def phase_d_execute(qmp_command, arguments=None):
                        request = {'execute': qmp_command}
                        if arguments is not None:
                            request['arguments'] = arguments
                        stream.write((json.dumps(request) + '\n').encode())
                        stream.flush()
                        while True:
                            response = json.loads(stream.readline())
                            if 'error' in response:
                                raise RuntimeError(response['error'])
                            if 'return' in response:
                                return response['return']

                    phase_d_execute('qmp_capabilities')
                    splash = out / 'splash-terminal-owned.ppm'
                    phase_d_execute('screendump', {'filename': str(splash)})
                    try:
                        splash_width, splash_height, splash_pixels = validate_splash_frame(splash)
                    except ValueError as error:
                        raise RuntimeError(f'Invalid Phase D splash framebuffer: {error}') from error

                    handoff_marker = '[PHASE D] display handoff owner=desktop'
                    desktop_marker = '[BOOT] desktop-first runtime ready'
                    deadline = time.monotonic() + 240
                    while True:
                        evidence = serial.read_text(errors='replace')
                        if handoff_marker in evidence and desktop_marker in evidence:
                            break
                        if process.poll() is not None or time.monotonic() > deadline:
                            raise RuntimeError('Desktop ownership handoff was not reached')
                        time.sleep(0.05)
                    # Let one additional desktop frame settle before capture.
                    time.sleep(1)
                    desktop = out / 'desktop-after-handoff.ppm'
                    phase_d_execute('screendump', {'filename': str(desktop)})
                    desktop_width, desktop_height, desktop_pixels = read_ppm(desktop)
                    if (desktop_width, desktop_height) != (splash_width, splash_height):
                        raise RuntimeError('Framebuffer geometry changed across ownership handoff')
                    changed = sum(
                        splash_pixels[index:index + 3] != desktop_pixels[index:index + 3]
                        for index in range(0, len(splash_pixels), 3)
                    )
                    if changed < splash_width * splash_height // 4:
                        raise RuntimeError('Desktop did not materially replace the splash frame')
                    evidence = serial.read_text(errors='replace')
                    try:
                        validate_phase_d_timing(evidence)
                    except ValueError as error:
                        raise RuntimeError(f'Invalid Phase D timing evidence: {error}') from error
                    if evidence.index(splash_marker) >= evidence.index(handoff_marker):
                        raise RuntimeError('Desktop handoff preceded splash ownership')
                    if any(fatal in evidence.lower() for fatal in
                           ('kernel panic', 'panicked at', 'security violation', 'security: failed')):
                        raise RuntimeError('Fatal evidence appeared during Phase D acceptance')
                    print(f'Phase D splash/ownership/timing: PASS ({args.cpus} CPU)', flush=True)
                    print(f'Framebuffer: {splash_width}x{splash_height}; changed pixels: {changed}', flush=True)
                    print('Evidence:', out)
                    return 0
            if args.supervisor_test or args.woven_init_failure_test:
                if args.woven_init_failure_test:
                    markers = ('[PHASE C] WovenInit readiness failure rollback: PASSED',)
                else:
                    markers = (
                        '[STAGE31 SUPERVISOR] update recovery: PASSED',
                        '[STAGE31 SUPERVISOR] search recovery: PASSED',
                    )
                deadline = time.monotonic() + 240
                while not all(marker in serial.read_text(errors='replace') for marker in markers):
                    if process.poll() is not None or time.monotonic() > deadline:
                        evidence = serial.read_text(errors='replace')
                        supervisor_lines = [
                            line for line in evidence.splitlines()
                            if '[STAGE31 SUPERVISOR]' in line
                            or 'panic' in line.lower()
                            or 'security violation' in line.lower()
                        ]
                        reason = ('QEMU exited with status ' + str(process.poll())
                                  if process.poll() is not None else 'recovery marker timeout')
                        raise RuntimeError(
                            'Service supervisor recovery gate failed: ' + reason
                            + '\\nSupervisor/fatal serial evidence:\\n'
                            + '\\n'.join(supervisor_lines[-40:])
                            + '\\nLast serial lines:\\n'
                            + '\\n'.join(evidence.splitlines()[-35:])
                            + '\\nSerial log: ' + str(serial)
                            + '\\nQEMU log: ' + str(out / 'qemu.log')
                        )
                    time.sleep(0.1)
                exit_status = process.wait(timeout=5)
                evidence = serial.read_text(errors='replace')
                if exit_status != 33:
                    raise RuntimeError(f'Service supervisor gate exited with status {exit_status}')
                failures = []
                lowered = evidence.lower()
                for fatal in ('kernel panic', 'panicked at', 'security violation', 'security: failed'):
                    if fatal in lowered:
                        failures.append(f'Guest serial contains fatal evidence: {fatal}')
                if '[STAGE31 SUPERVISOR] update recovery: timeout' in evidence:
                    failures.append('Supervisor recovery timed out')
                if '[STAGE31 SUPERVISOR] search recovery: timeout' in evidence:
                    failures.append('Search supervisor recovery timed out')
                if failures:
                    raise RuntimeError('; '.join(failures))
                print(('WovenInit readiness failure rollback: PASS'
                       if args.woven_init_failure_test
                       else 'Signed service supervisor crash/restart: PASS'), flush=True)
                print('Serial log:', serial)
                print('UEFI image:', image)
                return 0
            deadline = time.monotonic() + 180
            expected_boot = ('[BOOT] desktop-first runtime ready' if args.system_apps
                             else '[BOOT] shell-first runtime ready')
            while expected_boot not in serial.read_text(errors='replace'):
                if process.poll() is not None or time.monotonic() > deadline:
                    raise RuntimeError('Normal boot failed; inspect shell-regression logs')
                time.sleep(0.1)
            if args.usb_boot_diagnostics:
                boot_log = serial.read_text(errors='replace')
                if '[USB DIAGNOSTIC] controller results displayed' not in boot_log:
                    raise RuntimeError(f'USB diagnostic screen was not reached; evidence: {out}')
            if args.system_apps and apps_installed_marker(app_count) not in serial.read_text(errors='replace'):
                raise RuntimeError('Production system-app catalog was not installed; inspect shell-regression logs')
            if args.system_apps and '[WOVENINIT] essential services ready mask=0xf' not in serial.read_text(errors='replace'):
                raise RuntimeError('WovenInit essential readiness barrier was not reached; inspect shell-regression logs')
            if args.hardware_demo and '[DEMO] sample accounts installed in volatile VFS (ada, lin)' not in serial.read_text(errors='replace'):
                raise RuntimeError('Hardware-demo accounts were not provisioned; inspect shell-regression logs')
            time.sleep(1)
            with socket.create_connection(('127.0.0.1', port), timeout=5) as connection:
                stream = connection.makefile('rwb')
                json.loads(stream.readline())

                def execute(command, arguments=None):
                    request = {'execute': command}
                    if arguments is not None:
                        request['arguments'] = arguments
                    stream.write((json.dumps(request) + '\n').encode())
                    stream.flush()
                    while True:
                        response = json.loads(stream.readline())
                        if 'error' in response:
                            raise RuntimeError(response['error'])
                        if 'return' in response:
                            return response['return']

                execute('qmp_capabilities')
                if args.late_usb_storage:
                    baseline = '[USB] deferred enumeration found no storage: keyboards=0 mice=0'
                    deadline = time.monotonic() + 30
                    while baseline not in serial.read_text(errors='replace'):
                        if process.poll() is not None or time.monotonic() > deadline:
                            raise RuntimeError(f'Empty xHCI controller did not start; evidence: {out}')
                        time.sleep(0.1)
                    execute('device_add', {'driver': 'usb-storage', 'bus': 'external-xhci.0',
                                           'drive': 'external', 'id': 'external-stick'})
                    deadline = time.monotonic() + 30
                    mounted = '[FS] FAT32/WovenFS mounted at /mnt from xhci0; imported 1 entries'
                    while True:
                        evidence = serial.read_text(errors='replace')
                        if mounted in evidence and '[USB MOUNT] /usb/1 read-only entries=1' in evidence:
                            break
                        if process.poll() is not None or time.monotonic() > deadline:
                            raise RuntimeError(f'USB hotplug or FAT32 mount was not observed; evidence: {out}')
                        time.sleep(0.1)
                    execute('device_add', {'driver': 'usb-storage', 'bus': 'external-xhci.0',
                                           'drive': 'external-second', 'id': 'external-stick-second'})
                    deadline = time.monotonic() + 30
                    while True:
                        second_disk = re.search(
                            r'mass storage on port (\d+): 80000 blocks of 512 bytes \(disk 2\)',
                            serial.read_text(errors='replace'),
                        )
                        contents = serial.read_text(errors='replace')
                        ntfs_ready = not args.ntfs_fixture or '[USB NTFS] /usb/2 read-only' in contents
                        if second_disk and ntfs_ready and '[USB MOUNT] /usb/2 read-only entries=1' in contents:
                            break
                        if process.poll() is not None or time.monotonic() > deadline:
                            raise RuntimeError(f'Second USB disk was not enumerated; evidence: {out}')
                        time.sleep(0.1)
                if args.system_apps:
                    # The desktop session holds the keyboard (Stage 20.15):
                    # F12 switches to the diagnostic console first.
                    deadline = time.monotonic() + 60
                    while '[SESSION] WovenShell desktop started' not in serial.read_text(errors='replace'):
                        if process.poll() is not None or time.monotonic() > deadline:
                            raise RuntimeError('The desktop session did not start; inspect shell-regression logs')
                        time.sleep(0.1)
                    if args.hardware_demo:
                        deadline = time.monotonic() + 60
                        while 'woven-shell: desktop ready' not in serial.read_text(errors='replace'):
                            if process.poll() is not None or time.monotonic() > deadline:
                                raise RuntimeError('The desktop did not become input-ready; inspect shell-regression logs')
                            time.sleep(0.1)
                        # Let the compositor publish the shell's input focus
                        # after its first frame before injecting the PIN.
                        time.sleep(1)
                        for key in ['1', '2', '3', '4', 'ret']:
                            execute('input-send-event', {'events': [
                                {'type': 'key', 'data': {'down': True, 'key': {'type': 'qcode', 'data': key}}},
                                {'type': 'key', 'data': {'down': False, 'key': {'type': 'qcode', 'data': key}}},
                            ]})
                            time.sleep(0.08)
                            time.sleep(0.12)
                        deadline = time.monotonic() + 15
                        while 'woven-shell: signed in: ada' not in serial.read_text(errors='replace'):
                            if process.poll() is not None or time.monotonic() > deadline:
                                if process.poll() is None:
                                    registers = execute('human-monitor-command', {'command-line': 'info registers'})
                                    (out / 'sign-in-timeout-registers.txt').write_text(registers, encoding='utf-8')
                                raise RuntimeError(f'The demo account did not sign in; evidence: {out}')
                            time.sleep(0.1)
                    time.sleep(2)
                    # Retain the framebuffer *before* switching to diagnostics.
                    # A serial startup marker alone cannot prove that a desktop
                    # frame is visible; reviewers must inspect this image.
                    screenshot = out / 'desktop-before-f12.ppm'
                    execute('screendump', {'filename': str(screenshot)})
                    if not screenshot.is_file() or screenshot.stat().st_size == 0:
                        raise RuntimeError('No pre-diagnostic display screenshot was captured')
                    try:
                        frame_width, frame_height = validate_desktop_frame(screenshot)
                    except ValueError as error:
                        raise RuntimeError(f'Invalid pre-F12 desktop framebuffer: {error}') from error
                    print(f'Normal desktop first-frame evidence: {frame_width}x{frame_height}', flush=True)
                    if args.check_usb_browser:
                        execute('device_add', {'driver': 'usb-tablet',
                                               'bus': 'external-xhci.0', 'id': 'test-tablet'})
                        time.sleep(1)

                        def wait_usb_marker(marker, previous=0):
                            deadline = time.monotonic() + 25
                            while serial.read_text(errors='replace').count(marker) <= previous:
                                if process.poll() is not None or time.monotonic() > deadline:
                                    raise RuntimeError(f'Missing {marker}; evidence: {out}')
                                time.sleep(0.1)

                        def keypress(key):
                            execute('send-key', {'keys': [{'type': 'qcode', 'data': key}],
                                                 'hold-time': 40})
                            time.sleep(0.15)

                        def left_button(down):
                            execute('input-send-event', {'events': [
                                {'type': 'btn', 'data': {'button': 'left', 'down': down}},
                            ]})
                            time.sleep(0.2)

                        def click_at(x, y):
                            execute('input-send-event', {'events': [
                                {'type': 'abs', 'data': {'axis': 'x',
                                 'value': round(x * 32767 / (frame_width - 1))}},
                                {'type': 'abs', 'data': {'axis': 'y',
                                 'value': round(y * 32767 / (frame_height - 1))}},
                            ]})
                            time.sleep(0.35)
                            left_button(True)
                            left_button(False)

                        def preview_marker(payload):
                            checksum = 0x811c9dc5
                            for byte in payload:
                                checksum = ((checksum ^ byte) * 0x01000193) & 0xffffffff
                            return f'WovenFiles: USB preview fnv1a={checksum}\n'

                        keypress('f1')
                        time.sleep(1)
                        for key in ('f', 'i', 'l', 'e', 's', 'ret'):
                            keypress(key)
                            time.sleep(0.35)
                        wait_usb_marker('woven-shell: window opened: WovenHat Explorer')
                        time.sleep(1)
                        refresh_marker = 'WovenFiles: pointer refreshed'
                        click_at(692, 122)
                        wait_usb_marker(refresh_marker)
                        pressed_marker = 'WovenFiles: refresh pressed'
                        presses = serial.read_text(errors='replace').count(pressed_marker)
                        left_button(True)
                        wait_usb_marker(pressed_marker, presses)
                        keypress('f3')
                        wait_usb_marker('WovenFiles: pointer cancelled')
                        left_button(False)
                        for _ in range(3):
                            keypress('f3')
                        wait_usb_marker('woven-shell: workspace 1')
                        keypress('r')
                        wait_usb_marker('WovenFiles: keyboard refreshed')
                        if serial.read_text(errors='replace').count(refresh_marker) != 1:
                            raise RuntimeError(f'Cancelled Refresh changed the directory; evidence: {out}')
                        # The first window starts at (40, 40). The sidebar link
                        # is at client y=136, and directory rows start at y=114.
                        rendered_text = []
                        for disk, row, payload in ((1, 164, fixture['CONTENT']), (2, 184, data)):
                            root_marker = 'WovenFiles: location /usb\n'
                            previous = serial.read_text(errors='replace').count(root_marker)
                            click_at(80, 186)
                            wait_usb_marker(root_marker, previous)
                            execute('screendump', {'filename': str(out / f'usb-root-{disk}.ppm')})
                            click_at(255, row)
                            wait_usb_marker(f'WovenFiles: location /usb/{disk}\n')
                            execute('screendump', {'filename': str(out / f'usb-directory-{disk}.ppm')})
                            click_at(255, 164)
                            wait_usb_marker(preview_marker(payload))
                            screenshot = out / f'usb-files-disk-{disk}.ppm'
                            deadline = time.monotonic() + 25
                            while True:
                                execute('screendump', {'filename': str(screenshot)})
                                width, _, pixels = read_ppm(screenshot)
                                # Left border of the preview pane in the first Files window.
                                border = (456 * width + 238) * 3
                                # Compare the text area only, excluding the label,
                                # cursor and directory rows.
                                text = b''.join(
                                    pixels[(y * width + 308) * 3:(y * width + 600) * 3]
                                    for y in range(459, 482)
                                )
                                if (pixels[border:border + 3] == bytes((40, 40, 60))
                                        and text not in rendered_text):
                                    rendered_text.append(text)
                                    break
                                if process.poll() is not None or time.monotonic() > deadline:
                                    raise RuntimeError(f'Files preview was not presented; evidence: {out}')
                                time.sleep(0.2)
                            print(f'Files USB preview: disk {disk} matched the fixture bytes', flush=True)
                        execute('device_add', {'driver': 'usb-storage', 'bus': 'external-xhci.0',
                                               'drive': 'external-raw', 'id': 'external-stick-raw'})
                        wait_usb_marker('[USB MOUNT] /usb/3 failed:')
                        keypress('f12')
                        wait_usb_marker('[SESSION] diagnostic console')
                        for key in ('u', 's', 'b', 'r', 'e', 'a', 'd', 'spc', '3', 'spc', '0', 'ret'):
                            keypress(key)
                        wait_usb_marker('[USB RAW] read 512 bytes disk=3 lba=0')
                        keypress('f12')
                        wait_usb_marker('[SESSION] back to the desktop')
                    if not args.usb_boot_preflight:
                        execute('send-key', {'keys': [{'type': 'qcode', 'data': 'f12'}], 'hold-time': 40})
                        deadline = time.monotonic() + 30
                        while '[SESSION] diagnostic console' not in serial.read_text(errors='replace'):
                            if process.poll() is not None or time.monotonic() > deadline:
                                raise RuntimeError('F12 did not open the diagnostic console; inspect shell-regression logs')
                            time.sleep(0.1)
                if not args.usb_boot_preflight:
                    for key in list('smptest') + ['ret']:
                        execute('send-key', {'keys': [{'type': 'qcode', 'data': key}], 'hold-time': 40})
                        time.sleep(0.1)
                    # The SMP shell command runs the full migration/TLB suite on
                    # every requested CPU.  Under host TCG, the 16-CPU profile
                    # can legitimately take several minutes even though the
                    # guest is making progress; keep the normal 60-second gate
                    # for the supported 1/2/4/8 profiles and give the largest
                    # bounded profile a proportional diagnostic window.
                    smp_deadline = 300 if args.cpus == 16 else 60
                    deadline = time.monotonic() + smp_deadline
                    while '[SMP] acknowledged TLB shootdowns: PASSED' not in serial.read_text(errors='replace'):
                        if process.poll() is not None or time.monotonic() > deadline:
                            raise RuntimeError('Keyboard/SMP shell command failed; inspect shell-regression logs')
                        time.sleep(0.1)
                    if args.system_apps:
                        # Return to the graphical desktop through real QMP keyboard
                        # input after verifying the diagnostic console's SMP path.
                        execute('send-key', {'keys': [{'type': 'qcode', 'data': 'f12'}], 'hold-time': 40})
                        deadline = time.monotonic() + 30
                        while '[SESSION] back to the desktop' not in serial.read_text(errors='replace'):
                            if process.poll() is not None or time.monotonic() > deadline:
                                raise RuntimeError('F12 did not return focus to WovenShell')
                            time.sleep(0.1)
                        time.sleep(1)
                        restored = out / 'desktop-after-f12-return.ppm'
                        execute('screendump', {'filename': str(restored)})
                        if not restored.is_file() or restored.stat().st_size == 0:
                            raise RuntimeError('No restored-desktop framebuffer was captured')
                        try:
                            validate_desktop_frame(restored)
                        except ValueError as error:
                            raise RuntimeError(f'Invalid restored desktop framebuffer: {error}') from error
                if args.late_usb_storage:
                    execute('device_del', {'id': 'external-stick-second'})
                    disconnect = f'[USB] disconnected on port {second_disk[1]}\n'
                    deadline = time.monotonic() + 30
                    while True:
                        evidence = serial.read_text(errors='replace')
                        if disconnect in evidence and '[USB MOUNT] /usb/2 detached' in evidence:
                            break
                        if process.poll() is not None or time.monotonic() > deadline:
                            raise RuntimeError(f'Second USB disk removal was not observed; evidence: {out}')
                        time.sleep(0.1)
                # Check the complete serial trace, not just the positive marker
                # that ended the polling loop. A panic after boot is a failure.
                evidence = serial.read_text(errors='replace')
                failures = normal_boot_serial_errors(
                    evidence, args.system_apps, app_count, diagnostic=not args.usb_boot_preflight
                )
                if args.usb_boot_preflight:
                    expected = (
                        f"[SMP] online={args.cpus} expected={args.cpus} ",
                        "[USB] mass storage on port ",
                        "woven-shell: signed in: ada",
                    )
                    failures.extend(f"Missing USB preflight marker: {marker}" for marker in expected
                                    if marker not in evidence)
                if failures:
                    raise RuntimeError('; '.join(failures))
                # With -no-reboot a guest crash also exits QEMU with status 0,
                # so the guest must still be running when the harness quits.
                if process.poll() is not None:
                    raise RuntimeError('QEMU exited before the harness requested quit')
                try:
                    execute('quit')
                except (ConnectionResetError, BrokenPipeError, json.JSONDecodeError):
                    # QEMU can tear down the QMP socket before its 'quit'
                    # reply is read (observed: reset with QEMU still alive,
                    # then a clean exit). Completion is proven below by the
                    # exit status and a final serial check, not by the reply.
                    pass
            exit_status = process.wait(timeout=5)
            if exit_status != 0:
                raise RuntimeError(f'QEMU exited with status {exit_status} after quit')
            # The guest ran until QEMU stopped; re-check everything it logged.
            failures = normal_boot_serial_errors(
                serial.read_text(errors='replace'), args.system_apps, app_count,
                diagnostic=not args.usb_boot_preflight,
            )
            if failures:
                raise RuntimeError('; '.join(failures))
        finally:
            if process.poll() is None:
                process.kill()
                process.wait(timeout=5)
    if args.usb_boot_preflight:
        print(f'USB boot preflight: PASS ({args.cpus} CPUs, {args.accelerator})')
    elif args.hardware_demo:
        print(f'Hardware demo: sign-in + {app_count} applications + desktop + PS/2 IOAPIC + smptest: PASS')
    else:
        print('Normal release shell + PS/2 IOAPIC + smptest: PASS')
    print('Serial log:', serial)
    print('UEFI image:', image)
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
