use libwoven::ui::Theme;
use libwoven::{rgb, Canvas, GraphicsSurface};

const WIDTH: u32 = 640;
const HEIGHT: u32 = 480;
const BACKGROUND: u32 = rgb(16, 19, 23);
const POINTER_MARKER: u32 = rgb(255, 80, 80);
const THEME: Theme = Theme::DARK;
const BUTTON_X: i32 = 250;
const BUTTON_Y: i32 = 145;
const BUTTON_WIDTH: usize = 80;
const BUTTON_HEIGHT: usize = 20;
const PANEL_X: i32 = 12;
const PANEL_Y: i32 = 12;
const PANEL_WIDTH: usize = 336;
const PANEL_HEIGHT: usize = 176;
const MAX_EVENTS: u64 = 16;
const MAX_SURFACE_WIDTH: usize = 1280;
const MAX_SURFACE_HEIGHT: usize = 800;
const MAX_ADMIN_ROWS: usize = 16;
const MODE_AUTH_NAME: u8 = 1;
const MODE_AUTH_PIN: u8 = 2;
const MODE_DIRECTORY: u8 = 3;
const MODE_ACCESS_DENIED: u8 = 4;
const MODE_ADD_USER_NAME: u8 = 5;
const MODE_ADD_USER_PIN: u8 = 6;
const MODE_ADD_GROUP_NAME: u8 = 7;
const MODE_ADD_MEMBER_USER: u8 = 8;
const MODE_ADD_MEMBER_GROUP: u8 = 9;
const MODE_REMOVE_MEMBER_USER: u8 = 10;
const MODE_REMOVE_MEMBER_GROUP: u8 = 11;
const MODE_DELETE_USER: u8 = 12;
const MODE_SET_LOCKOUT: u8 = 13;

#[derive(Clone, Copy)]
struct AdminRow {
    id: u32,
    name: [u8; libwoven::accounts::MAX_NAME],
    length: usize,
    administrator: bool,
}

impl AdminRow {
    const EMPTY: Self = Self {
        id: 0,
        name: [0; libwoven::accounts::MAX_NAME],
        length: 0,
        administrator: false,
    };
}

#[derive(Clone, Copy)]
struct AdminUi {
    mode: u8,
    session: Option<libwoven::identity::SessionId>,
    name: [u8; libwoven::accounts::MAX_NAME],
    name_length: usize,
    pin: [u8; libwoven::accounts::MAX_PIN],
    pin_length: usize,
    input: [u8; libwoven::accounts::MAX_NAME],
    input_length: usize,
    pending_id: u32,
    users: [AdminRow; MAX_ADMIN_ROWS],
    groups: [AdminRow; MAX_ADMIN_ROWS],
    user_count: usize,
    group_count: usize,
}

impl AdminUi {
    const EMPTY: Self = Self {
        mode: 0,
        session: None,
        name: [0; libwoven::accounts::MAX_NAME],
        name_length: 0,
        pin: [0; libwoven::accounts::MAX_PIN],
        pin_length: 0,
        input: [0; libwoven::accounts::MAX_NAME],
        input_length: 0,
        pending_id: 0,
        users: [AdminRow::EMPTY; MAX_ADMIN_ROWS],
        groups: [AdminRow::EMPTY; MAX_ADMIN_ROWS],
        user_count: 0,
        group_count: 0,
    };

    fn clear_secret(&mut self) {
        for byte in &mut self.pin {
            // SAFETY: volatile clearing prevents the compiler from eliding
            // removal of the administrator credential from this UI state.
            unsafe { core::ptr::write_volatile(byte, 0) };
        }
        self.pin_length = 0;
    }

