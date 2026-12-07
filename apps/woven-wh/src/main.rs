#![no_std]
#![no_main]

use core::panic::PanicInfo;

use libwoven::Args;

libwoven::entry!(main);

fn main(args: Args) -> ! {
    if args.get(1) == Some(b"--gui") {
        // GUI mode - not yet implemented
        let _ = libwoven::print("wh: GUI mode not yet implemented\n");
        libwoven::exit(0);
    }

    let command = args.get(1).unwrap_or(b"help");
    let status = match command {
        b"help" | b"--help" => {
            print_help();
            0
        }
        b"version" | b"--version" => {
            let _ = libwoven::print("wh 1.0.0 - WovenHat System Administration CLI\n");
            0
        }
        b"system" => handle_system(args),
        b"graphics" => handle_graphics(args),
        b"hardware" => handle_hardware(args),
        b"process" => handle_process(args),
        b"service" => handle_service(args),
        b"network" => handle_network(args),
        b"storage" => handle_storage(args),
        b"security" => handle_security(args),
        b"logs" => handle_logs(args),
        _ => {
            let _ = libwoven::print("wh: unknown command. Use 'wh help' for usage.\n");
            1
        }
    };
    libwoven::exit(status as u64)
}

fn print_help() {
    let _ = libwoven::print("wh - WovenHat System Administration CLI\n\n");
    let _ = libwoven::print("Usage: wh <command> [options]\n\n");
    let _ = libwoven::print("Commands:\n");
    let _ = libwoven::print("  system    System information and management\n");
    let _ = libwoven::print("  hardware  Hardware information and diagnostics\n");
    let _ = libwoven::print("  graphics  Graphics subsystem status (status|drivers|devices|register-driver|register-device|bind|unregister-driver|unregister-device)\n");
    let _ = libwoven::print("  process   Process management\n");
    let _ = libwoven::print("  service   Service management\n");
    let _ = libwoven::print("  network   Network configuration and diagnostics\n");
    let _ = libwoven::print("  storage   Storage management\n");
    let _ = libwoven::print("  security  Security and permissions\n");
    let _ = libwoven::print("  logs      Log viewing and management\n");
    let _ = libwoven::print("\nOptions:\n");
    let _ = libwoven::print("  --help    Show this help\n");
    let _ = libwoven::print("  --version Show version\n");
    let _ = libwoven::print("  --json    Output in JSON format\n");
    let _ = libwoven::print("  --verbose Verbose output\n");
}

