//! App-tile icon drawing, extracted from `main.rs` verbatim (M1, behavior
//! preserving): the small glyph-per-app enum, its name/color/shared-icon-id
//! lookups, and the tile painter that draws it.

use libwoven::design_system::{IconMetrics, ICON_GRAMMAR};
use libwoven::graphics::Renderer;
use libwoven::icons::IconAppearance;
use libwoven::{rgb, Canvas};

use crate::geometry::Area;
use crate::tokens::theme_accent;
use crate::{color_of, fill_rounded, outline, rect_of};

/// The shell tile painter and the shared 8x8 pack now resolve icons through
/// one semantic catalog. Keeping this alias preserves the shell's local name
/// while removing the duplicate enum and name-mapping table.
pub use libwoven::icons::IconId as AppIcon;

pub fn app_icon(name: &[u8]) -> AppIcon {
    libwoven::icons::IconId::from_app_name(name)
}

/// Minimal tile for dense grids: the app's own colour. The overview repeats
/// every icon across many small tiles, so the full detailed painter is reserved
/// for the desktop and taskbar where each icon is drawn far fewer times. The
/// grid's own highlight behind this tile shows selection.
pub fn draw_app_icon_light(canvas: &mut Canvas<'_>, x: i32, y: i32, icon: AppIcon, size: i32) {
    let IconAppearance { fill, .. } = IconAppearance::for_id(icon);
    fill_rounded(
        canvas,
        Area::new(x, y, size, size),
        (size / 4).max(1) as usize,
        fill,
    );
}

/// Draw a compact Fluent-inspired app tile. The icon is composed from
/// antialiased rounded primitives; the former low-resolution bitmap overlay
/// made every launcher icon read as jagged pixel art at desktop scale.
pub fn draw_app_icon(
    canvas: &mut Canvas<'_>,
    x: i32,
    y: i32,
    icon: AppIcon,
    size: i32,
    selected: bool,
) {
    let IconAppearance { fill, ink } = IconAppearance::for_id(icon);
    let metrics: IconMetrics = ICON_GRAMMAR.metrics(size);
    // A rounded tile with a soft offset shadow, Fluent-style, instead of a
    // hard-edged square with a flat black square behind it. Uses the
    // shared `Renderer::shadow` primitive rather than a second hand-offset
    // `fill_rounded` call.
    let radius = metrics.radius;
    Renderer::new(canvas).shadow(
        rect_of(Area::new(x, y, size, size)),
        1,
        2,
        radius,
        color_of(rgb(0, 0, 0)),
        72,
    );
    fill_rounded(canvas, Area::new(x, y, size, size), radius, fill);
    fill_rounded(
        canvas,
        Area::new(
            x + metrics.inner_inset,
            y + metrics.inner_inset,
            size - 2 * metrics.inner_inset,
            metrics.inner_height,
        ),
        metrics.inner_radius,
        ink,
    );
    if selected {
        outline(
            canvas,
            Area::new(x - 1, y - 1, size + 2, size + 2),
            theme_accent(),
        );
    }
    let left = x + metrics.glyph_left;
    let top = y + metrics.glyph_top;
    let span = metrics.glyph_span;
    match icon {
        AppIcon::Files => {
            // Folder shape with tab
            fill_rounded(canvas, Area::new(left, top - 2, span / 2 + 2, 5), 2, ink);
            fill_rounded(canvas, Area::new(left, top + 3, span, span / 2), 3, ink);
            // Inner lines (file lines)
            for i in 0..3 {
                fill_rounded(canvas, Area::new(left + 3, top + 5 + i * 3, span - 6, 1), 0, fill);
            }
        }
        AppIcon::Terminal => {
            // Terminal window with prompt
            fill_rounded(canvas, Area::new(left, top, span, span), 2, ink);
            fill_rounded(canvas, Area::new(left + 2, top + 2, span - 4, 3), 1, fill);
            // Prompt arrow
            canvas.fill_rect(left + 3, top + 7, 2, 2, fill);
            canvas.fill_rect(left + 5, top + 7, 2, 2, fill);
            canvas.fill_rect(left + 3, top + 9, 2, 2, fill);
            // Cursor
            fill_rounded(canvas, Area::new(left + 8, top + 7, 4, 2), 0, fill);
        }
        AppIcon::Store => {
            // Shopping bag shape
            fill_rounded(canvas, Area::new(left + 2, top, span - 4, 3), 1, ink);
            fill_rounded(canvas, Area::new(left, top + 3, span, span - 3), 2, ink);
            // Handle
            fill_rounded(canvas, Area::new(left + span / 2 - 2, top - 2, 4, 4), 1, fill);
        }
        AppIcon::Security => {
            // Shield shape
            fill_rounded(canvas, Area::new(left + 2, top - 1, span - 4, 4), 2, ink);
            fill_rounded(canvas, Area::new(left, top + 2, span, span - 2), 2, ink);
            // Checkmark
            canvas.fill_rect(left + 4, top + 6, 2, 2, fill);
            canvas.fill_rect(left + 6, top + 8, 2, 2, fill);
            canvas.fill_rect(left + 8, top + 6, 2, 2, fill);
            canvas.fill_rect(left + 10, top + 4, 2, 2, fill);
        }
        AppIcon::Images => {
            // Picture frame with mountain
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
            // Calculator body
            fill_rounded(canvas, Area::new(left, top, span, span), 2, ink);
            fill_rounded(canvas, Area::new(left + 2, top + 2, span - 4, 4), 1, fill);
            // Buttons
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
        }
        AppIcon::Settings => {
            // Gear with teeth
            fill_rounded(canvas, Area::new(left + 1, top + 1, span - 2, span - 2), (span / 2 - 1) as usize, ink);
            fill_rounded(canvas, Area::new(left + 5, top + 5, span - 10, span - 10), (span / 3) as usize, fill);
            // Teeth
            for i in 0..4 {
                canvas.fill_rect(left + span / 2 - 1, top + (i as i32) * (span / 3), 2, 3, ink);
            }
        }
        AppIcon::Monitor => {
            // Monitor with stand
            fill_rounded(canvas, Area::new(left, top, span, span - 4), 2, ink);
            fill_rounded(canvas, Area::new(left + 2, top + 2, span - 4, span - 8), 1, fill);
            fill_rounded(canvas, Area::new(left + span / 2 - 3, top + span - 3, 6, 4), 1, ink);
        }
        AppIcon::Installer => {
            // Box with arrow
            fill_rounded(canvas, Area::new(left, top + 2, span, span - 2), 2, ink);
            // Down arrow
            canvas.fill_rect(left + span / 2 - 1, top + 4, 2, 6, fill);
            canvas.fill_rect(left + span / 2 - 3, top + 8, 6, 2, fill);
        }
        AppIcon::Update | AppIcon::Ai | AppIcon::Generic => {
            // Circular refresh arrow
            fill_rounded(canvas, Area::new(left, top + 2, span, span - 4), (span / 2) as usize, ink);
            fill_rounded(canvas, Area::new(left + 4, top + 6, span - 8, span - 12), (span / 3) as usize, fill);
        }
    }
}