    fn close(&mut self) {
        if let Some(session) = self.session.take() {
            let _ = libwoven::identity::session_close(session);
        }
        self.clear_secret();
        self.name.fill(0);
        self.name_length = 0;
        self.input.fill(0);
        self.input_length = 0;
        self.pending_id = 0;
        self.users = [AdminRow::EMPTY; MAX_ADMIN_ROWS];
        self.groups = [AdminRow::EMPTY; MAX_ADMIN_ROWS];
        self.user_count = 0;
        self.group_count = 0;
        self.mode = 0;
    }

    fn clear_input(&mut self) {
        self.input.fill(0);
        self.input_length = 0;
    }

    fn begin_input(&mut self, mode: u8) {
        self.clear_input();
        self.pending_id = 0;
        self.mode = mode;
    }
}

struct PixelBuffer(core::cell::UnsafeCell<[u32; MAX_SURFACE_WIDTH * MAX_SURFACE_HEIGHT]>);

// SAFETY: the security GUI is single-threaded and owns this buffer exclusively.
unsafe impl Sync for PixelBuffer {}

static CANVAS_PIXELS: PixelBuffer =
    PixelBuffer(core::cell::UnsafeCell::new([0; MAX_SURFACE_WIDTH * MAX_SURFACE_HEIGHT]));

fn fail(code: u64) -> ! {
    let _ = libwoven::print("WovenSecurity: failure\n");
    libwoven::exit(code)
}

fn stroke_rect(canvas: &mut Canvas<'_>, x: i32, y: i32, width: usize, height: usize, color: u32) {
    canvas.fill_rect(x, y, width, 1, color);
    canvas.fill_rect(x, y + height as i32 - 1, width, 1, color);
    canvas.fill_rect(x, y, 1, height, color);
    canvas.fill_rect(x + width as i32 - 1, y, 1, height, color);
}

fn draw_number(
    canvas: &mut Canvas<'_>,
    x: i32,
    y: i32,
    label: &str,
    value: u64,
    digits: &mut [u8; 20],
) {
    canvas.draw_text_system(x, y, label, THEME.text);
    let text = libwoven::format_u64(value, digits);
    if let Ok(text) = core::str::from_utf8(text) {
        canvas.draw_text_system(x + label.len() as i32 * 6, y, text, THEME.accent);
    }
}

fn audit_count() -> u64 {
    let mut count = 0;
    for offset in 0..MAX_EVENTS {
        match libwoven::audit_read(offset) {
            Ok(Some(_)) => count += 1,
            Ok(None) | Err(_) => break,
        }
    }
    count
}

fn draw_security(
    canvas: &mut Canvas<'_>,
    pointer: Option<(u16, u16)>,
    pressed: bool,
    refresh_count: u32,
    admin: &AdminUi,
) {
    canvas.fill_rect(0, 0, canvas.width(), canvas.height(), BACKGROUND);
    canvas.fill_rect(PANEL_X, PANEL_Y, PANEL_WIDTH, PANEL_HEIGHT, THEME.surface);
    stroke_rect(canvas, PANEL_X, PANEL_Y, PANEL_WIDTH, PANEL_HEIGHT, THEME.accent);
    canvas.draw_text_system(PANEL_X + 10, PANEL_Y + 8, "WovenSecurity", THEME.text);
    if admin.mode != 0 {
        draw_admin(canvas, admin);
        if let Some((x, y)) = pointer {
            canvas.fill_rect(i32::from(x).saturating_sub(2), i32::from(y).saturating_sub(2), 5, 5, if pressed { THEME.text } else { POINTER_MARKER });
        }
        return;
    }
    canvas.draw_text_system(PANEL_X + 10, PANEL_Y + 36, "Current identity", THEME.accent);
    let mut digits = [0u8; 20];
    // SAFETY: argument-free identity query.
    draw_number(canvas, PANEL_X + 10, PANEL_Y + 54, "UID ", unsafe {
        libwoven::syscall::getuid()
    }, &mut digits);
    // SAFETY: argument-free identity query.
    draw_number(canvas, PANEL_X + 150, PANEL_Y + 54, "GID ", unsafe {
        libwoven::syscall::getgid()
    }, &mut digits);
    canvas.draw_text_system(PANEL_X + 10, PANEL_Y + 88, "Audit trail", THEME.accent);
    draw_number(canvas, PANEL_X + 10, PANEL_Y + 106, "Entries ", audit_count(), &mut digits);
    canvas.draw_text_system(PANEL_X + 10, PANEL_Y + 140, "Bounded view: 16 events", THEME.text);
    let mut refresh_digits = [0u8; 20];
    draw_number(
        canvas,
        PANEL_X + 10,
        PANEL_Y + 156,
        "Refreshes ",
        u64::from(refresh_count),
        &mut refresh_digits,
    );
    canvas.fill_rect(
        BUTTON_X,
        BUTTON_Y,
        BUTTON_WIDTH,
        BUTTON_HEIGHT,
        if pressed { THEME.accent } else { THEME.disabled },
    );
    canvas.draw_text_system(BUTTON_X + 14, BUTTON_Y + 6, "Refresh", THEME.text);
    if let Some((x, y)) = pointer {
        canvas.fill_rect(i32::from(x).saturating_sub(2), i32::from(y).saturating_sub(2), 5, 5, if pressed { THEME.text } else { POINTER_MARKER });
    }
}