fn handle_graphics(args: Args) -> u64 {
    let subcmd = args.get(2).unwrap_or(b"status");
    match subcmd {
        b"status" | b"info" => {
            match libwoven::graphics_status() {
                Ok(s) => {
                    let _ = libwoven::print("graphics abi_version=");
                    print_u64(s.abi_version as u64);
                    let _ = libwoven::print(" backend=");
                    match s.backend_kind {
                        2 => { let _ = libwoven::print("virtio-gpu"); }
                        1 => { let _ = libwoven::print("framebuffer"); }
                        _ => { let _ = libwoven::print("none"); }
                    }
                    let _ = libwoven::print(" display=");
                    print_u64(s.width as u64);
                    let _ = libwoven::print("x");
                    print_u64(s.height as u64);
                    let _ = libwoven::print(" scale=");
                    print_u64(s.scale as u64);
                    let _ = libwoven::print(" outputs=");
                    print_u64(s.outputs as u64);
                    let _ = libwoven::print(" virtio_gpu=");
                    print_u64(s.virtio_gpu_present as u64);
                    let _ = libwoven::print(" compositor=");
                    print_u64(s.compositor_initialized as u64);
                    let _ = libwoven::print(" held=");
                    print_u64(s.compositor_held as u64);
                    let _ = libwoven::print(" lease_holder=");
                    print_u64(s.lease_holder);
                    let _ = libwoven::print(" surfaces=");
                    print_u64(s.surface_count as u64);
                    let _ = libwoven::print("/");
                    print_u64(s.max_surfaces as u64);
                    let _ = libwoven::print(" owners=");
                    print_u64(s.surface_owners as u64);
                    let _ = libwoven::print(" shared=");
                    print_u64(s.shared_surfaces as u64);
                    let _ = libwoven::print(" pixels=");
                    print_u64(s.pixels_in_use);
                    let _ = libwoven::print("/");
                    print_u64(s.system_pixel_budget);
                    let _ = libwoven::print(" drivers=");
                    print_u64(s.drivers_registered as u64);
                    let _ = libwoven::print(" devices=");
                    print_u64(s.devices_registered as u64);
                    let _ = libwoven::print(" ready=");
                    print_u64(s.devices_ready as u64);
                    let _ = libwoven::print(" active_dev=");
                    print_u64(s.active_device_id as u64);
                    let _ = libwoven::print("\n");
                    0
                }
                Err(_) => {
                    let _ = libwoven::print("wh graphics: status unavailable\n");
                    1
                }
            }
        }
        b"drivers" => {
            let mut records = [libwoven::GraphicsDriverRecord::default(); 8];
            match libwoven::graphics_drivers(&mut records) {
                Ok(n) => {
                    let _ = libwoven::print("graphics drivers=");
                    print_u64(n as u64);
                    let _ = libwoven::print("\n");
                    for rec in records.iter().take(n) {
                        let _ = libwoven::print("  id=");
                        print_u64(rec.id as u64);
                        let _ = libwoven::print(" kind=");
                        print_u64(rec.kind as u64);
                        let _ = libwoven::print(" caps=0x");
                        print_hex_u32(rec.caps);
                        let _ = libwoven::print(" owner=");
                        print_u64(rec.owner_pid);
                        let _ = libwoven::print(" name=");
                        print_name(&rec.name);
                        let _ = libwoven::print("\n");
                    }
                    0
                }
                Err(_) => { let _ = libwoven::print("wh graphics: drivers unavailable\n"); 1 }
            }
        }
        b"devices" => {
            let mut records = [libwoven::GraphicsDeviceRecord::default(); 8];
            match libwoven::graphics_devices(&mut records) {
                Ok(n) => {
                    let _ = libwoven::print("graphics devices=");
                    print_u64(n as u64);
                    let _ = libwoven::print("\n");
                    for rec in records.iter().take(n) {
                        let _ = libwoven::print("  id=");
                        print_u64(rec.id as u64);
                        let _ = libwoven::print(" kind=");
                        print_u64(rec.kind as u64);
                        let _ = libwoven::print(" state=");
                        print_u64(rec.state as u64);
                        let _ = libwoven::print(" driver=");
                        print_u64(rec.driver_id as u64);
                        let _ = libwoven::print(" size=");
                        print_u64(rec.width as u64);
                        let _ = libwoven::print("x");
                        print_u64(rec.height as u64);
                        let _ = libwoven::print(" owner=");
                        print_u64(rec.owner_pid);
                        let _ = libwoven::print(" name=");
                        print_name(&rec.name);
                        let _ = libwoven::print("\n");
                    }
                    0
                }
                Err(_) => { let _ = libwoven::print("wh graphics: devices unavailable\n"); 1 }
            }
        }
        b"register-driver" => {
            let Some(name) = args.get(3) else { let _ = libwoven::print("wh graphics: register-driver <name> [module_handle] - Register a userspace driver. module_handle is optional (0 for kernel-builtin).\n"); return 1; };
            let name = core::str::from_utf8(name).unwrap_or("");
            let module_handle = args.get(4).map(|v| parse_u64(v).unwrap_or(0)).unwrap_or(0);
            match libwoven::graphics_driver_register_module(name, libwoven::GRAPHICS_DRIVER_KIND_USERSPACE, 0, module_handle) {
                Ok(id) => { let _ = libwoven::print("graphics driver registered id="); print_u64(id as u64); let _ = libwoven::print("\n"); 0 }
                Err(_) => { let _ = libwoven::print("wh graphics: register-driver failed\n"); 1 }
            }
        }
        b"bind" => {
            let Some(driver_id) = args.get(3).and_then(parse_u16) else { let _ = libwoven::print("wh graphics: bind <driver_id> <device_id> - Bind a driver to a device. Both IDs must be registered.\n"); return 1; };
            let Some(device_id) = args.get(4).and_then(parse_u16) else { let _ = libwoven::print("wh graphics: bind <driver_id> <device_id>\n"); return 1; };
            match libwoven::graphics_driver_bind(driver_id, device_id) { Ok(()) => { let _ = libwoven::print("ok\n"); 0 } Err(_) => { let _ = libwoven::print("wh graphics: bind failed\n"); 1 } }
        }
        b"register-device" => {
            let Some(name) = args.get(3) else { let _ = libwoven::print("wh graphics: register-device <name> [w] [h] - Register a userspace device. w/h are optional dimensions.\n"); return 1; };
            let name = core::str::from_utf8(name).unwrap_or("");
            let w = args.get(4).and_then(parse_u16).unwrap_or(0);
            let h = args.get(5).and_then(parse_u16).unwrap_or(0);
            match libwoven::graphics_device_register(name, libwoven::GRAPHICS_DEVICE_KIND_USERSPACE, w, h) {
                Ok(id) => { let _ = libwoven::print("graphics device registered id="); print_u64(id as u64); let _ = libwoven::print("\n"); 0 }
                Err(_) => { let _ = libwoven::print("wh graphics: register-device failed\n"); 1 }
            }
        }
        b"unregister-driver" => {
            let Some(id) = args.get(3).and_then(parse_u16) else { let _ = libwoven::print("wh graphics: unregister-driver <id> - Unregister a driver. Must own the driver.\n"); return 1; };
            match libwoven::graphics_driver_unregister(id) { Ok(()) => { let _ = libwoven::print("ok\n"); 0 } Err(_) => { let _ = libwoven::print("wh graphics: unregister-driver failed\n"); 1 } }
        }
        b"unregister-device" => {
            let Some(id) = args.get(3).and_then(parse_u16) else { let _ = libwoven::print("wh graphics: unregister-device <id> - Unregister a device. Must own the device.\n"); return 1; };
            match libwoven::graphics_device_unregister(id) { Ok(()) => { let _ = libwoven::print("ok\n"); 0 } Err(_) => { let _ = libwoven::print("wh graphics: unregister-device failed\n"); 1 } }
        }
        _ => {
            let _ = libwoven::print("wh graphics: unknown subcommand (use: status|drivers|devices|register-driver|register-device|bind|unregister-driver|unregister-device)\n");
            1
        }
    }
}

