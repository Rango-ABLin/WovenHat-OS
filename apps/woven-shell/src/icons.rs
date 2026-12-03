//! App-tile icon drawing. Fluent-inspired vector icons drawn with
//! antialiased primitives instead of 8x8 bitmap masks.

use libwoven::design_system::{IconMetrics, ICON_GRAMMAR};
use libwoven::graphics::Renderer;
use libwoven::icons::{IconAppearance, KitIcon};
use libwoven::{rgb, Canvas};

use crate::geometry::Area;
use crate::tokens::theme_accent;
use crate::{color_of, fill_rounded, outline, rect_of};

pub use libwoven::icons::IconId as AppIcon;

pub fn app_icon(name: &[u8]) -> AppIcon {
    libwoven::icons::IconId::from_app_name(name)
}

fn supplied_icon(icon: AppIcon) -> Option<KitIcon> {
    match icon {
        AppIcon::Files => Some(KitIcon::Explorer),
        AppIcon::Terminal => Some(KitIcon::Terminal),
        AppIcon::Settings => Some(KitIcon::Settings),
        AppIcon::Security => Some(KitIcon::Security),
        AppIcon::Images => Some(KitIcon::Photos),
        AppIcon::Editor => Some(KitIcon::Document),
        _ => None,
    }
}

/// Minimal tile for dense grids: the app's own colour.
pub fn draw_app_icon_light(canvas: &mut Canvas<'_>, x: i32, y: i32, icon: AppIcon, size: i32) {
    if let Some(icon) = supplied_icon(icon) {
        icon.draw(canvas, x, y, size);
        return;
    }
    let IconAppearance { fill, .. } = IconAppearance::for_id(icon);
    fill_rounded(
        canvas,
        Area::new(x, y, size, size),
        (size / 4).max(1) as usize,
        fill,
    );
}

