use super::*;

const ART_WIDTH: usize = 1672;
const ART_HEIGHT: usize = 941;
const ART_STRIDE: usize = ART_WIDTH * 3;
const ART_BYTES: usize = ART_STRIDE * ART_HEIGHT;
const ART: &[u8] = include_bytes!("../../../assets/wallpapers/sunset-1672x941-rgb24.zlib");

struct Artwork(UnsafeCell<[u8; ART_BYTES]>);

// SAFETY: only shell main writes the buffer, once, before publishing its
// immutable reference to the single-threaded renderer.
unsafe impl Sync for Artwork {}

static SUNSET: Artwork = Artwork(UnsafeCell::new([0; ART_BYTES]));
static ARTWORK_CLAIMED: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

pub(super) fn load_artwork() -> Option<&'static [u8]> {
    if ARTWORK_CLAIMED.swap(true, Ordering::AcqRel) {
        return None;
    }
    // SAFETY: this call owns the only mutable access. The buffer is never
    // modified after the immutable reference is published.
    let pixels = unsafe { &mut *SUNSET.0.get() };
    let decoded = miniz_oxide::inflate::decompress_slice_iter_to_slice(
        pixels,
        core::iter::once(ART),
        true,
        false,
    );
    if decoded.ok() != Some(ART_BYTES) {
        return None;
    }
    for row in pixels.as_chunks_mut::<ART_STRIDE>().0 {
        for index in 3..row.len() {
            row[index] = row[index].wrapping_add(row[index - 3]);
        }
    }
    Some(pixels)
}

const INK: u32 = rgb(244, 249, 255);
const MUTED: u32 = rgb(191, 216, 244);
const FIELD: u32 = rgb(12, 32, 68);
const CYAN: u32 = rgb(94, 208, 255);

const BODY_SIZE: u16 = 17;

fn text_width(text: &str) -> i32 {
    libwoven::ui_text_width(text, BODY_SIZE)
}

fn draw_text(canvas: &mut Canvas<'_>, x: i32, y: i32, text: &str, ink: u32, size: u16) {
    let visible = Area::new(
        canvas.x(),
        canvas.y(),
        canvas.width() as i32,
        canvas.height() as i32,
    );
    let bounds = Area::new(
        x - 3,
        y,
        libwoven::ui_text_width(text, size) + 6,
        libwoven::ui_line_height(size),
    );
    if !visible.intersect(bounds).is_empty() {
        canvas.draw_system_text_proportional(x, y, text, ink, size);
    }
}

fn center_text(canvas: &mut Canvas<'_>, area: Area, text: &str, ink: u32, size: u16) {
    draw_text(
        canvas,
        area.x + (area.width - libwoven::ui_text_width(text, size)) / 2,
        area.y + (area.height - libwoven::ui_line_height(size)) / 2,
        text,
        ink,
        size,
    );
}

fn artwork_color(pixels: &[u8], row: usize, column: usize) -> u32 {
    let index = (row + column) * 3;
    rgb(pixels[index], pixels[index + 1], pixels[index + 2])
}

/// Native footer glyphs with 4×4 coverage sampling for smooth curved strokes.
fn action_icon(canvas: &mut Canvas<'_>, area: Area, action: usize, dimmed: bool) {
    let size = 24;
    let left = area.x + (area.width - size) / 2;
    let top = area.y + (area.height - size) / 2;
    let above = dimmed && action == 2;
    for y in 0..size {
        for x in 0..size {
            let mut coverage = 0u16;
            for sy in 0..4 {
                for sx in 0..4 {
                    let x = x * 4 + sx - 48;
                    let y = y * 4 + sy - 48;
                    let d = x * x + y * y;
                    let ring = (29 * 29..=37 * 37).contains(&d);
                    let on = match action {
                        0 => {
                            (ring && (y >= -18 || x.abs() >= 15))
                                || (x.abs() <= 4 && (-40..=0).contains(&y))
                        }
                        1 => {
                            (ring && (x < 15 || y > -10))
                                || ((17..=38).contains(&x)
                                    && (-37..=-12).contains(&y)
                                    && y >= x - 50)
                        }
                        2 if above => {
                            (19 * 19..=25 * 25).contains(&d)
                                || (x.abs() <= 3 && (30..=40).contains(&y.abs()))
                                || (y.abs() <= 3 && (30..=40).contains(&x.abs()))
                                || ((23..=30).contains(&x.abs()) && (23..=30).contains(&y.abs()))
                        }
                        2 => d <= 35 * 35 && (x - 18) * (x - 18) + (y + 12) * (y + 12) > 29 * 29,
                        _ => ring || (d <= 29 * 29 && x <= 0),
                    };
                    coverage += u16::from(on);
                }
            }
            if coverage != 0 {
                canvas.blend_pixel(left + x, top + y, INK, (coverage * 255 / 16) as u8);
            }
        }
    }
}