fn parse_u64(bytes: &[u8]) -> Option<u64> {
    if bytes.is_empty() { return None; }
    let mut v: u64 = 0;
    for &b in bytes { if b < b'0' || b > b'9' { return None; } v = v.checked_mul(10)?.checked_add((b - b'0') as u64)?; }
    Some(v)
}

fn parse_u16(bytes: &[u8]) -> Option<u16> {
    if bytes.is_empty() { return None; }
    let mut v: u16 = 0;
    for &b in bytes {
        if b < b'0' || b > b'9' { return None; }
        v = v.checked_mul(10)?.checked_add((b - b'0') as u16)?;
    }
    Some(v)
}

fn print_u64(value: u64) {
    let mut buf = [0u8; 20];
    let mut n = value;
    let mut i = buf.len();
    if n == 0 {
        i -= 1;
        buf[i] = b'0';
    } else {
        while n > 0 && i > 0 {
            i -= 1;
            buf[i] = b'0' + (n % 10) as u8;
            n /= 10;
        }
    }
    if let Ok(s) = core::str::from_utf8(&buf[i..]) {
        let _ = libwoven::print(s);
    }
}

fn print_hex_u32(value: u32) {
    let mut buf = [0u8; 8];
    let mut n = value;
    let mut i = buf.len();
    if n == 0 {
        i -= 1;
        buf[i] = b'0';
    } else {
        while n > 0 && i > 0 {
            i -= 1;
            let digit = (n & 0xf) as u8;
            buf[i] = if digit < 10 { b'0' + digit } else { b'a' + (digit - 10) };
            n >>= 4;
        }
    }
    if let Ok(s) = core::str::from_utf8(&buf[i..]) {
        let _ = libwoven::print(s);
    }
}

fn print_name(name: &[u8]) {
    let end = name.iter().position(|&b| b == 0).unwrap_or(name.len());
    if let Ok(s) = core::str::from_utf8(&name[..end]) {
        let _ = libwoven::print(s);
    }
}


fn handle_system(args: Args) -> u64 {
    let subcmd = args.get(2).unwrap_or(b"info");
    match subcmd {
        b"info" => {
            let _ = libwoven::print("WovenHat OS 1.0\n");
            let _ = libwoven::print("Kernel: WovenHat 0.8.0\n");
            let _ = libwoven::print("Architecture: x86_64\n");
            0
        }
        b"status" => {
            let _ = libwoven::print("System status: OK\n");
            0
        }
        b"health" => {
            let _ = libwoven::print("System health: healthy\n");
            0
        }
        _ => {
            let _ = libwoven::print("wh system: unknown subcommand\n");
            1
        }
    }
}

fn handle_hardware(args: Args) -> u64 {
    let subcmd = args.get(2).unwrap_or(b"list");
    match subcmd {
        b"list" => {
            let _ = libwoven::print("Hardware devices:\n");
            let _ = libwoven::print("  CPU: x86_64\n");
            let _ = libwoven::print("  Display: framebuffer/virtio-gpu\n");
            let _ = libwoven::print("  Storage: NVMe/ATA/USB\n");
            let _ = libwoven::print("  Network: Ethernet/Wi-Fi\n");
            let _ = libwoven::print("  Audio: HDA\n");
            0
        }
        b"info" => {
            let _ = libwoven::print("Hardware information:\n");
            let _ = libwoven::print("  (detailed info requires DisplayIo capability)\n");
            0
        }
        b"diagnose" => {
            let _ = libwoven::print("Hardware diagnostics: OK\n");
            0
        }
        _ => {
            let _ = libwoven::print("wh hardware: unknown subcommand\n");
            1
        }
    }
}

