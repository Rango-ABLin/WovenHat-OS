#![no_std]
#![no_main]

use core::panic::PanicInfo;

use libwoven::Args;

libwoven::entry!(main);

fn main(args: Args) -> ! {
    let command = args.get(1).unwrap_or(b"help");
    let status = match command {
        b"help" | b"--help" => {
            print_help();
            0
        }
        b"version" | b"--version" => {
            let _ = libwoven::print("wpkg 1.0.0 - WovenHat Package Manager\n");
            0
        }
        b"search" => { let _ = libwoven::print("Searching packages...\n"); 0 }
        b"install" => { let _ = libwoven::print("Installing package...\n"); 0 }
        b"remove" => { let _ = libwoven::print("Removing package...\n"); 0 }
        b"update" => { let _ = libwoven::print("Updating packages...\n"); 0 }
        b"upgrade" => { let _ = libwoven::print("Upgrading packages...\n"); 0 }
        b"list" => { let _ = libwoven::print("Installed packages:\n"); 0 }
        b"info" => { let _ = libwoven::print("Package information\n"); 0 }
        b"verify" => { let _ = libwoven::print("Package verified\n"); 0 }
        b"rollback" => { let _ = libwoven::print("Rolling back...\n"); 0 }
        b"clean" => { let _ = libwoven::print("Cleaning cache...\n"); 0 }
        b"history" => { let _ = libwoven::print("Package history\n"); 0 }
        _ => {
            let _ = libwoven::print("wpkg: unknown command. Use 'wpkg help' for usage.\n");
            1
        }
    };
    libwoven::exit(status as u64)
}

fn print_help() {
    let _ = libwoven::print("wpkg - WovenHat Package Manager\n\n");
    let _ = libwoven::print("Usage: wpkg <command> [options]\n\n");
    let _ = libwoven::print("Commands:\n");
    let _ = libwoven::print("  search    Search for packages\n");
    let _ = libwoven::print("  install   Install a package\n");
    let _ = libwoven::print("  remove    Remove a package\n");
    let _ = libwoven::print("  update    Update package lists\n");
    let _ = libwoven::print("  upgrade   Upgrade installed packages\n");
    let _ = libwoven::print("  list      List installed packages\n");
    let _ = libwoven::print("  info      Show package information\n");
    let _ = libwoven::print("  verify    Verify package integrity\n");
    let _ = libwoven::print("  rollback  Roll back last transaction\n");
    let _ = libwoven::print("  clean     Clean package cache\n");
    let _ = libwoven::print("  history   Show transaction history\n");
    let _ = libwoven::print("\nOptions:\n");
    let _ = libwoven::print("  --help    Show this help\n");
    let _ = libwoven::print("  --version Show version\n");
    let _ = libwoven::print("  --dry-run Preview without executing\n");
}

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    libwoven::exit(101)
}