fn bordered(canvas: &mut Canvas<'_>, area: Area, edge: u32, fill: u32) {
    fill_rounded(canvas, area, 10, edge);
    fill_rounded(
        canvas,
        Area::new(area.x + 1, area.y + 1, area.width - 2, area.height - 2),
        9,
        fill,
    );
}

fn avatar(canvas: &mut Canvas<'_>, x: i32, y: i32, radius: i32, contrast: bool) {
    let reach = if contrast { radius } else { radius + 10 };
    let left = canvas.x().max(x - reach);
    let top = canvas.y().max(y - reach);
    let right = (canvas.x() + canvas.width() as i32).min(x + reach + 1);
    let bottom = (canvas.y() + canvas.height() as i32).min(y + reach + 1);
    for py in top..bottom {
        for px in left..right {
            let dx = px - x;
            let dy = py - y;
            let distance = dx * dx + dy * dy;
            let outer = ((radius * radius + radius / 2 - distance) * 255 / radius).clamp(0, 255);
            if outer == 0 {
                let halo = ((reach * reach - distance) * 54
                    / (reach * reach - (radius - 1) * (radius - 1)))
                    .clamp(0, 54);
                if !contrast && halo > 0 {
                    canvas.blend_pixel(
                        px,
                        py,
                        if dx > radius / 2 {
                            rgb(255, 136, 40)
                        } else {
                            rgb(30, 135, 255)
                        },
                        halo as u8,
                    );
                }
                continue;
            }
            let ring = if contrast {
                INK
            } else if dx < 0 {
                blend(
                    rgb(46, 101, 255),
                    CYAN,
                    ((dy + radius) * 255 / (radius * 2)) as u8,
                )
            } else {
                blend(rgb(255, 160, 50), CYAN, (dx * 255 / radius) as u8)
            };
            let inner = radius - 5;
            let edge = ((distance - inner * inner + inner / 2) * 255 / inner).clamp(0, 255);
            canvas.blend_pixel(px, py, blend(ring, FIELD, edge as u8), outer as u8);
        }
    }
    let head = radius * 2 / 5;
    fill_circle(canvas, x, y - radius / 4, head, INK);
    let width = radius * 4 / 5;
    fill_rounded(
        canvas,
        Area::new(x - width / 2, y + radius / 9, width, radius * 3 / 8),
        (radius / 6) as usize,
        INK,
    );
}

fn eye(canvas: &mut Canvas<'_>, area: Area, revealed: bool) {
    let x = area.x + area.width / 2;
    let y = area.y + area.height / 2;
    for (row, width) in [8, 14, 18, 14, 8].into_iter().enumerate() {
        let offset = row as i32 - 2;
        let py = y + offset * 2;
        if offset.abs() == 2 {
            canvas.fill_rect(x - width / 2, py, width as usize, 2, INK);
        } else {
            canvas.fill_rect(x - width / 2, py, 2, 2, INK);
            canvas.fill_rect(x + width / 2 - 2, py, 2, 2, INK);
        }
    }
    fill_circle(canvas, x, y + 1, 5, INK);
    if revealed {
        for step in -8..=8 {
            canvas.fill_rect(x + step, y - step, 2, 2, CYAN);
        }
    }
}

impl Desktop {
    pub(super) fn login_panel(&self) -> Area {
        let width = (self.width - 32).clamp(1, 408);
        let height = if self.height >= 560 { 310 } else { 238 };
        let y = (self.height * 53 / 100 - height / 2).clamp(4, (self.height - 58 - height).max(4));
        Area::new((self.width - width) / 2, y, width, height)
    }

    fn login_account(&self) -> Area {
        let panel = self.login_panel();
        let y = panel.y + panel.height - 170;
        Area::new(panel.x + 8, y, panel.width - 16, 32)
    }

    fn login_menu_row(&self, index: usize) -> Area {
        let account = self.login_account();
        let width = account.width.min(268);
        Area::new(
            account.x + (account.width - width) / 2,
            account.y + 32 + index as i32 * 29,
            width,
            29,
        )
    }

    pub(super) fn login_field(&self) -> Area {
        let account = self.login_account();
        Area::new(account.x, account.y + 44, account.width, 44)
    }

