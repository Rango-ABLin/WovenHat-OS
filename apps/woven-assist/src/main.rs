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
            let _ = libwoven::print("wa 1.0.0 - WovenHat Intelligent Assistant\n");
            0
        }
        b"explain" => {
            let _ = libwoven::print("Explain command: not yet implemented\n");
            0
        }
        b"suggest" => {
            let _ = libwoven::print("Suggest command: not yet implemented\n");
            0
        }
        b"search" => {
            let _ = libwoven::print("Search documentation: not yet implemented\n");
            0
        }
        b"troubleshoot" => {
            let _ = libwoven::print("Troubleshoot: not yet implemented\n");
            0
        }
        _ => {
            let _ = libwoven::print("wa: unknown command. Use 'wa help' for usage.\n");
            1
        }
    };
    libwoven::exit(status as u64)
}

fn print_help() {
    let _ = libwoven::print("wa - WovenHat Intelligent Assistant\n\n");
    let _ = libwoven::print("Usage: wa <command> [options]\n\n");
    let _ = libwoven::print("Commands:\n");
    let _ = libwoven::print("  explain       Explain a command\n");
    let _ = libwoven::print("  suggest       Suggest commands\n");
    let _ = libwoven::print("  search        Search documentation\n");
    let _ = libwoven::print("  troubleshoot  Troubleshoot issues\n");
    let _ = libwoven::print("\nOptions:\n");
    let _ = libwoven::print("  --help        Show this help\n");
    let _ = libwoven::print("  --version     Show version\n");
}

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    libwoven::exit(101)
}
