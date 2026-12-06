#![no_std]
#![no_main]

use core::panic::PanicInfo;

use libwoven::Args;

libwoven::entry!(main);

fn main(args: Args) -> ! {
    let path = args.get(1).unwrap_or(b"/mnt");
    let path_str = core::str::from_utf8(path).unwrap_or("/mnt");

    let mut name = [0u8; 255];
    let mut index = 0usize;
    let mut count = 0usize;
    loop {
        match libwoven::read_dir(path_str, index, &mut name) {
            Ok((length, is_dir)) => {
                if is_dir {
                    let _ = libwoven::print("[dir]  ");
                } else {
                    let _ = libwoven::print("       ");
                }
                let _ = libwoven::write(libwoven::syscall::STDOUT, &name[..length]);
                let _ = libwoven::print("\n");
                count += 1;
                index += 1;
            }
            Err(_) => break,
        }
    }
    if count == 0 {
        let _ = libwoven::print("(empty)\n");
    }
    libwoven::exit(0)
}

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    libwoven::exit(101)
}