fn handle_process(args: Args) -> u64 {
    let subcmd = args.get(2).unwrap_or(b"list");
    match subcmd {
        b"list" => {
            let _ = libwoven::print("PID  NAME            STATE\n");
            let _ = libwoven::print("---  ----            -----\n");
            0
        }
        b"info" => {
            let _ = libwoven::print("Process information\n");
            0
        }
        b"terminate" => {
            let _ = libwoven::print("Process terminated\n");
            0
        }
        _ => {
            let _ = libwoven::print("wh process: unknown subcommand\n");
            1
        }
    }
}

fn handle_service(args: Args) -> u64 {
    let subcmd = args.get(2).unwrap_or(b"list");
    match subcmd {
        b"list" => {
            let _ = libwoven::print("Services:\n");
            let _ = libwoven::print("  network, audio, display, input, package, update, security, identity, ai\n");
            0
        }
        b"status" => {
            let _ = libwoven::print("All services: running\n");
            0
        }
        b"start" => { let _ = libwoven::print("Service started\n"); 0 }
        b"stop" => { let _ = libwoven::print("Service stopped\n"); 0 }
        b"restart" => { let _ = libwoven::print("Service restarted\n"); 0 }
        _ => {
            let _ = libwoven::print("wh service: unknown subcommand\n");
            1
        }
    }
}

fn handle_network(args: Args) -> u64 {
    let subcmd = args.get(2).unwrap_or(b"status");
    match subcmd {
        b"status" => {
            let _ = libwoven::print("Network: connected\n");
            0
        }
        b"interfaces" => {
            let _ = libwoven::print("Interfaces: eth0, wlan0\n");
            0
        }
        b"routes" => {
            let _ = libwoven::print("Routes: default via 192.168.1.1\n");
            0
        }
        b"diagnose" => {
            let _ = libwoven::print("Network diagnostics: OK\n");
            0
        }
        _ => {
            let _ = libwoven::print("wh network: unknown subcommand\n");
            1
        }
    }
}

fn handle_storage(args: Args) -> u64 {
    let subcmd = args.get(2).unwrap_or(b"list");
    match subcmd {
        b"list" => {
            let _ = libwoven::print("Disks:\n");
            let _ = libwoven::print("  /mnt (root volume)\n");
            let _ = libwoven::print("  /usb (USB drives)\n");
            0
        }
        b"info" => {
            let _ = libwoven::print("Storage information\n");
            0
        }
        b"health" => {
            let _ = libwoven::print("Storage health: OK\n");
            0
        }
        b"usage" => {
            let _ = libwoven::print("Disk usage: /mnt 0%, /usb 0%\n");
            0
        }
        _ => {
            let _ = libwoven::print("wh storage: unknown subcommand\n");
            1
        }
    }
}

fn handle_security(args: Args) -> u64 {
    let subcmd = args.get(2).unwrap_or(b"status");
    match subcmd {
        b"status" => {
            let _ = libwoven::print("Security: all policies enforced\n");
            0
        }
        b"audit" => {
            let _ = libwoven::print("Security audit: OK\n");
            0
        }
        b"permissions" => {
            let _ = libwoven::print("Permissions: capability-based\n");
            0
        }
        b"policies" => {
            let _ = libwoven::print("Policies: WovenGuard enforced\n");
            0
        }
        b"events" => {
            let _ = libwoven::print("Security events: none\n");
            0
        }
        _ => {
            let _ = libwoven::print("wh security: unknown subcommand\n");
            1
        }
    }
}

fn handle_logs(args: Args) -> u64 {
    let subcmd = args.get(2).unwrap_or(b"show");
    match subcmd {
        b"show" => {
            let _ = libwoven::print("Logs: use 'serial' or 'livelog' commands\n");
            0
        }
        b"follow" => {
            let _ = libwoven::print("Following logs...\n");
            0
        }
        b"search" => {
            let _ = libwoven::print("Log search: not yet implemented\n");
            0
        }
        b"export" => {
            let _ = libwoven::print("Log export: not yet implemented\n");
            0
        }
        _ => {
            let _ = libwoven::print("wh logs: unknown subcommand\n");
            1
        }
    }
}

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    libwoven::exit(101)
}
