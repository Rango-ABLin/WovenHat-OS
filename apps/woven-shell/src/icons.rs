//! App-tile icon drawing using embedded RGBA icon packs.

use libwoven::{rgb, Canvas};

use crate::geometry::Area;
use crate::tokens::theme_accent;
use crate::{color_of, fill_rounded, outline, rect_of};

pub use libwoven::icons::IconId as AppIcon;

pub fn app_icon(name: &[u8]) -> AppIcon {
    libwoven::icons::IconId::from_app_name(name)
}

// Embedded RGBA icon data (16x16 and 32x32)
static ICONS_16: &[u8] = include_bytes!("../../../assets/icons/wovenhat-kit/icons-16.rgba");
static ICONS_32: &[u8] = include_bytes!("../../../assets/icons/wovenhat-kit/icons-32.rgba");

const ICON_SIZE_16: usize = 16;
const ICON_SIZE_32: usize = 32;
const ICON_COUNT: usize = 19;

/// Map an IconId to an index in the icon pack.
pub fn icon_index(id: AppIcon) -> usize {
    match id {
        AppIcon::Files => 0,
        AppIcon::Terminal => 1,
        AppIcon::Store => 2,
        AppIcon::Settings => 3,
        AppIcon::Security => 4,
        AppIcon::Images => 5,
        AppIcon::Calculator => 6,
        AppIcon::Editor => 7,
        AppIcon::Update => 8,
        AppIcon::Ai => 9,
        AppIcon::Monitor => 10,
        AppIcon::Installer => 11,
        AppIcon::Generic => 12,
    }
}

/// Draw an RGBA icon at the given position and size.
pub fn draw_rgba_icon(canvas: &mut Canvas<'_>, x: i32, y: i32, id: AppIcon, size: i32) {
    let idx = icon_index(id);
    let (data, src_size) = if size <= 20 {
        (ICONS_16, ICON_SIZE_16)
    } else {
        (ICONS_32, ICON_SIZE_32)
    };
    let size_usize = size as usize;
    let offset = idx * src_size * src_size * 4;
    if offset + src_size * src_size * 4 > data.len() {
        return;
    }
    let icon_data = &data[offset..offset + src_size * src_size * 4];

    if size_usize == src_size {
        canvas.draw_rgba_icon(x, y, src_size, icon_data);
    } else {
        // Nearest-neighbor scaling
        for py in 0..size_usize {
            for px in 0..size_usize {
                let src_x = px * src_size / size_usize;
                let src_y = py * src_size / size_usize;
                let src_idx = (src_y * src_size + src_x) * 4;
                if src_idx + 3 < icon_data.len() {
                    let r = icon_data[src_idx] as u32;
                    let g = icon_data[src_idx + 1] as u32;
                    let b = icon_data[src_idx + 2] as u32;
                    let a = icon_data[src_idx + 3] as u32;
                    if a > 0 {
                        let color = (r << 16) | (g << 8) | b;
                        if a == 255 {
                            canvas.set(x + px as i32, y + py as i32, color);
                        } else {
                            canvas.blend_pixel(x + px as i32, y + py as i32, color, a as u8);
                        }
                    }
                }
            }
        }
    }
}

/// Minimal tile for dense grids.
pub fn draw_app_icon_light(canvas: &mut Canvas<'_>, x: i32, y: i32, icon: AppIcon, size: i32) {
    draw_rgba_icon(canvas, x, y, icon, size);
}

/// Draw a compact app tile with RGBA icon.
pub fn draw_app_icon(
    canvas: &mut Canvas<'_>,
    x: i32,
    y: i32,
    icon: AppIcon,
    size: i32,
    selected: bool,
) {
    draw_rgba_icon(canvas, x, y, icon, size);
    if selected {
        outline(canvas, Area::new(x - 1, y - 1, size + 2, size + 2), theme_accent());
    }
}