    fn login_eye(&self) -> Area {
        let field = self.login_field();
        Area::new(field.x + field.width - 44, field.y, 44, field.height)
    }

    fn login_submit(&self) -> Area {
        let field = self.login_field();
        Area::new(field.x + 34, field.y + 58, field.width - 68, 44)
    }

    pub(super) fn login_footer(&self) -> Area {
        Area::new(0, self.height - 52, self.width, 52)
    }

    fn login_action(&self, index: usize) -> Area {
        let inset = if self.width >= 700 { 42 } else { 14 };
        let x = if index < 3 {
            inset + index as i32 * 48
        } else {
            self.width - 268
        };
        Area::new(x, self.height - 44, 40, 36)
    }

    fn login_volume(&self) -> Area {
        Area::new(self.width - 184, self.height - 44, 32, 36)
    }

    fn login_name(&self, index: usize, buffer: &mut [u8; 32]) -> usize {
        let name = self.accounts[index]
            .as_ref()
            .map_or(&b""[..], |account| account.name());
        let maximum = ((self.login_menu_row(0).width - 24) / OVERVIEW_TEXT_ADVANCE).max(0) as usize;
        let length = label(name, maximum, buffer);
        if length > 0 {
            buffer[0] = buffer[0].to_ascii_uppercase();
        }
        length
    }

    fn login_backdrop(&self, canvas: &mut Canvas<'_>) {
        if high_contrast() {
            canvas.shade(|_, _| 0);
            return;
        }
        let Some(pixels) = self.login_artwork else {
            let bottom = self.height.max(1);
            canvas.shade(|_, y| {
                blend(
                    rgb(29, 75, 144),
                    rgb(6, 18, 57),
                    ((y.max(0) * 255) / bottom).clamp(0, 255) as u8,
                )
            });
            return;
        };
        let width = self.width.max(1) as usize;
        let height = self.height.max(1) as usize;
        // Scale to fill and crop from the center, preserving the artwork's aspect ratio.
        let scaled_width = width.max(height * ART_WIDTH / ART_HEIGHT);
        let scaled_height = height.max(width * ART_HEIGHT / ART_WIDTH);
        let inset_x = (scaled_width - width) / 2;
        let inset_y = (scaled_height - height) / 2;
        let mut previous = -1;
        let mut row = 0;
        let mut next_row = 0;
        let mut fraction_y = 0;
        // Fixed-point bilinear sampling keeps gradients and silhouettes from
        // inheriting the hard edges of the source texture.
        let step_x = ((ART_WIDTH - 1) << 16) / scaled_width;
        let step_y = ((ART_HEIGHT - 1) << 16) / scaled_height;
        canvas.shade(|x, y| {
            if previous != y {
                let sample = (y.max(0) as usize + inset_y) * step_y;
                let sy = (sample >> 16).min(ART_HEIGHT - 1);
                row = sy * ART_WIDTH;
                next_row = (sy + 1).min(ART_HEIGHT - 1) * ART_WIDTH;
                fraction_y = (sample >> 8) as u8;
                previous = y;
            }
            let sample = (x.max(0) as usize + inset_x) * step_x;
            let column = (sample >> 16).min(ART_WIDTH - 1);
            let next = (column + 1).min(ART_WIDTH - 1);
            let fraction_x = (sample >> 8) as u8;
            let top = blend(
                artwork_color(pixels, row, next),
                artwork_color(pixels, row, column),
                fraction_x,
            );
            let bottom = blend(
                artwork_color(pixels, next_row, next),
                artwork_color(pixels, next_row, column),
                fraction_x,
            );
            let color = blend(bottom, top, fraction_y);
            if self.login_dimmed {
                blend(0, color, 108)
            } else {
                color
            }
        });
    }