fn draw_admin(canvas: &mut Canvas<'_>, admin: &AdminUi) {
    if admin.mode == MODE_ACCESS_DENIED {
        canvas.draw_text_system(PANEL_X + 10, PANEL_Y + 48, "Administrator access denied", THEME.text);
        canvas.draw_text_system(PANEL_X + 10, PANEL_Y + 82, "Press A to try again", THEME.text);
        return;
    }
    if admin.mode != MODE_DIRECTORY {
        canvas.draw_text_system(PANEL_X + 10, PANEL_Y + 36, "Administrator access", THEME.accent);
        let (prompt, source) = match admin.mode {
            MODE_AUTH_NAME => ("Account name", &admin.name[..admin.name_length]),
            MODE_AUTH_PIN | MODE_ADD_USER_PIN => {
                let mut field = [b' '; libwoven::accounts::MAX_PIN];
                for byte in field.iter_mut().take(admin.pin_length) {
                    *byte = b'*';
                }
                let text = core::str::from_utf8(&field[..admin.pin_length]).unwrap_or("");
                canvas.draw_text_system(PANEL_X + 10, PANEL_Y + 82, text, THEME.text);
                let prompt = if admin.mode == MODE_AUTH_PIN {
                    "Administrator PIN"
                } else {
                    "New user PIN"
                };
                canvas.draw_text_system(PANEL_X + 10, PANEL_Y + 60, prompt, THEME.text);
                canvas.draw_text_system(PANEL_X + 10, PANEL_Y + 116, "Enter: continue", THEME.text);
                return;
            }
            MODE_ADD_USER_NAME => ("New user name", &admin.input[..admin.input_length]),
            MODE_ADD_GROUP_NAME => ("New group name", &admin.input[..admin.input_length]),
            MODE_ADD_MEMBER_USER | MODE_REMOVE_MEMBER_USER => {
                ("User ID", &admin.input[..admin.input_length])
            }
            MODE_ADD_MEMBER_GROUP | MODE_REMOVE_MEMBER_GROUP => {
                ("Group ID", &admin.input[..admin.input_length])
            }
            MODE_DELETE_USER => ("Delete user ID", &admin.input[..admin.input_length]),
            MODE_SET_LOCKOUT => ("Max failures (1-32)", &admin.input[..admin.input_length]),
            _ => ("Administrator access", &[] as &[u8]),
        };
        canvas.draw_text_system(PANEL_X + 10, PANEL_Y + 60, prompt, THEME.text);
        let text = core::str::from_utf8(source).unwrap_or("");
        canvas.draw_text_system(PANEL_X + 10, PANEL_Y + 82, text, THEME.text);
        canvas.draw_text_system(PANEL_X + 10, PANEL_Y + 116, "Enter: continue", THEME.text);
        return;
    }
    canvas.draw_text_system(PANEL_X + 10, PANEL_Y + 36, "Administrator directory", THEME.accent);
    canvas.draw_text_system(PANEL_X + 10, PANEL_Y + 52, "Users", THEME.accent);
    let mut digits = [0u8; 20];
    for (row, item) in admin.users.iter().take(5).enumerate() {
        let name = core::str::from_utf8(&item.name[..item.length]).unwrap_or("?");
        let y = PANEL_Y + 68 + row as i32 * 14;
        draw_number(canvas, PANEL_X + 10, y, "", u64::from(item.id), &mut digits);
        canvas.draw_text_system(PANEL_X + 40, y, name, THEME.text);
        if item.administrator {
            canvas.draw_text_system(PANEL_X + 140, y, "admin", THEME.accent);
        }
    }
    canvas.draw_text_system(PANEL_X + 190, PANEL_Y + 52, "Groups", THEME.accent);
    for (row, item) in admin.groups.iter().take(5).enumerate() {
        let name = core::str::from_utf8(&item.name[..item.length]).unwrap_or("?");
        let y = PANEL_Y + 68 + row as i32 * 14;
        draw_number(canvas, PANEL_X + 190, y, "", u64::from(item.id), &mut digits);
        canvas.draw_text_system(PANEL_X + 220, y, name, THEME.text);
    }
    draw_number(canvas, PANEL_X + 10, PANEL_Y + 150, "Users ", admin.user_count as u64, &mut digits);
    draw_number(canvas, PANEL_X + 110, PANEL_Y + 150, "Groups ", admin.group_count as u64, &mut digits);
    canvas.draw_text_system(PANEL_X + 10, PANEL_Y + 168, "U user G group M/R member D delete L lockout", THEME.text);
}

