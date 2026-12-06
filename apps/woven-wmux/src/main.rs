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
            let _ = libwoven::print("wmux 1.0.0 - WovenHat Terminal Multiplexer\n");
            0
        }
        b"new" => {
            let name = args.get(2).unwrap_or(b"session");
            let _ = libwoven::print("Created session: ");
            let _ = libwoven::write(libwoven::syscall::STDOUT, name);
            let _ = libwoven::print("\n");
            0
        }
        b"list" => {
            let _ = libwoven::print("Sessions:\n");
            let _ = libwoven::print("  (none)\n");
            0
        }
        b"attach" => {
            let name = args.get(2).unwrap_or(b"");
            if name.is_empty() {
                let _ = libwoven::print("Usage: wmux attach <session>\n");
                return libwoven::exit(1);
            }
            let _ = libwoven::print("Attached to session: ");
            let _ = libwoven::write(libwoven::syscall::STDOUT, name);
            let _ = libwoven::print("\n");
            0
        }
        b"detach" => {
            let _ = libwoven::print("Detached from session\n");
            0
        }
        b"close" => {
            let name = args.get(2).unwrap_or(b"");
            if name.is_empty() {
                let _ = libwoven::print("Usage: wmux close <session>\n");
                return libwoven::exit(1);
            }
            let _ = libwoven::print("Closed session: ");
            let _ = libwoven::write(libwoven::syscall::STDOUT, name);
            let _ = libwoven::print("\n");
            0
        }
        _ => {
            let _ = libwoven::print("wmux: unknown command. Use 'wmux help' for usage.\n");
            1
        }
    };
    libwoven::exit(status as u64)
}

fn print_help() {
    let _ = libwoven::print("wmux - WovenHat Terminal Multiplexer\n\n");
    let _ = libwoven::print("Usage: wmux <command> [options]\n\n");
    let _ = libwoven::print("Commands:\n");
    let _ = libwoven::print("  new <name>    Create a new session\n");
    let _ = libwoven::print("  list          List sessions\n");
    let _ = libwoven::print("  attach <name> Attach to a session\n");
    let _ = libwoven::print("  detach        Detach from current session\n");
    let _ = libwoven::print("  close <name>  Close a session\n");
    let _ = libwoven::print("\nOptions:\n");
    let _ = libwoven::print("  --help        Show this help\n");
    let _ = libwoven::print("  --version     Show version\n");
}

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    libwoven::exit(101)
}