/// Draw a compact Fluent-inspired app tile with antialiased edges and
/// detailed iconography.
pub fn draw_app_icon(
    canvas: &mut Canvas<'_>,
    x: i32,
    y: i32,
    icon: AppIcon,
    size: i32,
    selected: bool,
) {
    if let Some(icon) = supplied_icon(icon) {
        icon.draw(canvas, x, y, size);
        if selected {
            outline(canvas, Area::new(x - 1, y - 1, size + 2, size + 2), theme_accent());
        }
        return;
    }
    let IconAppearance { fill, ink } = IconAppearance::for_id(icon);
    let metrics: IconMetrics = ICON_GRAMMAR.metrics(size);
    let radius = metrics.radius;

    // Soft shadow
    Renderer::new(canvas).shadow(
        rect_of(Area::new(x, y, size, size)),
        1, 2, radius,
        color_of(rgb(0, 0, 0)), 72,
    );

    // Rounded tile
    fill_rounded(canvas, Area::new(x, y, size, size), radius, fill);

    // Inner highlight (top edge)
    fill_rounded(
        canvas,
        Area::new(x + 1, y + 1, size - 2, (size / 8).max(1)),
        (radius - 1).max(1),
        blend_color(fill, rgb(255, 255, 255), 40),
    );

    let left = x + metrics.glyph_left;
    let top = y + metrics.glyph_top;
    let span = metrics.glyph_span;

    // Draw detailed icon per app
    match icon {
        AppIcon::Files => {
            // Folder with tab and inner lines
            fill_rounded(canvas, Area::new(left, top - 2, span / 2 + 2, 5), 2, ink);
            fill_rounded(canvas, Area::new(left, top + 3, span, span / 2 + 2), 3, ink);
            // Inner highlight
            fill_rounded(canvas, Area::new(left + 2, top + 5, span - 4, 2), 1, blend_color(ink, fill, 60));
            fill_rounded(canvas, Area::new(left + 2, top + 8, span - 4, 2), 1, blend_color(ink, fill, 60));
        }
        AppIcon::Terminal => {
            // Terminal window
            fill_rounded(canvas, Area::new(left, top, span, span), 2, ink);
            fill_rounded(canvas, Area::new(left + 2, top + 2, span - 4, 3), 1, fill);
            // Prompt: >_
            canvas.fill_rect(left + 3, top + 7, 2, 2, fill);
            canvas.fill_rect(left + 5, top + 7, 2, 2, fill);
            canvas.fill_rect(left + 3, top + 9, 2, 2, fill);
            fill_rounded(canvas, Area::new(left + 8, top + 7, 5, 2), 0, fill);
        }
        AppIcon::Store => {
            // Shopping bag
            fill_rounded(canvas, Area::new(left + 2, top, span - 4, 3), 1, ink);
            fill_rounded(canvas, Area::new(left, top + 3, span, span - 3), 2, ink);
            // Handle
            fill_rounded(canvas, Area::new(left + span / 2 - 2, top - 2, 4, 4), 1, fill);
            // Lines
            fill_rounded(canvas, Area::new(left + 3, top + 6, span - 6, 1), 0, blend_color(ink, fill, 60));
            fill_rounded(canvas, Area::new(left + 3, top + 9, span - 6, 1), 0, blend_color(ink, fill, 60));
        }
        AppIcon::Settings => {
            // Gear: outer circle + inner hole + teeth
            fill_rounded(canvas, Area::new(left + 1, top + 1, span - 2, span - 2), (span / 2 - 1) as usize, ink);
            fill_rounded(canvas, Area::new(left + 5, top + 5, span - 10, span - 10), (span / 3) as usize, fill);
            // Teeth (4 cardinal directions)
            for i in 0..4 {
                let (tx, ty) = match i {
                    0 => (left + span / 2 - 1, top - 1),
                    1 => (left + span - 1, top + span / 2 - 1),
                    2 => (left + span / 2 - 1, top + span - 1),
                    _ => (left - 1, top + span / 2 - 1),
                };
                canvas.fill_rect(tx, ty, 2, 3, ink);
            }
        }
        AppIcon::Security => {
            // Shield with checkmark
            fill_rounded(canvas, Area::new(left + 2, top - 1, span - 4, 4), 2, ink);
            fill_rounded(canvas, Area::new(left, top + 2, span, span - 2), 2, ink);
            // Checkmark
            canvas.fill_rect(left + 4, top + 6, 2, 2, fill);
            canvas.fill_rect(left + 6, top + 8, 2, 2, fill);
            canvas.fill_rect(left + 8, top + 6, 2, 2, fill);
            canvas.fill_rect(left + 10, top + 4, 2, 2, fill);
        }
        AppIcon::Images => {
            // Picture frame with mountain + sun
            fill_rounded(canvas, Area::new(left, top, span, span), 2, ink);
            fill_rounded(canvas, Area::new(left + 2, top + 2, span - 4, span - 4), 1, fill);
            // Mountain
            canvas.fill_rect(left + 3, top + span - 6, (span - 6) as usize, 2, ink);
            canvas.fill_rect(left + 5, top + span - 8, (span - 10) as usize, 2, ink);
            canvas.fill_rect(left + 7, top + span - 10, (span - 14) as usize, 2, ink);
            // Sun
            fill_rounded(canvas, Area::new(left + span - 6, top + 4, 4, 4), 2, ink);
        }
        AppIcon::Calculator => {
            // Calculator body + display + buttons
            fill_rounded(canvas, Area::new(left, top, span, span), 2, ink);
            fill_rounded(canvas, Area::new(left + 2, top + 2, span - 4, 4), 1, fill);
            for row in 0..2 {
                for col in 0..3 {
                    fill_rounded(canvas, Area::new(left + 2 + col * 5, top + 8 + row * 5, 3, 3), 1, fill);
                }
            }
        }
        AppIcon::Editor => {
            // Document with lines
            fill_rounded(canvas, Area::new(left + 2, top - 1, span - 2, span + 2), 2, ink);
            for i in 0..4 {
                fill_rounded(canvas, Area::new(left + 4, top + 2 + i * 4, span - 6, 1), 0, fill);
            }
            // Folded corner
            canvas.fill_rect(left + span - 2, top - 1, 2, 2, fill);
        }
        AppIcon::Monitor => {
            // Monitor with stand
            fill_rounded(canvas, Area::new(left, top, span, span - 4), 2, ink);
            fill_rounded(canvas, Area::new(left + 2, top + 2, span - 4, span - 8), 1, fill);
            fill_rounded(canvas, Area::new(left + span / 2 - 3, top + span - 3, 6, 4), 1, ink);
        }
        AppIcon::Installer => {
            // Box with down arrow
            fill_rounded(canvas, Area::new(left, top + 2, span, span - 2), 2, ink);
            canvas.fill_rect(left + span / 2 - 1, top + 4, 2, 6, fill);
            canvas.fill_rect(left + span / 2 - 3, top + 8, 6, 2, fill);
            fill_rounded(canvas, Area::new(left, top + span - 4, span, 4), 1, ink);
        }
        AppIcon::Update | AppIcon::Ai | AppIcon::Generic => {
            // Circular refresh arrow
            fill_rounded(canvas, Area::new(left, top + 2, span, span - 4), (span / 2) as usize, ink);
            fill_rounded(canvas, Area::new(left + 4, top + 6, span - 8, span - 12), (span / 3) as usize, fill);
        }
    }
    if selected {
        outline(
            canvas,
            Area::new(x - 1, y - 1, size + 2, size + 2),
            theme_accent(),
        );
    }
}

fn blend_color(a: u32, b: u32, amount: u8) -> u32 {
    let a_r = (a >> 16) & 0xff;
    let a_g = (a >> 8) & 0xff;
    let a_b = a & 0xff;
    let b_r = (b >> 16) & 0xff;
    let b_g = (b >> 8) & 0xff;
    let b_b = b & 0xff;
    let r = (a_r * (255 - amount as u32) + b_r * amount as u32) / 255;
    let g = (a_g * (255 - amount as u32) + b_g * amount as u32) / 255;
    let b = (a_b * (255 - amount as u32) + b_b * amount as u32) / 255;
    (r << 16) | (g << 8) | b
}