fn refresh_admin(ui: &mut AdminUi) -> bool {
    let mut bytes = [0u8; libwoven::identity::ADMIN_QUERY_MAX_BYTES];
    let Ok(users) = libwoven::identity::admin_query(
        libwoven::identity::ADMIN_QUERY_USERS,
        &mut bytes,
    ) else {
        return false;
    };
    ui.users = [AdminRow::EMPTY; MAX_ADMIN_ROWS];
    ui.user_count = users.len().min(MAX_ADMIN_ROWS);
    for index in 0..ui.user_count {
        let Some(user) = users.user(index) else { return false };
        let row = &mut ui.users[index];
        row.id = user.id.0;
        row.length = user.name().len();
        row.name[..row.length].copy_from_slice(user.name());
        row.administrator = user.administrator;
    }
    let Ok(groups) = libwoven::identity::admin_query(
        libwoven::identity::ADMIN_QUERY_GROUPS,
        &mut bytes,
    ) else {
        return false;
    };
    ui.groups = [AdminRow::EMPTY; MAX_ADMIN_ROWS];
    ui.group_count = groups.len().min(MAX_ADMIN_ROWS);
    for index in 0..ui.group_count {
        let Some(group) = groups.group(index) else { return false };
        let row = &mut ui.groups[index];
        row.id = group.id.0;
        row.length = group.name().len();
        row.name[..row.length].copy_from_slice(group.name());
    }
    true
}