    pub(super) fn render_lock(&self, canvas: &mut Canvas<'_>) {
        self.login_backdrop(canvas);
        let panel = self.login_panel();
        let account = self.login_account();
        let field = self.login_field();
        let catalog = shell_catalog(self.language);
        let visible = Area::new(
            canvas.x(),
            canvas.y(),
            canvas.width() as i32,
            canvas.height() as i32,
        );
        let contrast = high_contrast();
        let edge = if contrast { INK } else { CYAN };
        let fill = if contrast { 0 } else { FIELD };

        if !visible.intersect(panel).is_empty() {
            let radius = if self.height >= 560 { 61 } else { 29 };
            avatar(
                canvas,
                self.width / 2,
                account.y - radius - 8,
                radius,
                contrast,
            );
            let mut name = [0; 32];
            let title = match self.mode {
                LockMode::SignIn => {
                    let length = self.login_name(self.chosen, &mut name);
                    if length == 0 {
                        "WovenHat"
                    } else {
                        core::str::from_utf8(&name[..length]).unwrap_or("WovenHat")
                    }
                }
                LockMode::Lock => catalog.lookup("locked", "Locked"),
                LockMode::ChangePin => catalog.lookup("change_pin", "Change PIN"),
            };
            center_text(canvas, account, title, INK, 23);
            if self.mode == LockMode::SignIn && self.accounts.iter().flatten().count() > 1 {
                let x = self.width / 2 + libwoven::ui_text_width(title, 23) / 2 + 13;
                let y = account.y + 13;
                for i in 0..5 {
                    canvas.fill_rect(x + i, y + i, 2, 2, INK);
                    canvas.fill_rect(x + 8 - i, y + i, 2, 2, INK);
                }
            }

            let error = self.prompt != LockPrompt::Enter;
            bordered(
                canvas,
                field,
                if error && !contrast {
                    rgb(255, 161, 140)
                } else {
                    edge
                },
                fill,
            );
            let lock_x = field.x + 14;
            let lock_y = field.y + 11;
            fill_rounded(canvas, Area::new(lock_x + 3, lock_y, 12, 15), 5, MUTED);
            fill_rounded(canvas, Area::new(lock_x + 5, lock_y + 2, 8, 11), 3, fill);
            bordered(canvas, Area::new(lock_x, lock_y + 9, 18, 13), MUTED, fill);
            let eye_area = self.login_eye();
            eye(canvas, eye_area, self.login_reveal_until != 0);
            let text_y = field.y + (field.height - libwoven::ui_line_height(BODY_SIZE)) / 2;
            if self.entry_length > 0 {
                let start = field.x + 43;
                let capacity = ((eye_area.x - start) / OVERVIEW_TEXT_ADVANCE).max(0) as usize;
                let from = self.entry_length.saturating_sub(capacity);
                if self.login_reveal_until != 0 {
                    let digits =
                        core::str::from_utf8(&self.entry[from..self.entry_length]).unwrap_or("");
                    draw_text(canvas, start, text_y, digits, INK, BODY_SIZE);
                } else {
                    for index in 0..self.entry_length - from {
                        fill_circle(
                            canvas,
                            start + index as i32 * OVERVIEW_TEXT_ADVANCE + 4,
                            field.y + field.height / 2,
                            7,
                            INK,
                        );
                    }
                }
            } else {
                let prompt = match (self.prompt, self.mode, self.change_pin) {
                    (LockPrompt::Wrong, _, _) => catalog.lookup("wrong_pin", "Wrong PIN"),
                    (LockPrompt::LockedOut, _, _) => {
                        catalog.lookup("try_again_shortly", "Try again shortly")
                    }
                    (_, LockMode::ChangePin, Some(ChangePinStep::Current)) => {
                        catalog.lookup("current_pin", "Current PIN")
                    }
                    (_, LockMode::ChangePin, Some(ChangePinStep::New)) => {
                        catalog.lookup("new_pin", "New PIN")
                    }
                    (_, LockMode::ChangePin, Some(ChangePinStep::Confirm)) => {
                        catalog.lookup("confirm_new_pin", "Confirm new PIN")
                    }
                    _ => catalog.lookup("enter_pin", "Enter PIN"),
                };
                draw_text(canvas, field.x + 43, text_y, prompt, MUTED, BODY_SIZE);
            }

            let submit = self.login_submit();
            if contrast {
                bordered(canvas, submit, INK, 0);
            } else {
                Renderer::new(canvas).rounded_rect_gradient(
                    rect_of(submit),
                    10,
                    color_of(rgb(30, 150, 245)),
                    color_of(rgb(13, 78, 218)),
                );
            }
            let text = match self.mode {
                LockMode::SignIn => catalog.lookup("sign_in", "Sign in"),
                LockMode::Lock => "Unlock",
                LockMode::ChangePin => "Continue",
            };
            let text_area = Area::new(submit.x - 12, submit.y, submit.width, submit.height);
            center_text(canvas, text_area, text, INK, 19);
            let arrow_x = submit.x + submit.width / 2 + libwoven::ui_text_width(text, 19) / 2 + 5;
            let arrow_y = submit.y + submit.height / 2;
            canvas.fill_rect(arrow_x, arrow_y, 16, 2, INK);
            for i in 0..6 {
                canvas.fill_rect(arrow_x + 10 + i, arrow_y - 5 + i, 2, 2, INK);
                canvas.fill_rect(arrow_x + 10 + i, arrow_y + 6 - i, 2, 2, INK);
            }

            if self.login_picker_open {
                for index in 0..MAX_ACCOUNTS {
                    if self.accounts[index].is_none() {
                        continue;
                    }
                    let row = self.login_menu_row(index);
                    let length = self.login_name(index, &mut name);
                    let text = core::str::from_utf8(&name[..length]).unwrap_or("");
                    bordered(
                        canvas,
                        row,
                        edge,
                        if index == self.chosen && !contrast {
                            rgb(17, 68, 124)
                        } else {
                            fill
                        },
                    );
                    center_text(canvas, row, text, INK, BODY_SIZE);
                }
            }
        }

        let footer = self.login_footer();
        if !visible.intersect(footer).is_empty() {
            canvas.blend_rect(
                footer.x,
                footer.y,
                footer.width as usize,
                footer.height as usize,
                rgb(3, 13, 34),
                192,
            );
            if self.mode == LockMode::SignIn {
                for index in 0..4 {
                    let area = self.login_action(index);
                    if (index == 3 && self.width < 620) || visible.intersect(area).is_empty() {
                        continue;
                    }
                    if high_contrast() {
                        bordered(canvas, area, INK, 0);
                    }
                    action_icon(canvas, area, index, self.login_dimmed);
                }
                if self.width >= 620 {
                    let volume = self.login_volume();
                    status::draw_network(
                        canvas,
                        volume.x - 25,
                        volume.y + 10,
                        self.status.network,
                        INK,
                        MUTED,
                    );
                    status::draw_volume(
                        canvas,
                        volume.x + 8,
                        volume.y + 10,
                        self.status.volume,
                        INK,
                        MUTED,
                    );
                }
            }
            let (bytes, length) = clock_text(self.time, false);
            let time = core::str::from_utf8(&bytes[..length]).unwrap_or("");
            let date = date_text(self.time);
            let date = core::str::from_utf8(&date).unwrap_or("");
            let right = self.width - 18;
            draw_text(
                canvas,
                right - libwoven::ui_text_width(time, 21),
                footer.y + 4,
                time,
                INK,
                21,
            );
            draw_text(
                canvas,
                right - text_width(date),
                footer.y + 29,
                date,
                MUTED,
                BODY_SIZE,
            );
        }
    }

