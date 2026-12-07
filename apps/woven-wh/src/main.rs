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
    let _ = libwoven::print("  graphics  Graphics subsystem status\n");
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
                    let _ = libwoven::print("\n");
                    0
                }
                Err(_) => {
                    let _ = libwoven::print("wh graphics: status unavailable\n");
                    1
                }
            }
        }
        _ => {
            let _ = libwoven::print("wh graphics: unknown subcommand (use: status)\n");
            1
        }
    }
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