fn begin_admin(ui: &mut AdminUi) {
    let _ = libwoven::print("WovenSecurity: administrator authentication\n");
    if ui.name_length == 0 || ui.pin_length == 0 {
        ui.mode = 4;
        ui.clear_secret();
        return;
    }
    let Ok(session) = libwoven::identity::session_open(
        &ui.name[..ui.name_length],
        &ui.pin[..ui.pin_length],
    ) else {
        let _ = libwoven::print("WovenSecurity: administrator open denied\n");
        ui.mode = 4;
        ui.clear_secret();
        return;
    };
    if libwoven::identity::session_elevate(session, &ui.pin[..ui.pin_length]).is_err() {
        let _ = libwoven::print("WovenSecurity: administrator elevation denied\n");
        let _ = libwoven::identity::session_close(session);
        ui.clear_secret();
        ui.mode = 4;
        return;
    }
    ui.clear_secret();
    ui.session = Some(session);
    if refresh_admin(ui) {
        ui.mode = 3;
        let _ = libwoven::print("WovenSecurity: administrator directory ready\n");
    } else {
        let _ = libwoven::print("WovenSecurity: administrator query denied\n");
        ui.close();
        ui.mode = 4;
    }
}

fn mutation_failed(ui: &mut AdminUi, message: &'static str) {
    let _ = libwoven::print(message);
    ui.clear_input();
    ui.clear_secret();
    ui.mode = MODE_DIRECTORY;
}

fn mutation_refresh(ui: &mut AdminUi, message: &'static str) {
    let _ = libwoven::print(message);
    ui.clear_input();
    ui.clear_secret();
    if !refresh_admin(ui) {
        ui.close();
        ui.mode = MODE_ACCESS_DENIED;
    } else {
        ui.mode = MODE_DIRECTORY;
    }
}

fn finish_add_user(ui: &mut AdminUi) {
    if ui.input_length == 0 || ui.pin_length == 0 {
        mutation_failed(ui, "WovenSecurity: add user rejected\n");
        return;
    }
    if libwoven::identity::admin_add_user(
        &ui.input[..ui.input_length],
        &ui.pin[..ui.pin_length],
        false,
    )
    .is_ok()
    {
        mutation_refresh(ui, "WovenSecurity: user added\n");
    } else {
        mutation_failed(ui, "WovenSecurity: add user rejected\n");
    }
}

fn finish_add_group(ui: &mut AdminUi) {
    if ui.input_length == 0 {
        mutation_failed(ui, "WovenSecurity: add group rejected\n");
        return;
    }
    if libwoven::identity::admin_add_group(&ui.input[..ui.input_length]).is_ok() {
        mutation_refresh(ui, "WovenSecurity: group added\n");
    } else {
        mutation_failed(ui, "WovenSecurity: add group rejected\n");
    }
}

fn finish_group_member(ui: &mut AdminUi, add: bool) {
    let Some(user) = parse_u32(&ui.input[..ui.input_length]) else {
        mutation_failed(ui, "WovenSecurity: membership rejected\n");
        return;
    };
    ui.pending_id = user;
    ui.clear_input();
    ui.mode = if add { MODE_ADD_MEMBER_GROUP } else { MODE_REMOVE_MEMBER_GROUP };
}

fn finish_group_member_second(ui: &mut AdminUi, add: bool) {
    let Some(group_or_user) = parse_u32(&ui.input[..ui.input_length]) else {
        mutation_failed(ui, "WovenSecurity: membership rejected\n");
        return;
    };
    let (user, group) = (
        libwoven::identity::UserId(ui.pending_id),
        libwoven::identity::GroupId(group_or_user),
    );
    let result = if add {
        libwoven::identity::admin_add_group_member(user, group)
    } else {
        libwoven::identity::admin_remove_group_member(user, group)
    };
    if result.is_ok() {
        mutation_refresh(
            ui,
            if add {
                "WovenSecurity: membership added\n"
            } else {
                "WovenSecurity: membership removed\n"
            },
        );
    } else {
        mutation_failed(ui, "WovenSecurity: membership rejected\n");
    }
}

fn finish_delete_user(ui: &mut AdminUi) {
    let Some(user) = parse_u32(&ui.input[..ui.input_length]) else {
        mutation_failed(ui, "WovenSecurity: delete user rejected\n");
        return;
    };
    if libwoven::identity::admin_delete_user(libwoven::identity::UserId(user)).is_ok() {
        mutation_refresh(ui, "WovenSecurity: user deleted\n");
    } else {
        mutation_failed(ui, "WovenSecurity: delete user rejected\n");
    }
}

