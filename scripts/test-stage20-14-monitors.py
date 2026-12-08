"""Stage 20.14a: two monitors through virtio-gpu.

Boots the stage20-14-test kernel on q35 with the standard VGA as the boot
console and a virtio-gpu with two outputs (id gpu0). The kernel takes the GPU
over, gives each head a 640x400 resource and draws:

  head 0  an exact gradient: R = x*255/639, G = y*255/399, B = 0x40
  head 1  a 16-pixel checkerboard of (0x20,0x40,0xc0) and (0xf0,0xd0,0x20)

When it prints its ready line, this harness captures each head from the host
with QMP screendump and requires every pixel to match.
"""
import argparse
import json
import os
from pathlib import Path
import shutil
import socket
import subprocess
import sys
import time

READY = '[S20.14] ready for capture'
VIRGL_READY = '[S20.14] VIRGL context/resource/command lifecycle PASS'
VIRGL_2D_READY = '[S20.14] VIRGL 2D scanout ready'
VIRGL_3D_READY = '[S20.14] VIRGL 3D scanout ready'
VIRGL_READBACK_PASS = '[S20.14] VIRGL readback pixels: PASSED'
PASS_MARKER = '[S20.14] two monitors: PASSED'
WIDTH, HEIGHT = 640, 400


def expected(head, x, y):
    if head == 0:
        return (x * 255 // (WIDTH - 1), y * 255 // (HEIGHT - 1), 0x40)
    return (0x20, 0x40, 0xc0) if (x // 16 + y // 16) % 2 == 0 else (0xf0, 0xd0, 0x20)


def read_ppm(path):
    data = path.read_bytes()
    parts = []
    index = 0
    while len(parts) < 4:
        while data[index:index + 1].isspace():
            index += 1
        if data[index:index + 1] == b'#':
            index = data.index(b'\n', index) + 1
            continue
        start = index
        while not data[index:index + 1].isspace():
            index += 1
        parts.append(data[start:index])
    index += 1
    if parts[0] != b'P6' or parts[3] != b'255':
        raise ValueError(f'unexpected PPM header {parts}')
    return int(parts[1]), int(parts[2]), data[index:]


def head_errors(head, path):
    width, height, pixels = read_ppm(path)
    if (width, height) != (WIDTH, HEIGHT):
        return [f'head {head} capture is {width}x{height}, expected {WIDTH}x{HEIGHT}']
    wrong = 0
    first = None
    for y in range(HEIGHT):
        for x in range(WIDTH):
            offset = (y * WIDTH + x) * 3
            got = tuple(pixels[offset:offset + 3])
            if got != expected(head, x, y):
                wrong += 1
                if first is None:
                    first = (x, y, got, expected(head, x, y))
    return [f'head {head}: {wrong} pixels differ, first {first}'] if wrong else []


def free_port():
    with socket.socket() as probe:
        probe.bind(('127.0.0.1', 0))
        return probe.getsockname()[1]


def capture_x11(title, path):
    """Read the host's SDL client window from an isolated X11 server."""
    import ctypes as c

    x11 = c.CDLL('libX11.so.6')
    display_t, window_t = c.c_void_p, c.c_ulong

    def bind(name, result, *arguments):
        function = getattr(x11, name)
        function.restype = result
        function.argtypes = arguments
        return function

    open_display = bind('XOpenDisplay', display_t, c.c_char_p)
    close_display = bind('XCloseDisplay', c.c_int, display_t)
    root_window = bind('XDefaultRootWindow', window_t, display_t)
    query = bind('XQueryTree', c.c_int, display_t, window_t, c.POINTER(window_t),
                 c.POINTER(window_t), c.POINTER(c.POINTER(window_t)), c.POINTER(c.c_uint))
    fetch_name = bind('XFetchName', c.c_int, display_t, window_t, c.POINTER(c.c_void_p))
    free = bind('XFree', c.c_int, c.c_void_p)
    geometry = bind('XGetGeometry', c.c_int, display_t, window_t, c.POINTER(window_t),
                    c.POINTER(c.c_int), c.POINTER(c.c_int), *([c.POINTER(c.c_uint)] * 4))
    get_image = bind('XGetImage', c.c_void_p, display_t, window_t, c.c_int, c.c_int,
                     c.c_uint, c.c_uint, c.c_ulong, c.c_int)
    destroy_image = bind('XDestroyImage', c.c_int, c.c_void_p)
    pixel = bind('XGetPixel', c.c_ulong, c.c_void_p, c.c_int, c.c_int)
    raise_window = bind('XRaiseWindow', c.c_int, display_t, window_t)
    sync = bind('XSync', c.c_int, display_t, c.c_int)

    display = open_display(None)
    if not display:
        raise RuntimeError('cannot connect to the X11 capture display')
    try:
        root, parent = window_t(), window_t()
        windows, count = c.POINTER(window_t)(), c.c_uint()
        if not query(display, root_window(display), c.byref(root), c.byref(parent), c.byref(windows), c.byref(count)):
            raise RuntimeError('cannot enumerate SDL windows')
        candidates = []
        titles = []
        try:
            for i in range(count.value):
                window, name = windows[i], c.c_void_p()
                if fetch_name(display, window, c.byref(name)):
                    try:
                        found = c.string_at(name).decode('utf-8', 'replace')
                        titles.append(found)
                        if found == title:
                            candidates.append(window)
                    finally:
                        free(name)
        finally:
            free(windows)
        if len(candidates) != 1:
            raise RuntimeError(f'expected one SDL window {title!r}; X11 windows: {titles!r}')
        root = window_t()
        x, y = c.c_int(), c.c_int()
        width, height, border, depth = (c.c_uint() for _ in range(4))
        if not geometry(display, candidates[0], *(c.byref(v) for v in (root, x, y, width, height, border, depth))):
            raise RuntimeError('cannot read SDL window dimensions')
        if (width.value, height.value, depth.value) != (WIDTH, HEIGHT, 24):
            raise RuntimeError(f'unexpected SDL window format: {width.value}x{height.value} depth {depth.value}')
        raise_window(display, candidates[0])
        sync(display, 0)
        image = get_image(display, candidates[0], 0, 0, WIDTH, HEIGHT, c.c_ulong(-1), 2)
        if not image:
            raise RuntimeError('cannot capture the SDL window')
        try:
            rgb = bytearray()
            for row in range(HEIGHT):
                for col in range(WIDTH):
                    value = pixel(image, col, row)
                    rgb.extend(((value >> 16) & 255, (value >> 8) & 255, value & 255))
            path.write_bytes(f'P6\n{WIDTH} {HEIGHT}\n255\n'.encode('ascii') + rgb)
        finally:
            destroy_image(image)
    finally:
        close_display(display)


def qmp_session(port, deadline):
    while True:
        try:
            sock = socket.create_connection(('127.0.0.1', port), timeout=10)
            break
        except OSError:
            if time.time() > deadline:
                raise
            time.sleep(0.2)
    stream = sock.makefile('rw', encoding='utf-8', newline='\n')
    stream.readline()

    def command(name, **arguments):
        message = {'execute': name}
        if arguments:
            message['arguments'] = arguments
        stream.write(json.dumps(message) + '\n')
        stream.flush()
        while True:
            reply = json.loads(stream.readline())
            if 'return' in reply:
                return reply['return']
            if 'error' in reply:
                raise RuntimeError(f'{name}: {reply["error"]}')

    command('qmp_capabilities')
    return sock, command


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--cpus', type=int, choices=(1, 2, 4), default=1)
    parser.add_argument('--qemu', default=shutil.which('qemu-system-x86_64') or r'C:\Program Files\qemu\qemu-system-x86_64.exe')
    parser.add_argument('--firmware', type=Path)
    parser.add_argument('--image', type=Path, help='boot an already built Stage 20.14 image')
    parser.add_argument('--x11-scanout', action='store_true', help='capture SDL output on a dedicated X11 display')
    parser.add_argument('--gpu-dma-isolation', action='store_true', help='enable the bounded VT-d GPU isolation gate')
    parser.add_argument('--intel-iommu', action='store_true',
                        help='require discovery of the emulated Intel VT-d unit')
    parser.add_argument('--timeout', type=float, default=300)
    parser.add_argument('--virgl', action='store_true',
                        help='use QEMU virtio-gpu-gl-pci and exercise VIRGL discovery')
    parser.add_argument('--blob', action='store_true',
                        help='also enable QEMU resource-blob probing (experimental)')
    capture = parser.add_mutually_exclusive_group()
    capture.add_argument('--capture-virgl-2d', action='store_true',
                        help='capture and verify the conventional 2D scanout on a GL-capable device')
    capture.add_argument('--capture-virgl-3d', action='store_true',
                        help='require a pixel-verified VirGL-rendered green frame')
    args = parser.parse_args()
    if args.gpu_dma_isolation and (args.virgl or args.image):
        parser.error('GPU DMA isolation requires the built-in 2D fixture')
    if (args.capture_virgl_2d or args.capture_virgl_3d) and not args.virgl:
        parser.error('VirGL capture requires --virgl')
    if args.blob and not args.virgl:
        parser.error('--blob requires --virgl')
    if args.x11_scanout and not args.capture_virgl_3d:
        parser.error('--x11-scanout requires --capture-virgl-3d')
    if args.capture_virgl_3d and args.blob:
        parser.error('--capture-virgl-3d uses a conventional 3D resource')
    root = Path(__file__).resolve().parents[1]
    qemu = Path(args.qemu)
    firmware = args.firmware or qemu.parent / 'share' / 'edk2-x86_64-code.fd'
    if not qemu.is_file() or not firmware.is_file():
        parser.error('QEMU and firmware files must exist')
    out = root / 'audit-artifacts' / f'stage20.14-{args.cpus}cpu-{time.time_ns()}'
    out.mkdir(parents=True)
    if args.image is None:
        feature = 'stage20-14-iommu-test' if args.gpu_dma_isolation else 'stage20-14-test'
        build = subprocess.run(['cargo', 'run', '--quiet', '--features', feature, '--', '--print-image'],
                               cwd=root, text=True, capture_output=True)
        (out / 'build.log').write_text(build.stdout + build.stderr, encoding='utf-8')
        if build.returncode:
            print(build.stderr, file=sys.stderr)
            return 1
        image = (root / build.stdout.strip()).resolve()
    else:
        image = args.image.resolve(strict=True)
        (out / 'build.log').write_text(str(image), encoding='utf-8')
    serial = out / 'serial.log'
    port = free_port()
    display = 'egl-headless' if args.virgl else 'none'
    if args.x11_scanout:
        display = 'sdl,gl=on'
    gpu_device = ('virtio-gpu-gl-pci,id=gpu0,max_outputs=2' + (',blob=true,hostmem=64M' if args.blob else '')
                  if args.virgl else 'virtio-gpu-pci,id=gpu0,max_outputs=2')
    if args.gpu_dma_isolation:
        gpu_device += ',iommu_platform=on'
    vga = 'std'
    if args.x11_scanout:
        vga = 'none'
        gpu_device = 'virtio-vga-gl,id=gpu0,max_outputs=2'
    command = [str(qemu), '-accel', 'tcg,tb-size=128', '-machine', 'q35', '-m', '256M', '-smp', str(args.cpus),
               '-display', display, '-serial', f'file:{serial}', '-no-reboot',
               '-qmp', f'tcp:127.0.0.1:{port},server=on,wait=off',
               '-device', 'isa-debug-exit,iobase=0xf4,iosize=0x04',
               '-drive', f'if=pflash,format=raw,readonly=on,file={firmware}',
               '-drive', f'if=none,id=boot,format=raw,readonly=on,file={image}',
               '-device', 'virtio-blk-pci,drive=boot,bootindex=1',
               '-vga', vga,
               '-device', gpu_device]
    if args.gpu_dma_isolation:
        command += ['-device', 'intel-iommu,aw-bits=39']
    elif args.intel_iommu:
        command += ['-device', 'intel-iommu']
    window_name = f'virgl-host-{port}'
    if args.x11_scanout:
        command += ['-name', window_name]
    flags = subprocess.CREATE_NO_WINDOW if os.name == 'nt' else 0
    errors = []
    captured = False
    with (out / 'qemu.log').open('w') as output:
        process = subprocess.Popen(command, cwd=root, stdout=output, stderr=output, creationflags=flags)
        started = time.time()
        try:
            sock, qmp = qmp_session(port, started + 30)
            while process.poll() is None:
                if time.time() - started > args.timeout:
                    errors.append('timeout')
                    break
                log = serial.read_text(errors='replace') if serial.exists() else ''
                ready = VIRGL_READY if args.virgl else READY
                if args.capture_virgl_2d:
                    ready = VIRGL_2D_READY
                if args.capture_virgl_3d:
                    ready = VIRGL_3D_READY
                if not captured and ready in log:
                    captured = True
                    if args.x11_scanout:
                        capture_x11(f'QEMU ({window_name}-0)', out / 'head0.ppm')
                    elif not args.virgl or args.capture_virgl_2d or args.capture_virgl_3d:
                        for head in ((0,) if args.capture_virgl_3d else (0, 1)):
                            try:
                                qmp('screendump', filename=str(out / f'head{head}.ppm'), device='gpu0', head=head)
                            except RuntimeError as error:
                                errors.append(str(error))
                time.sleep(0.2)
            sock.close()
        except Exception as error:  # noqa: BLE001 - recorded as a failure
            errors.append(f'QMP: {error}')
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
    log = serial.read_text(errors='replace') if serial.exists() else ''
    if args.intel_iommu:
        for marker in ('[IOMMU] ACPI DMAR discovered',
                       '[IOMMU] DRHD segment=', '[IOMMU] GPU requester '):
            if marker not in log:
                errors.append(f'missing VT-d routing marker {marker!r}')
        if not any(line.startswith('[IOMMU] GPU requester ') and ' unit=0x' in line
                   for line in log.splitlines()):
            errors.append('guest did not resolve the GPU requester to a VT-d unit')
    if args.gpu_dma_isolation:
        for marker in ('[IOMMU] GPU translation active', '[S20.14] VT-d rejected unmapped GPU DMA PASS'):
            if marker not in log:
                errors.append(f'missing GPU DMA isolation marker {marker!r}')
    if process.returncode != 33:
        errors.append(f'exit code {process.returncode}, expected 33')
    if PASS_MARKER not in log:
        errors.append(f'missing {PASS_MARKER!r}')
    if args.virgl:
        if VIRGL_READY not in log:
            errors.append(f'missing {VIRGL_READY!r}')
        if not args.blob and VIRGL_READBACK_PASS not in log:
            errors.append(f'missing {VIRGL_READBACK_PASS!r}')
        if args.capture_virgl_2d:
            if VIRGL_2D_READY not in log:
                errors.append(f'missing {VIRGL_2D_READY!r}')
            path = out / 'head0.ppm'
            if path.exists():
                errors += head_errors(0, path)
            else:
                errors.append('no capture of VIRGL 2D head 0')
        if args.capture_virgl_3d:
            path = out / 'head0.ppm'
            if VIRGL_3D_READY not in log or not path.exists():
                errors.append('no capture of VIRGL 3D head 0')
            else:
                width, height, pixels = read_ppm(path)
                if (width, height) != (WIDTH, HEIGHT) or pixels != b'\x00\xff\x00' * (WIDTH * HEIGHT):
                    errors.append(f'VIRGL 3D capture {width}x{height} differs from the green render target')
    elif captured:
        for head in (0, 1):
            path = out / f'head{head}.ppm'
            if path.exists():
                errors += head_errors(head, path)
            else:
                errors.append(f'no capture of head {head}')
    elif not args.virgl:
        errors.append('the kernel never reported both heads ready')
    if errors:
        print('\n'.join(errors), file=sys.stderr)
        print('\n'.join(line for line in log.splitlines() if 'S20.14' in line), file=sys.stderr)
        print('FAILED; evidence:', out, file=sys.stderr)
        return 1
    mode = 'VIRGL discovery + ' if args.virgl else ''
    if args.capture_virgl_3d:
        detail = 'VIRGL-rendered scanout verified pixel for pixel'
    elif args.blob:
        detail = 'VIRGL blob lifecycle verified'
    else:
        detail = 'VIRGL lifecycle and rendered pixels verified' if args.virgl else 'both heads verified pixel for pixel'
    print(f'Stage 20.14: PASS ({mode}{args.cpus} CPU, {detail}). Evidence: {out}')
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
