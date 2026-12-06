#![no_std]
#![no_main]

use core::panic::PanicInfo;

use libwoven::Args;
use libwoven::ui::Theme;
use libwoven::{rgb, Canvas, GraphicsSurface};

libwoven::entry!(main);

// ---- Constants ----
const WIDTH: u32 = 640;
const HEIGHT: u32 = 480;
const BACKGROUND: u32 = rgb(10, 10, 18);
const THEME: Theme = Theme::DARK;
const MAX_SURFACE_WIDTH: usize = 1280;
const MAX_SURFACE_HEIGHT: usize = 800;

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    libwoven::exit(101)
}

fn main(args: Args) -> ! {
    if args.get(1) == Some(b"--gui") {
        gui::run(args.get(2));
    }
    let _ = libwoven::print("App Template: use --gui <shell> to run in GUI mode\n");
    libwoven::exit(0)
}

mod gui;