fn finish_set_lockout(ui: &mut AdminUi) {
    let Some(failures) = parse_u32(&ui.input[..ui.input_length]) else {
        mutation_failed(ui, "WovenSecurity: lockout policy rejected\n");
        return;
    };
    let Ok(failures) = u8::try_from(failures) else {
        mutation_failed(ui, "WovenSecurity: lockout policy rejected\n");
        return;
    };
    if libwoven::identity::admin_set_lockout_failures(failures).is_ok() {
        mutation_refresh(ui, "WovenSecurity: lockout policy updated\n");
    } else {
        mutation_failed(ui, "WovenSecurity: lockout policy rejected\n");
    }
}

fn render(
    window: &GraphicsSurface,
    pointer: Option<(u16, u16)>,
    pressed: bool,
    refresh_count: u32,
    admin: &AdminUi,
) -> bool {
    let pixels = unsafe { &mut *CANVAS_PIXELS.0.get() };
    let Some(mut canvas) = Canvas::new(
        pixels,
        0,
        0,
        window.width() as usize,
        window.height() as usize,
    ) else {
        return false;
    };
    draw_security(&mut canvas, pointer, pressed, refresh_count, admin);
    window.write_canvas(&canvas).is_ok()
}

fn send_resize(window: &GraphicsSurface, shell: libwoven::process::Id) -> bool {
    let mut response = [0u8; 16];
    response[..4].copy_from_slice(b"WRSZ");
    response[4..12].copy_from_slice(&window.handle().to_le_bytes());
    response[12..14].copy_from_slice(&(window.width() as u16).to_le_bytes());
    response[14..].copy_from_slice(&(window.height() as u16).to_le_bytes());
    libwoven::message_send(shell, &response).is_ok()
}