    pub(super) fn login_pointer_moved(&mut self) -> Area {
        if self.login_eye().contains(self.pointer.0, self.pointer.1) {
            return Area::new(0, 0, 0, 0);
        }
        self.login_pointer_release()
    }

    pub(super) fn login_pointer_release(&mut self) -> Area {
        if self.login_reveal_until == 0 {
            return Area::new(0, 0, 0, 0);
        }
        self.login_reveal_until = 0;
        self.login_field()
    }

    pub(super) fn login_pointer_press(&mut self) -> Area {
        let (x, y) = self.pointer;
        if self.login_picker_open {
            for index in 0..MAX_ACCOUNTS {
                if self.accounts[index].is_some() && self.login_menu_row(index).contains(x, y) {
                    self.chosen = index;
                    self.forget_entry();
                    self.prompt = LockPrompt::Enter;
                    break;
                }
            }
            self.login_picker_open = false;
            return self.login_panel();
        }
        if self.mode == LockMode::SignIn
            && self.login_account().contains(x, y)
            && self.accounts.iter().flatten().count() > 1
        {
            self.login_picker_open = true;
            self.forget_entry();
            return self.login_panel();
        }
        if self.login_eye().contains(x, y) && self.entry_length != 0 {
            self.login_reveal_until =
                libwoven::ticks().saturating_add(2 * libwoven::time::TICKS_PER_SECOND);
            return self.login_field();
        }
        if self.login_submit().contains(x, y) {
            return self.lock_key(Key::Enter);
        }
        if self.mode == LockMode::SignIn {
            if self.login_action(0).contains(x, y) {
                return self.power(false);
            }
            if self.login_action(1).contains(x, y) {
                return self.power(true);
            }
            if self.login_action(2).contains(x, y) {
                self.login_dimmed = !self.login_dimmed;
                return self.screen();
            }
            if self.width >= 620 && self.login_action(3).contains(x, y) {
                return self.toggle_login_contrast();
            }
            if self.width >= 620 && self.login_volume().contains(x, y) {
                let _ = self.status.toggle_mute();
                return self.login_footer();
            }
        }
        Area::new(0, 0, 0, 0)
    }
}