/// Open a read-only Security window through WovenShell's WOPN protocol.
pub fn run(shell: Option<&[u8]>) -> ! {
    let Some(shell) = shell.and_then(parse_u64).map(libwoven::process::Id) else {
        fail(7)
    };
    let mut window = GraphicsSurface::create(WIDTH, HEIGHT).unwrap_or_else(|_| fail(1));
    let mut admin = AdminUi::EMPTY;
    if !render(&window, None, false, 0, &admin) {
        fail(3)
    }
    if window.share_with(shell).is_err() {
        fail(4)
    }
    const TITLE: &[u8] = b"Security";
    let mut open = [0u8; 16 + TITLE.len()];
    open[..4].copy_from_slice(b"WOPN");
    open[4..12].copy_from_slice(&window.handle().to_le_bytes());
    open[12..14].copy_from_slice(&(WIDTH as u16).to_le_bytes());
    open[14..16].copy_from_slice(&(HEIGHT as u16).to_le_bytes());
    open[16..].copy_from_slice(TITLE);
    if libwoven::message_send(shell, &open).is_err()
        || libwoven::message_send(shell, b"WCAP\x01").is_err()
    {
        fail(5)
    }
    let _ = libwoven::print("WovenSecurity: window opened\n");
    let mut message = [0u8; 64];
    let mut pointer = None;
    let mut pointer_pressed = false;
    let mut refresh_count = 0u32;
    loop {
        if libwoven::wait_any(libwoven::wait::MESSAGE, None).is_err() {
            fail(6)
        }
        if let Ok((length, sender)) = libwoven::message_receive(&mut message) {
            if sender != shell {
                continue;
            }
            if message.get(..length.min(4)) == Some(&b"WCLS"[..]) {
                admin.close();
                break;
            }
            if message.get(..length) == Some(&b"WCAN"[..]) {
                pointer_pressed = false;
                if !render(&window, pointer, pointer_pressed, refresh_count, &admin) {
                    fail(8)
                }
                continue;
            }
            if message.get(..4) == Some(&b"WSIZ"[..]) && length == 8 {
                let width = u32::from(u16::from_le_bytes([message[4], message[5]])).min(MAX_SURFACE_WIDTH as u32);
                let height = u32::from(u16::from_le_bytes([message[6], message[7]])).min(MAX_SURFACE_HEIGHT as u32);
                if let Ok(resized) = GraphicsSurface::create(width, height) {
                    if resized.share_with(shell).is_ok() && send_resize(&resized, shell) {
                        if render(&resized, pointer, pointer_pressed, refresh_count, &admin) {
                            let previous = core::mem::replace(&mut window, resized);
                            drop(previous);
                            let _ = libwoven::print("WovenSecurity: window resized\n");
                        } else {
                            drop(resized);
                        }
                    } else {
                        drop(resized);
                    }
                }
            } else if message.get(..4) == Some(&b"WPMV"[..]) && length == 8 {
                pointer = Some((u16::from_le_bytes([message[4], message[5]]), u16::from_le_bytes([message[6], message[7]])));
                if !render(&window, pointer, pointer_pressed, refresh_count, &admin) { fail(8) }
                let _ = libwoven::print("WovenSecurity: pointer updated\n");
            } else if message.get(..4) == Some(&b"WPBT"[..]) && length == 10 && message[4] == 0 {
                let was_pressed = pointer_pressed;
                pointer_pressed = message[5] != 0;
                let local_x = u16::from_le_bytes([message[6], message[7]]);
                let local_y = u16::from_le_bytes([message[8], message[9]]);
                pointer = Some((local_x, local_y));
                if was_pressed && !pointer_pressed
                    && i32::from(local_x) >= BUTTON_X
                    && i32::from(local_x) < BUTTON_X + BUTTON_WIDTH as i32
                    && i32::from(local_y) >= BUTTON_Y
                    && i32::from(local_y) < BUTTON_Y + BUTTON_HEIGHT as i32
                {
                    refresh_count = refresh_count.saturating_add(1);
                    let _ = libwoven::print("WovenSecurity: pointer refreshed\n");
                }
                if !render(&window, pointer, pointer_pressed, refresh_count, &admin) { fail(8) }
                let _ = libwoven::print("WovenSecurity: pointer updated\n");
            } else if message.get(..4) == Some(&b"WKEY"[..]) && length >= 5 {
                match message[4] {
                    1 if admin.mode == MODE_AUTH_NAME => admin.mode = MODE_AUTH_PIN,
                    1 if admin.mode == MODE_AUTH_PIN => begin_admin(&mut admin),
                    1 if admin.mode == MODE_ADD_USER_NAME => admin.mode = MODE_ADD_USER_PIN,
                    1 if admin.mode == MODE_ADD_USER_PIN => finish_add_user(&mut admin),
                    1 if admin.mode == MODE_ADD_GROUP_NAME => finish_add_group(&mut admin),
                    1 if matches!(admin.mode, MODE_ADD_MEMBER_USER | MODE_REMOVE_MEMBER_USER) => {
                        let add = admin.mode == MODE_ADD_MEMBER_USER;
                        finish_group_member(&mut admin, add)
                    }
                    1 if matches!(admin.mode, MODE_ADD_MEMBER_GROUP | MODE_REMOVE_MEMBER_GROUP) => {
                        let add = admin.mode == MODE_ADD_MEMBER_GROUP;
                        finish_group_member_second(&mut admin, add)
                    }
                    1 if admin.mode == MODE_DELETE_USER => finish_delete_user(&mut admin),
                    1 if admin.mode == MODE_SET_LOCKOUT => finish_set_lockout(&mut admin),
                    2 if admin.mode == MODE_AUTH_NAME => {
                        admin.name_length = admin.name_length.saturating_sub(1)
                    }
                    2 if admin.mode == MODE_AUTH_PIN || admin.mode == MODE_ADD_USER_PIN => {
                        admin.pin_length = admin.pin_length.saturating_sub(1)
                    }
                    2 if matches!(
                        admin.mode,
                        MODE_ADD_USER_NAME
                            | MODE_ADD_GROUP_NAME
                            | MODE_ADD_MEMBER_USER
                            | MODE_ADD_MEMBER_GROUP
                            | MODE_REMOVE_MEMBER_USER
                            | MODE_REMOVE_MEMBER_GROUP
                            | MODE_DELETE_USER
                            | MODE_SET_LOCKOUT
                    ) => admin.input_length = admin.input_length.saturating_sub(1),
                    _ => {}
                }
                if !render(&window, pointer, pointer_pressed, refresh_count, &admin) { fail(8) }
            } else if length == 1
                && message[0] == b'a'
                && matches!(admin.mode, 0 | 3 | 4)
            {
                if admin.mode == 0 {
                    admin.mode = MODE_AUTH_NAME;
                } else if admin.mode == MODE_DIRECTORY || admin.mode == MODE_ACCESS_DENIED {
                    admin.close();
                    admin.mode = MODE_AUTH_NAME;
                }
                if !render(&window, pointer, pointer_pressed, refresh_count, &admin) { fail(8) }
            } else if length == 1 && admin.mode == MODE_DIRECTORY {
                match message[0] {
                    b'u' => admin.begin_input(MODE_ADD_USER_NAME),
                    b'g' => admin.begin_input(MODE_ADD_GROUP_NAME),
                    b'm' => admin.begin_input(MODE_ADD_MEMBER_USER),
                    b'r' => admin.begin_input(MODE_REMOVE_MEMBER_USER),
                    b'd' => admin.begin_input(MODE_DELETE_USER),
                    b'l' => admin.begin_input(MODE_SET_LOCKOUT),
                    _ => {}
                }
                if !render(&window, pointer, pointer_pressed, refresh_count, &admin) { fail(8) }
            } else if length == 1 && message[0].is_ascii_graphic() {
                if admin.mode == MODE_AUTH_NAME && admin.name_length < admin.name.len() {
                    admin.name[admin.name_length] = message[0];
                    admin.name_length += 1;
                } else if (admin.mode == MODE_AUTH_PIN || admin.mode == MODE_ADD_USER_PIN)
                    && admin.pin_length < admin.pin.len()
                    && message[0].is_ascii_digit()
                {
                    admin.pin[admin.pin_length] = message[0];
                    admin.pin_length += 1;
                } else if matches!(
                    admin.mode,
                    MODE_ADD_USER_NAME
                        | MODE_ADD_GROUP_NAME
                        | MODE_ADD_MEMBER_USER
                        | MODE_ADD_MEMBER_GROUP
                        | MODE_REMOVE_MEMBER_USER
                        | MODE_REMOVE_MEMBER_GROUP
                        | MODE_DELETE_USER
                        | MODE_SET_LOCKOUT
                ) && admin.input_length < admin.input.len()
                    && (admin.mode == MODE_ADD_USER_NAME
                        || admin.mode == MODE_ADD_GROUP_NAME
                        || message[0].is_ascii_digit())
                {
                    admin.input[admin.input_length] = message[0];
                    admin.input_length += 1;
                }
                if !render(&window, pointer, pointer_pressed, refresh_count, &admin) { fail(8) }
            }
        }
    }
    drop(window);
    libwoven::exit(0)
}

fn parse_u64(text: &[u8]) -> Option<u64> {
    if text.is_empty() {
        return None;
    }
    let mut value = 0u64;
    for digit in text {
        if !digit.is_ascii_digit() {
            return None;
        }
        value = value.checked_mul(10)?.checked_add(u64::from(digit - b'0'))?;
    }
    Some(value)
}

fn parse_u32(text: &[u8]) -> Option<u32> {
    let value = parse_u64(text)?;
    u32::try_from(value).ok()
}
