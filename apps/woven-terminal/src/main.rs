#![no_std]
#![no_main]

use core::panic::PanicInfo;

use libwoven::Args;
use wovenhat_calculator::evaluate;
use wovenhat_terminal::{
    parse, parse_shell, Command, ShellCommand, ShellLine, MAX_ARG, MAX_PIPE_COMMANDS,
};

mod ansi;
mod gui;
mod screen;

libwoven::entry!(main);

const MAX_LIST_ENTRIES: usize = 128;
const MAX_CAT_CHUNKS: usize = 16;

fn main(args: Args) -> ! {
    if args.get(1) == Some(b"--gui") {
        // check for --cwd and --cmd
        let mut cwd: Option<&[u8]> = None;
        let mut cmd: Option<&[u8]> = None;
        let mut i = 2usize;
        while i < 10 {
            if args.get(i) == Some(b"--cwd") { cwd = args.get(i + 1); i += 2; continue; }
            if args.get(i) == Some(b"--cmd") { cmd = args.get(i + 1); i += 2; continue; }
            i += 1;
        }
        if let Some(c) = cwd {
            if let Ok(p) = core::str::from_utf8(c) { let _ = libwoven::chdir(p); }
        }
        if let Some(c) = cmd {
            if let Ok(command) = core::str::from_utf8(c) {
                let _ = libwoven::print("WeaveLaunch command: ");
                let _ = libwoven::print(command);
                let _ = libwoven::print("\n");
            }
        }
        gui::run(args.get(2));
    }
    if args.get(1) == Some(b"--interactive") {
        interactive()
    }
    let command = match args.get(1) {
        Some(b"--help") | None => Command::Help,
        Some(argument) => parse(argument),
    };
    let status = run_with_jobs(command, &mut Jobs::new(), &mut console_output);
    libwoven::exit(status)
}

fn interactive() -> ! {
    let _ = libwoven::create_session();
    let _ = libwoven::set_process_group(None, None);
    if let Ok(group) = libwoven::process_group() {
        let _ = libwoven::set_foreground_process_group(group);
    }
    let mut jobs = Jobs::new();
    let _ = libwoven::print("WovenTerminal\n");
    let _ = libwoven::print("> ");
    let mut line = [0u8; 128];
    let mut length = 0usize;
    loop {
        let mut byte = [0u8; 1];
        match libwoven::read(libwoven::syscall::STDIN, &mut byte) {
            Ok(0) => libwoven::exit(0),
            Ok(_) if byte[0] == b'\n' || byte[0] == b'\r' => {
                let status = run_with_jobs(parse(&line[..length]), &mut jobs, &mut console_output);
                if status != 0 {
                    let _ = libwoven::print("status=");
                    let mut digits = [0u8; 20];
                    let text = libwoven::format_u64(status, &mut digits);
                    let _ = libwoven::write(libwoven::syscall::STDOUT, text);
                    let _ = libwoven::print("\n");
                }
                if parse(&line[..length]) == Command::Quit {
                    libwoven::exit(0);
                }
                length = 0;
                let _ = libwoven::print("> ");
            }
            Ok(_) if length < line.len() => {
                line[length] = byte[0];
                length += 1;
            }
            Ok(_) => {
                let _ = libwoven::print("WovenTerminal: command too long\n> ");
                length = 0;
            }
            Err(_) => libwoven::exit(2),
        }
    }
}

fn console_output(bytes: &[u8]) {
    let _ = libwoven::write_all(libwoven::syscall::STDOUT, bytes);
}



#[derive(Clone, Copy)]
struct Job {
    count: usize,
    pids: [libwoven::process::Id; MAX_PIPE_COMMANDS],
    group: u64,
    last_status: u64,
    reader: Option<u64>,
    input: Option<u64>,
}

pub(crate) struct Jobs {
    entries: [Option<Job>; 4],
    capture_foreground: bool,
    defer: bool,
    foreground: Option<usize>,
    sleep_until: Option<u64>,
}

impl Jobs {
    pub(crate) const fn new() -> Self {
        Self { entries: [None; 4], capture_foreground: false, defer: false, foreground: None, sleep_until: None }
    }

    pub(crate) const fn desktop() -> Self {
        Self { capture_foreground: true, ..Self::new() }
    }

    fn reap(&mut self) -> Option<u64> {
        let mut foreground_status = None;
        for (index, slot) in self.entries.iter_mut().enumerate() {
            let Some(job) = slot.as_mut() else { continue };
            for index in 0..job.count {
                let pid = job.pids[index];
                if pid.0 == 0 {
                    continue;
                }
                let status = match libwoven::wait(pid) {
                    Ok(status) => status,
                    Err(libwoven::Error::WouldBlock) => continue,
                    Err(_) => 126,
                };
                job.pids[index] = libwoven::process::Id(0);
                if index + 1 == job.count {
                    job.last_status = status;
                }
            }
            if job.reader.is_none() && job.pids[..job.count].iter().all(|pid| pid.0 == 0) {
                if let Some(input) = job.input.take() {
                    let _ = libwoven::close(input);
                }
                if self.foreground == Some(index) {
                    foreground_status = Some(job.last_status);
                }
                *slot = None;
            }
        }
        foreground_status
    }

    pub(crate) fn pending(&self) -> bool {
        self.sleep_until.is_some() || self.entries.iter().any(Option::is_some)
    }

    pub(crate) fn foreground_pending(&self) -> bool {
        self.foreground.is_some() || self.sleep_until.is_some()
    }

    pub(crate) fn shutdown(&mut self) {
        for job in self.entries.iter_mut().filter_map(Option::take) {
            if let Some(reader) = job.reader {
                let _ = libwoven::close(reader);
            }
            if let Some(input) = job.input {
                let _ = libwoven::close(input);
            }
            for pid in job.pids[..job.count].iter().filter(|pid| pid.0 != 0) {
                let _ = libwoven::kill(libwoven::process::SignalTarget::Process(*pid), 1);
            }
        }
        if self.foreground.take().is_some() {
            if let Ok(group) = libwoven::process_group() {
                let _ = libwoven::set_foreground_process_group(group);
            }
        }
    }

    pub(crate) fn send_input(&self, bytes: &[u8]) {
        let Some(input) = self.foreground.and_then(|slot| self.entries[slot])
            .and_then(|job| job.input)
        else {
            return;
        };
        if matches!(libwoven::pipe_write_state(input), Ok((free, false)) if free >= bytes.len()) {
            // FileWrite reports a closed pipe without raising SIGPIPE in the GUI.
            let _ = libwoven::write_file(input, bytes);
        }
    }

    pub(crate) fn interrupt(&mut self) {
        self.sleep_until = None;
        if let Some(job) = self.foreground.and_then(|slot| self.entries[slot]) {
            let _ = libwoven::kill(libwoven::process::SignalTarget::Group(job.group), 2);
        }
    }

    pub(crate) fn poll(&mut self, output: &mut impl FnMut(bool, &[u8])) -> Option<u64> {
        if self.sleep_until.is_some_and(|deadline| libwoven::ticks() >= deadline) {
            self.sleep_until = None;
        }
        for (index, job) in self.entries.iter_mut().enumerate() {
            let Some(job) = job else { continue };
            let Some(reader) = job.reader else { continue };
            match libwoven::pipe_read_state(reader) {
                Ok((0, false)) => {}
                Ok((available, _)) if available != 0 => {
                    let mut bytes = [0; 512];
                    let count = available.min(bytes.len());
                    if let Ok(count) = libwoven::read(reader, &mut bytes[..count]) {
                        output(self.foreground == Some(index), &bytes[..count]);
                    } else {
                        let _ = libwoven::close(reader);
                        job.reader = None;
                    }
                }
                _ => {
                    let _ = libwoven::close(reader);
                    job.reader = None;
                }
            }
        }
        let foreground_status = self.reap();
        if self.foreground.is_some_and(|slot| self.entries[slot].is_none()) {
            self.foreground = None;
            if let Ok(group) = libwoven::process_group() {
                let _ = libwoven::set_foreground_process_group(group);
            }
        }
        foreground_status
    }

    fn print(&mut self, output: &mut impl FnMut(&[u8])) {
        self.reap();
        for (index, entry) in self.entries.iter().enumerate() {
            if entry.is_some() {
                let mut digits = [0u8; 20];
                let text = libwoven::format_u64((index + 1) as u64, &mut digits);
                output(b"[");
                output(text);
                output(b"] running\n");
            }
        }
    }

    fn foreground(&mut self, number: usize, deferred: bool) -> u64 {
        self.reap();
        let Some(slot) = self.entries.get_mut(number.saturating_sub(1)) else {
            return 2;
        };
        let Some(job) = *slot else { return 2 };
        if !deferred && job.reader.is_some() {
            return 2;
        }
        let _ = libwoven::set_foreground_process_group(job.group);
        if deferred {
            self.foreground = Some(number - 1);
            return 0;
        }
        let mut status = job.last_status;
        for (index, pid) in job.pids.iter().take(job.count).enumerate() {
            if pid.0 == 0 {
                continue;
            }
            let exit_status = loop {
                match libwoven::wait(*pid) {
                    Ok(value) => break value,
                    Err(libwoven::Error::WouldBlock) => {
                        let _ = libwoven::sleep(1);
                    }
                    Err(_) => break 126,
                }
            };
            if index + 1 == job.count {
                status = exit_status;
            }
        }
        *slot = None;
        if let Ok(group) = libwoven::process_group() {
            let _ = libwoven::set_foreground_process_group(group);
        }
        status
    }
}

pub(crate) fn run_with_jobs(command: Command<'_>, jobs: &mut Jobs, output: &mut impl FnMut(&[u8])) -> u64 {
    if let Command::If(input) = command {
        let Some(parts) = wovenhat_terminal::conditional(input) else {
            output(b"Usage: if CONDITION then COMMAND [else COMMAND]\n");
            return 2;
        };
        let condition = parse(parts.condition);
        let yes = parse(parts.body);
        let no = parts.fallback.map(parse);
        if [Some(condition), Some(yes), no].into_iter().flatten().any(|part| {
            matches!(part, Command::If(_) | Command::Quit | Command::Invalid)
        }) {
            output(b"WovenTerminal: invalid conditional command\n");
            return 2;
        }
        return if run_simple(condition, jobs, output) == 0 {
            run_simple(yes, jobs, output)
        } else {
            no.map_or(0, |command| run_simple(command, jobs, output))
        };
    }
    jobs.defer = jobs.capture_foreground;
    run_simple(command, jobs, output)
}

fn run_simple(command: Command<'_>, jobs: &mut Jobs, output: &mut impl FnMut(&[u8])) -> u64 {
    let deferred = core::mem::take(&mut jobs.defer);
    match command {
        Command::Help => {
            output(b"WovenTerminal: quoting, $ENV, |, <, >, >>, 2>, and trailing & are supported; jobs are bounded.\n");
            0
        }
        Command::Quit => 0,
        Command::Calc(expression) => match evaluate(expression) {
            Ok(value) => {
                let mut digits = [0u8; 24];
                let text = format_signed(value, &mut digits);
                output(text.as_bytes());
                output(b"\n");
                0
            }
            Err(_) => {
                output(b"WovenTerminal: invalid calculation\n");
                2
            }
        },
        Command::Pwd => {
            let mut buffer = [0u8; 512];
            match libwoven::getcwd(&mut buffer) {
                Ok(length) => {
                    output(&buffer[..length]);
                    output(b"\n");
                    0
                }
                Err(_) => 2,
            }
        }
        Command::Cd(path) => match core::str::from_utf8(path) {
            Ok(path) if libwoven::chdir(path).is_ok() => 0,
            _ => 2,
        },
        Command::Export(assignment) => {
            let Some(split) = assignment.iter().position(|byte| *byte == b'=') else {
                return 2;
            };
            match libwoven::env_set(&assignment[..split], &assignment[split + 1..]) {
                Ok(()) => 0,
                Err(_) => 2,
            }
        }
        Command::Let(assignment) => {
            let Some(split) = assignment.iter().position(|byte| *byte == b'=') else {
                return 2;
            };
            match libwoven::env_set(&assignment[..split], &assignment[split + 1..]) {
                Ok(()) => 0,
                Err(_) => 2,
            }
        }
        Command::If(_) => 2,
        Command::External(command) => {
            // function call?
            let first_word_end = command.iter().position(|&b| b == b' ' || b == b'\t').unwrap_or(command.len());
            let first_word = &command[..first_word_end];
            let mut func_key = [0u8; 64];
            let mut fkl = 0;
            for &b in b"FUNC_" { if fkl < func_key.len() { func_key[fkl] = b; fkl += 1; } }
            for &b in first_word { if fkl < func_key.len() { func_key[fkl] = b; fkl += 1; } }
            let mut func_body = [0u8; 256];
            if let Ok(fbl) = libwoven::env_get(&func_key[..fkl], &mut func_body) {
                if fbl > 0 {
                    // set positional params
                    let args_part = if first_word_end < command.len() { trim_bytes(&command[first_word_end..]) } else { &[][..] };
                    // simple split
                    let mut start = 0usize;
                    // We'll just set $1.. by splitting args_part on whitespace
                    // collect into temp
                    let mut toks: [[u8; 64]; 8] = [[0; 64]; 8];
                    let mut toklens = [0usize; 8];
                    let mut ti = 0;
                    let mut j = 0;
                    while j <= args_part.len() {
                        if j == args_part.len() || args_part[j].is_ascii_whitespace() {
                            if j > start && ti < 8 {
                                    let l = (j - start).min(64);
                                    toks[ti][..l].copy_from_slice(&args_part[start..start + l]);
                                    toklens[ti] = l;
                                    ti += 1;
                            }
                            start = j + 1;
                        }
                        j += 1;
                    }
                    for k in 0..ti {
                        let key = if k == 0 { b"1".as_slice() } else if k == 1 { b"2" } else if k == 2 { b"3" } else if k == 3 { b"4" } else { b"5" };
                        let _ = libwoven::env_set(key, &toks[k][..toklens[k]]);
                    }
                    let body = core::str::from_utf8(&func_body[..fbl]).unwrap_or("");
                    let c = parse(body.as_bytes());
                    return run_simple(c, jobs, output);
                }
            }
            if command == b"jobs" {
                jobs.print(output);
                0
            } else if command.starts_with(b"fg %") {
                let Some(number) = core::str::from_utf8(&command[4..]).ok()
                    .and_then(|value| value.parse::<usize>().ok())
                    .filter(|number| *number != 0)
                else {
                    output(b"Usage: fg %JOB\n");
                    return 2;
                };
                jobs.foreground(number, deferred)
            } else if command == b"true" {
                0
            } else if command == b"false" {
                1
            } else if command.starts_with(b"echo ") || command == b"echo" {
                if parse_shell(command).is_ok_and(|line| {
                    let first = &line.commands[0];
                    line.background || line.count > 1 || first.input.is_some()
                        || first.output.is_some() || first.error.is_some()
                }) {
                    return execute_shell(command, jobs, output, deferred);
                }
                let text = if command.len() > 5 { &command[5..] } else { b"" };
                output(text);
                output(b"\n");
                0
            } else if command.starts_with(b"seq ") {
                let arg = core::str::from_utf8(&command[4..]).unwrap_or("").trim();
                if let Ok(n) = arg.parse::<usize>() {
                    for i in 1..=n {
                        let mut buf = [0u8; 12];
                        let s = format_usize(i, &mut buf);
                        output(s.as_bytes());
                        output(b"\n");
                    }
                    0
                } else { output(b"Usage: seq N\n"); 2 }
            } else if command.starts_with(b"sleep ") {
                let arg = core::str::from_utf8(&command[6..]).unwrap_or("").trim();
                match arg.parse::<u64>() {
                    Ok(0) => 0,
                    Ok(ticks) if deferred => {
                        jobs.sleep_until = Some(libwoven::ticks().saturating_add(ticks));
                        0
                    }
                    Ok(ticks) if libwoven::sleep(ticks).is_ok() => 0,
                    _ => 2,
                }
            } else if command.starts_with(b"basename ") {
                let p = core::str::from_utf8(&command[9..]).unwrap_or("").trim();
                let name = p.rsplit('/').next().unwrap_or(p);
                output(name.as_bytes()); output(b"\n"); 0
            } else if command.starts_with(b"dirname ") {
                let p = core::str::from_utf8(&command[8..]).unwrap_or("").trim();
                let d = if let Some(pos) = p.rfind('/') { if pos == 0 { "/" } else { &p[..pos] } } else { "." };
                output(d.as_bytes()); output(b"\n"); 0
            } else if command.starts_with(b"read ") {
                let var = core::str::from_utf8(&command[5..]).unwrap_or("").trim();
                if var.is_empty() { output(b"Usage: read VAR\n"); return 2; }
                let mut buf = [0u8; 128];
                let mut len = 0usize;
                loop {
                    let mut byte = [0u8; 1];
                    match libwoven::read(libwoven::syscall::STDIN, &mut byte) {
                        Ok(0) | Err(_) => break,
                        Ok(_) if byte[0] == b'\n' || byte[0] == b'\r' => break,
                        Ok(_) if len < buf.len() => { buf[len] = byte[0]; len += 1; }
                        _ => break,
                    }
                }
                let _ = libwoven::env_set(var.as_bytes(), &buf[..len]);
                0
            } else if command.starts_with(b"source ") || command.starts_with(b". ") {
                let path = if command.starts_with(b"source ") { &command[7..] } else { &command[2..] };
                let path = core::str::from_utf8(path).unwrap_or("").trim();
                let Ok(desc) = libwoven::open_access(path, ACCESS_READ) else { output(b"WovenTerminal: cannot open file\n"); return 2; };
                let mut buf = [0u8; 512];
                let mut file_buf = [0u8; 4096];
                let mut total = 0usize;
                loop {
                    match libwoven::read(desc, &mut buf) {
                        Ok(0) => break,
                        Ok(n) if total + n <= file_buf.len() => { file_buf[total..total+n].copy_from_slice(&buf[..n]); total += n; }
                        _ => break,
                    }
                }
                let _ = libwoven::close(desc);
                // execute each line
                let mut start = 0usize;
                for i in 0..=total {
                    if i == total || file_buf[i] == b'\n' {
                        let line = &file_buf[start..i];
                        let trimmed = trim_bytes(line);
                        if !trimmed.is_empty() {
                            let c = parse(trimmed);
                            let _ = run_simple(c, jobs, output);
                        }
                        start = i + 1;
                    }
                }
                0
            } else if command.starts_with(b"test ") || command.starts_with(b"[ ") {
                // basic test: test -f path, test -d path, test STR1 = STR2, test N -eq N
                let args = if command.starts_with(b"[ ") {
                    let c = command.strip_suffix(b" ]").unwrap_or(command);
                    &c[2..]
                } else { &command[5..] };
                let s = core::str::from_utf8(args).unwrap_or("");
                let parts: [&str; 4] = ["";4];
                let _ = parts;
                // simple implementations
                if let Some(path) = s.strip_prefix("-f ") {
                    let p = path.trim();
                    match libwoven::stat(p) { Ok((false, _, _)) => 0, _ => 1 }
                } else if let Some(path) = s.strip_prefix("-d ") {
                    let p = path.trim();
                    match libwoven::stat(p) { Ok((true, _, _)) => 0, _ => 1 }
                } else if let Some(path) = s.strip_prefix("-e ") {
                    let p = path.trim();
                    match libwoven::stat(p) { Ok(_) => 0, _ => 1 }
                } else if s.contains(" = ") {
                    let mut it = s.splitn(2, " = ");
                    let a = it.next().unwrap_or("").trim();
                    let b = it.next().unwrap_or("").trim();
                    if a == b { 0 } else { 1 }
                } else if s.contains(" != ") {
                    let mut it = s.splitn(2, " != ");
                    let a = it.next().unwrap_or("").trim();
                    let b = it.next().unwrap_or("").trim();
                    if a != b { 0 } else { 1 }
                } else { 2 }
            } else if command.starts_with(b"uname") {
                output(b"WovenHat OS\n"); 0
            } else if command.starts_with(b"whoami") {
                output(b"user\n"); 0
            } else if command.starts_with(b"hostname") {
                output(b"wovenhat\n"); 0
            } else if command.starts_with(b"for ") {
                // for VAR in a b c; do BODY; done
                run_for_loop(command, jobs, output)
            } else if command.starts_with(b"while ") {
                run_while_loop(command, jobs, output)
            } else if command.starts_with(b"case ") {
                run_case(command, jobs, output)
            } else if find_subslice(command, b"() {").is_some() {
                if let Some(paren) = command.iter().position(|&b| b == b'(') {
                    let name = core::str::from_utf8(&command[..paren]).unwrap_or("").trim();
                    if let Some(brace) = command.iter().position(|&b| b == b'{') {
                        let body = trim_bytes(&command[brace + 1..]);
                        let body = body.strip_suffix(b"}").unwrap_or(body);
                        let body = trim_bytes(body);
                        let mut key = [0u8; 64];
                        let mut kl = 0;
                        for &b in b"FUNC_" { if kl < key.len() { key[kl] = b; kl += 1; } }
                        for &b in name.as_bytes() { if kl < key.len() { key[kl] = b; kl += 1; } }
                        let _ = libwoven::env_set(&key[..kl], body);
                    }
                }
                0
            } else if command.starts_with(b"function ") {
                run_function_def(command, output)
            } else if command.starts_with(b"unset ") {
                let var = core::str::from_utf8(&command[6..]).unwrap_or("").trim();
                let _ = libwoven::env_set(var.as_bytes(), b"");
                0
            } else if command.starts_with(b"export ") && find_subslice(command, b"=").is_some() {
                // already handled by Export command; but External path
                execute_shell(command, jobs, output, deferred)
            } else if matches!(command, b"break" | b"continue" | b"return" | b"shift")
                || command.starts_with(b"shift ") || command.starts_with(b"alias ")
            {
                output(b"WovenTerminal: unsupported shell control command\n");
                2
            } else if command == b"history" {
                output(b"(history not persisted)\n"); 0
            } else if command == b"clear" {
                output(b"\x1b[2J\x1b[H"); 0
            } else if command.starts_with(b"printf ") {
                let text = &command[7..];
                output(text); 0
            } else {
                execute_shell(command, jobs, output, deferred)
            }
        }
        Command::List(path) => list(path, output),
        Command::Cat(path) => cat(path, output),
        Command::Invalid => {
            output(b"WovenTerminal: invalid command\n");
            2
        }
    }
}

const ACCESS_READ: u64 = 1;
const ACCESS_WRITE_CREATE: u64 = 2 | 4;

fn expand_word(raw: &[u8], output: &mut [u8; MAX_ARG]) -> Result<usize, u64> {
    let mut length = 0usize;
    let mut quote = 0u8;
    let mut index = 0usize;
    while index < raw.len() {
        let byte = raw[index];
        if byte == b'\\' && quote != b'\'' {
            index += 1;
            if index >= raw.len() || length >= MAX_ARG {
                return Err(2);
            }
            output[length] = raw[index];
            length += 1;
        } else if (byte == b'\'' || byte == b'"') && (quote == 0 || quote == byte) {
            quote = if quote == 0 { byte } else { 0 };
        } else if byte == b'$' && quote != b'\'' {
            let start = index + 1;
            if raw.get(start) == Some(&b'(') && raw.get(start + 1) == Some(&b'(') {
                // arithmetic expansion $((...))
                let mut end = start + 2;
                while end + 1 < raw.len() && !(raw[end] == b')' && raw[end + 1] == b')') { end += 1; }
                if end + 1 >= raw.len() { return Err(2); }
                let expr = &raw[start + 2..end];
                let mut val_buf = [0u8; 64];
                let vlen = eval_arith(expr, &mut val_buf);
                if length + vlen > MAX_ARG { return Err(2); }
                output[length..length + vlen].copy_from_slice(&val_buf[..vlen]);
                length += vlen;
                index = end + 1;
            } else if raw.get(start) == Some(&b'(') {
                // command substitution $(...)
                // find matching close paren
                let mut depth = 1;
                let mut j = start + 1;
                while j < raw.len() && depth > 0 {
                    if raw[j] == b'(' { depth += 1; }
                    else if raw[j] == b')' { depth -= 1; }
                    j += 1;
                }
                if depth != 0 { return Err(2); }
                let inner = &raw[start + 1..j - 1];
                let inner = trim_bytes(inner);
                let mut cap_buf = [0u8; 256];
                let n = capture_command(inner, &mut cap_buf);
                let mut end_n = n;
                while end_n > 0 && (cap_buf[end_n - 1] == b'\n' || cap_buf[end_n - 1] == b'\r') { end_n -= 1; }
                if length + end_n > MAX_ARG { return Err(2); }
                output[length..length + end_n].copy_from_slice(&cap_buf[..end_n]);
                length += end_n;
                index = j - 1;
            } else if raw.get(start) == Some(&b'{') {
                let mut end = start + 1;
                while end < raw.len() && raw[end] != b'}' { end += 1; }
                if end >= raw.len() { return Err(2); }
                let key = &raw[start + 1..end];
                let close = end;
                let mut value = [0u8; 96];
                let value_len = libwoven::env_get(key, &mut value).map_err(|_| 1_u64)?;
                if length + value_len > MAX_ARG { return Err(2); }
                output[length..length + value_len].copy_from_slice(&value[..value_len]);
                length += value_len;
                index = close;
            } else {
                let mut end = start;
                while end < raw.len() && (raw[end].is_ascii_alphanumeric() || raw[end] == b'_') { end += 1; }
                if end == start {
                    if length >= MAX_ARG { return Err(2); }
                    output[length] = b'$';
                    length += 1;
                } else {
                    let mut value = [0u8; 96];
                    let value_len = libwoven::env_get(&raw[start..end], &mut value).unwrap_or(0);
                    if length + value_len > MAX_ARG { return Err(2); }
                    output[length..length + value_len].copy_from_slice(&value[..value_len]);
                    length += value_len;
                    index = end - 1;
                }
            }
        } else {
            if length >= MAX_ARG {
                return Err(2);
            }
            output[length] = byte;
            length += 1;
        }
        index += 1;
    }
    if quote != 0 {
        return Err(2);
    }
    Ok(length)
}

fn expand_line(mut line: ShellLine) -> Result<ShellLine, u64> {
    for command in &mut line.commands[..line.count] {
        for index in 0..command.argc {
            let raw = command.args[index];
            let raw = &raw[..command.lengths[index]];
            let mut expanded = [0u8; MAX_ARG];
            let length = expand_word(raw, &mut expanded)?;
            command.args[index] = expanded;
            command.lengths[index] = length;
        }
    }
    Ok(line)
}

fn command_text(command: &ShellCommand, output: &mut [u8; 256]) -> Option<usize> {
    let mut length = 0usize;
    for index in 0..command.argc {
        if Some(index) == command.input
            || Some(index) == command.output
            || Some(index) == command.error
        {
            continue;
        }
        if length != 0 {
            if length >= output.len() {
                return None;
            }
            output[length] = b' ';
            length += 1;
        }
        let word = &command.args[index][..command.lengths[index]];
        if length + word.len() > output.len() {
            return None;
        }
        output[length..length + word.len()].copy_from_slice(word);
        length += word.len();
    }
    (length != 0).then_some(length)
}

fn redirect(
    command: &ShellCommand,
    index: Option<usize>,
    fd: u64,
    append: bool,
) -> Result<(), u64> {
    let Some(index) = index else {
        return Ok(());
    };
    let path =
        core::str::from_utf8(&command.args[index][..command.lengths[index]]).map_err(|_| 2_u64)?;
    let access = if fd == libwoven::syscall::STDIN {
        ACCESS_READ
    } else if append {
        ACCESS_READ | ACCESS_WRITE_CREATE
    } else {
        ACCESS_WRITE_CREATE | libwoven::OPEN_TRUNCATE
    };
    let descriptor = libwoven::open_access(path, access).map_err(|_| 1_u64)?;
    if append {
        let mut discard = [0u8; 256];
        while matches!(libwoven::read(descriptor, &mut discard), Ok(length) if length != 0) {}
    }
    if descriptor == fd {
        return Ok(());
    }
    let result = libwoven::dup2(descriptor, fd).map_err(|_| 1_u64);
    let _ = libwoven::close(descriptor);
    result
}

fn close_pipes(pipes: &[[u64; 2]]) {
    for &descriptor in pipes.iter().flatten().filter(|fd| **fd != u64::MAX) {
        let _ = libwoven::close(descriptor);
    }
}

fn execute_shell(input: &[u8], jobs: &mut Jobs, output: &mut impl FnMut(&[u8]), deferred: bool) -> u64 {
    let Ok(parsed) = parse_shell(input) else {
        output(b"WovenTerminal: invalid shell syntax or expansion\n");
        return 2;
    };
    let Ok(line) = expand_line(parsed) else {
        output(b"WovenTerminal: invalid shell syntax or expansion\n");
        return 2;
    };
    jobs.reap();
    if (line.background || deferred) && jobs.entries.iter().all(Option::is_some) {
        output(b"WovenTerminal: job table full\n");
        return 1;
    }
    let mut pipes = [[u64::MAX; 2]; MAX_PIPE_COMMANDS - 1];
    for pipe in pipes.iter_mut().take(line.count.saturating_sub(1)) {
        *pipe = match libwoven::pipe() {
            Ok(value) => [value.0, value.1],
            Err(_) => {
                close_pipes(&pipes);
                output(b"WovenTerminal: cannot allocate pipeline\n");
                return 1;
            }
        };
    }
    let capture = if jobs.capture_foreground && (deferred || !line.background) {
        match libwoven::pipe() {
            Ok(pair) => Some(pair),
            Err(_) => {
                close_pipes(&pipes);
                output(b"WovenTerminal: cannot allocate output pipe\n");
                return 1;
            }
        }
    } else {
        None
    };
    let input_pipe = if deferred && !line.background {
        match libwoven::pipe() {
            Ok(pair) => Some(pair),
            Err(_) => {
                close_pipes(&pipes);
                if let Some((reader, writer)) = capture {
                    close_pipes(&[[reader, writer]]);
                }
                output(b"WovenTerminal: cannot allocate input pipe\n");
                return 1;
            }
        }
    } else {
        None
    };
    let mut children = [libwoven::process::Id(0); MAX_PIPE_COMMANDS];
    let mut child_count = 0usize;
    let mut group = 0u64;
    for stage in 0..line.count {
        let forked = match libwoven::fork() {
            Ok(pid) => pid,
            Err(_) => {
                close_pipes(&pipes);
                if let Some((reader, writer)) = capture {
                    close_pipes(&[[reader, writer]]);
                }
                if let Some((reader, writer)) = input_pipe {
                    close_pipes(&[[reader, writer]]);
                }
                for pid in &children[..child_count] {
                    let _ = libwoven::kill(libwoven::process::SignalTarget::Process(*pid), 9);
                }
                for pid in &children[..child_count] {
                    while matches!(libwoven::wait(*pid), Err(libwoven::Error::WouldBlock)) {
                        let _ = libwoven::sleep(1);
                    }
                }
                output(b"WovenTerminal: cannot launch pipeline stage\n");
                return 1;
            }
        };
        if forked.0 == 0 {
            let _ = if group == 0 {
                libwoven::set_process_group(None, None)
            } else {
                libwoven::set_process_group(None, Some(group))
            };
            if (stage > 0 && libwoven::dup2(pipes[stage - 1][0], libwoven::syscall::STDIN).is_err())
                || (stage + 1 < line.count
                    && libwoven::dup2(pipes[stage][1], libwoven::syscall::STDOUT).is_err())
            {
                libwoven::exit(1);
            }
            if let Some((reader, writer)) = input_pipe {
                if stage == 0 && libwoven::dup2(reader, libwoven::syscall::STDIN).is_err() {
                    libwoven::exit(1);
                }
                close_pipes(&[[reader, writer]]);
            }
            if let Some((reader, writer)) = capture {
                if libwoven::dup2(writer, libwoven::syscall::STDERR).is_err()
                    || (stage + 1 == line.count
                        && libwoven::dup2(writer, libwoven::syscall::STDOUT).is_err())
                {
                    libwoven::exit(1);
                }
                close_pipes(&[[reader, writer]]);
            }
            close_pipes(&pipes);
            let command = &line.commands[stage];
            if redirect(command, command.input, libwoven::syscall::STDIN, false).is_err()
                || redirect(
                    command,
                    command.output,
                    libwoven::syscall::STDOUT,
                    command.output_append,
                )
                .is_err()
                || redirect(
                    command,
                    command.error,
                    libwoven::syscall::STDERR,
                    command.error_append,
                )
                .is_err()
            {
                libwoven::exit(1);
            }
            let mut text = [0u8; 256];
            let Some(length) = command_text(command, &mut text) else {
                libwoven::exit(2);
            };
            let command = core::str::from_utf8(&text[..length]).unwrap_or("");
            if command == "echo" || command.starts_with("echo ") {
                let text = command.strip_prefix("echo ").unwrap_or("");
                let result = libwoven::print(text).and_then(|_| libwoven::print("\n"));
                libwoven::exit(if result.is_ok() { 0 } else { 1 });
            }
            if libwoven::exec(command).is_err() {
                let _ = libwoven::eprint("WovenTerminal: cannot execute command\n");
            }
            libwoven::exit(127);
        }
        if group == 0 {
            group = forked.0;
        }
        let _ = libwoven::set_process_group(Some(forked), Some(group));
        children[child_count] = forked;
        child_count += 1;
    }
    close_pipes(&pipes);
    if line.background || deferred {
        let reader = capture.map(|(reader, writer)| {
            let _ = libwoven::close(writer);
            reader
        });
        let input = input_pipe.map(|(reader, writer)| {
            let _ = libwoven::close(reader);
            writer
        });
        let job = Job {
            count: child_count,
            pids: children,
            group,
            last_status: 0,
            reader,
            input,
        };
        let slot = jobs.entries.iter().position(Option::is_none)
            .expect("job capacity checked before launch");
        jobs.entries[slot] = Some(job);
        if line.background {
            output(b"[background] started\n");
        } else {
            let _ = libwoven::set_foreground_process_group(group);
            jobs.foreground = Some(slot);
        }
        return 0;
    }
    let _ = libwoven::set_foreground_process_group(group);
    if let Some((reader, writer)) = capture {
        let _ = libwoven::close(writer);
        let mut buffer = [0u8; 512];
        loop {
            match libwoven::read(reader, &mut buffer) {
                Ok(0) => break,
                Ok(length) => output(&buffer[..length]),
                Err(_) => break,
            }
        }
        let _ = libwoven::close(reader);
    }
    let mut status = 0;
    for child in children.iter().take(child_count) {
        loop {
            match libwoven::wait(*child) {
                Ok(value) => {
                    status = value;
                    break;
                }
                Err(libwoven::Error::WouldBlock) => {
                        let _ = libwoven::sleep(1);
                    }
                Err(_) => {
                    status = 126;
                    break;
                }
            }
        }
    }
    if let Ok(shell_group) = libwoven::process_group() {
        let _ = libwoven::set_foreground_process_group(shell_group);
    }
    status
}

fn list(path: &[u8], output: &mut impl FnMut(&[u8])) -> u64 {
    let Ok(path) = core::str::from_utf8(path) else {
        return 2;
    };
    let mut name = [0u8; libwoven::MAX_NAME];
    let mut index = 0;
    while index < MAX_LIST_ENTRIES {
        match libwoven::read_dir(path, index, &mut name) {
            Ok((length, directory)) => {
                output(&name[..length]);
                output(if directory { b"/\n" } else { b"\n" });
                index += 1;
            }
            // The current ABI uses one failure sentinel for both an absent
            // directory and end-of-directory; a bounded listing treats it as
            // completion after the entries already returned.
            Err(_) => return 0,
        }
    }
    0
}

fn cat(path: &[u8], output: &mut impl FnMut(&[u8])) -> u64 {
    let Ok(path) = core::str::from_utf8(path) else {
        return 2;
    };
    let Ok(descriptor) = libwoven::open_access(path, ACCESS_READ) else {
        output(b"WovenTerminal: cannot open file\n");
        return 2;
    };
    let mut buffer = [0u8; 512];
    let mut result = 0;
    for _ in 0..MAX_CAT_CHUNKS {
        match libwoven::read(descriptor, &mut buffer) {
            Ok(0) => break,
            Ok(length) => {
                output(&buffer[..length]);
                if length < buffer.len() {
                    break;
                }
            }
            Err(_) => {
                result = 2;
                break;
            }
        }
    }
    let _ = libwoven::close(descriptor);
    result
}

fn format_signed(value: i64, output: &mut [u8; 24]) -> &str {
    let negative = value < 0;
    let mut number = value.unsigned_abs();
    let mut position = output.len();
    if number == 0 {
        position -= 1;
        output[position] = b'0';
    } else {
        while number != 0 {
            position -= 1;
            output[position] = b'0' + (number % 10) as u8;
            number /= 10;
        }
    }
    if negative {
        position -= 1;
        output[position] = b'-';
    }
    core::str::from_utf8(&output[position..]).unwrap_or("?")
}

fn format_usize(value: usize, output: &mut [u8]) -> &str {
    let mut number = value;
    let mut position = output.len();
    if number == 0 {
        position -= 1;
        output[position] = b'0';
    } else {
        while number != 0 {
            position -= 1;
            output[position] = b'0' + (number % 10) as u8;
            number /= 10;
        }
    }
    core::str::from_utf8(&output[position..]).unwrap_or("?")
}

fn trim_bytes(input: &[u8]) -> &[u8] {
    let mut start = 0;
    let mut end = input.len();
    while start < end && input[start].is_ascii_whitespace() { start += 1; }
    while end > start && input[end - 1].is_ascii_whitespace() { end -= 1; }
    &input[start..end]
}

fn run_for_loop(command: &[u8], jobs: &mut Jobs, output: &mut impl FnMut(&[u8])) -> u64 {
    // for VAR in WORDS; do BODY; done
    let rest = &command[4..]; // after "for "
    // find " in "
    let Some(in_pos) = find_subslice(rest, b" in ") else { output(b"Usage: for VAR in WORDS; do BODY; done\n"); return 2; };
    let var = core::str::from_utf8(trim_bytes(&rest[..in_pos])).unwrap_or("");
    let after_in = &rest[in_pos + 4..];
    // find "; do " or " do "
    let do_marker = if let Some(p) = find_subslice(after_in, b"; do ") { (p, 5usize) }
        else if let Some(p) = find_subslice(after_in, b" do ") { (p, 4usize) }
        else { output(b"Usage: for VAR in WORDS; do BODY; done\n"); return 2; };
    let words_str = core::str::from_utf8(trim_bytes(&after_in[..do_marker.0])).unwrap_or("");
    let body_and_done = &after_in[do_marker.0 + do_marker.1..];
    // find "done" at end
    let body = if let Some(p) = find_subslice(body_and_done, b"; done") {
        trim_bytes(&body_and_done[..p])
    } else if let Some(p) = find_subslice(body_and_done, b" done") {
        trim_bytes(&body_and_done[..p])
    } else {
        trim_bytes(body_and_done)
    };
    // split words
    let mut words: [[u8; 64]; 16] = [[0; 64]; 16];
    let mut word_lens = [0usize; 16];
    let mut wcount = 0usize;
    for w in words_str.split_whitespace() {
        if wcount < 16 {
            let l = w.len().min(64);
            words[wcount][..l].copy_from_slice(&w.as_bytes()[..l]);
            word_lens[wcount] = l;
            wcount += 1;
        }
    }
    let mut status = 0;
    for i in 0..wcount {
        let val = core::str::from_utf8(&words[i][..word_lens[i]]).unwrap_or("");
        let _ = libwoven::env_set(var.as_bytes(), val.as_bytes());
        let c = parse(body);
        status = run_simple(c, jobs, output);
    }
    status
}

fn run_while_loop(command: &[u8], jobs: &mut Jobs, output: &mut impl FnMut(&[u8])) -> u64 {
    // while COND; do BODY; done
    let rest = &command[6..];
    let do_marker = if let Some(p) = find_subslice(rest, b"; do ") { (p, 5usize) }
        else if let Some(p) = find_subslice(rest, b" do ") { (p, 4usize) }
        else { output(b"Usage: while COND; do BODY; done\n"); return 2; };
    let cond = trim_bytes(&rest[..do_marker.0]);
    let body_and_done = &rest[do_marker.0 + do_marker.1..];
    let body = if let Some(p) = find_subslice(body_and_done, b"; done") {
        trim_bytes(&body_and_done[..p])
    } else if let Some(p) = find_subslice(body_and_done, b" done") {
        trim_bytes(&body_and_done[..p])
    } else { trim_bytes(body_and_done) };
    let mut status = 0;
    let mut iters = 0;
    while iters < 1000 {
        let c = parse(cond);
        if run_simple(c, jobs, output) != 0 { break; }
        let c = parse(body);
        status = run_simple(c, jobs, output);
        iters += 1;
    }
    status
}

fn capture_command(cmd: &[u8], out: &mut [u8]) -> usize {
    // returns number of bytes captured
    let pipe = match libwoven::pipe() { Ok(p) => p, Err(_) => return 0 };
    let (reader, writer) = (pipe.0, pipe.1);
    let forked = match libwoven::fork() { Ok(p) => p, Err(_) => { let _ = libwoven::close(reader); let _ = libwoven::close(writer); return 0; } };
    if forked.0 == 0 {
        // child
        let _ = libwoven::dup2(writer, libwoven::syscall::STDOUT);
        let _ = libwoven::close(reader);
        let _ = libwoven::close(writer);
        let mut text = [0u8; 256];
        let tlen = cmd.len().min(text.len());
        text[..tlen].copy_from_slice(&cmd[..tlen]);
        // null-terminate not needed; exec takes length
        let _ = libwoven::exec(core::str::from_utf8(&text[..tlen]).unwrap_or(""));
        libwoven::exit(127);
    }
    // parent
    let _ = libwoven::close(writer);
    let mut total = 0usize;
    let mut buf = [0u8; 128];
    loop {
        match libwoven::read(reader, &mut buf) {
            Ok(0) => break,
            Ok(n) if total + n <= out.len() => { out[total..total + n].copy_from_slice(&buf[..n]); total += n; }
            Ok(_) => break,
            Err(_) => break,
        }
    }
    let _ = libwoven::close(reader);
    while matches!(libwoven::wait(forked), Err(libwoven::Error::WouldBlock)) {
        let _ = libwoven::sleep(1);
    }
    total
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() { return Some(0); }
    if haystack.len() < needle.len() { return None; }
    for i in 0..=haystack.len() - needle.len() {
        if &haystack[i..i + needle.len()] == needle { return Some(i); }
    }
    None
}

fn eval_arith(expr: &[u8], out: &mut [u8]) -> usize {
    // simple: substitute $VAR and ${VAR}, then evaluate + - * / % with left-to-right? do basic recursive descent
    // First build a string with variables substituted
    let mut buf = [0u8; 64];
    let mut blen = 0usize;
    let mut i = 0;
    while i < expr.len() {
        if expr[i] == b'$' {
            // ${VAR} or $VAR
            if i + 1 < expr.len() && expr[i+1] == b'{' {
                let mut j = i + 2;
                while j < expr.len() && expr[j] != b'}' { j += 1; }
                let key = &expr[i+2..j];
                let mut v = [0u8; 96];
                let vl = libwoven::env_get(key, &mut v).unwrap_or(0);
                for &byte in &v[..vl] { if blen < buf.len() { buf[blen] = byte; blen += 1; } }
                i = if j < expr.len() { j + 1 } else { expr.len() };
            } else {
                let mut j = i + 1;
                while j < expr.len() && (expr[j].is_ascii_alphanumeric() || expr[j] == b'_') { j += 1; }
                if j == i + 1 {
                    if blen < buf.len() { buf[blen] = b'$'; blen += 1; }
                    i += 1;
                } else {
                    let mut v = [0u8; 96];
                    let vl = libwoven::env_get(&expr[i+1..j], &mut v).unwrap_or(0);
                    for &byte in &v[..vl] { if blen < buf.len() { buf[blen] = byte; blen += 1; } }
                    i = j;
                }
            }
        } else {
            if blen < buf.len() { buf[blen] = expr[i]; blen += 1; }
            i += 1;
        }
    }
    // evaluate arithmetic on buf[..blen] (only digits, +,-,*,/,%, spaces, parens basic)
    let mut idx = 0;
    let (result, _) = parse_expr(&buf[..blen], &mut idx);
    // format result
    let n = result;
    let mut pos = out.len();
    if n < 0 {
        // handle negative
        let mut tmp = [0u8; 64];
        let mut p = tmp.len();
        let mut m = (-n) as usize;
        if m == 0 { p -= 1; tmp[p] = b'0'; }
        else { while m != 0 { p -= 1; tmp[p] = b'0' + (m % 10) as u8; m /= 10; } }
        p -= 1; tmp[p] = b'-';
        let l = tmp.len() - p;
        if l <= out.len() { out[..l].copy_from_slice(&tmp[p..]); return l; }
        return 0;
    }
    if n == 0 { pos -= 1; out[pos] = b'0'; }
    else { let mut m = n as usize; while m != 0 { pos -= 1; out[pos] = b'0' + (m % 10) as u8; m /= 10; } }
    let l = out.len() - pos;
    if pos > 0 { out.copy_within(pos..out.len(), 0); }
    l
}

fn parse_expr(input: &[u8], idx: &mut usize) -> (i64, bool) {
    // term ((+|-) term)*
    let (mut val, ok) = parse_term(input, idx);
    if !ok { return (0, false); }
    while *idx < input.len() {
        let c = input[*idx];
        if c == b'+' { *idx += 1; let (v, o) = parse_term(input, idx); if !o { return (0,false); } val += v; }
        else if c == b'-' { *idx += 1; let (v, o) = parse_term(input, idx); if !o { return (0,false); } val -= v; }
        else { break; }
    }
    (val, true)
}

fn parse_term(input: &[u8], idx: &mut usize) -> (i64, bool) {
    let (mut val, ok) = parse_factor(input, idx);
    if !ok { return (0, false); }
    while *idx < input.len() {
        let c = input[*idx];
        if c == b'*' { *idx += 1; let (v, o) = parse_factor(input, idx); if !o { return (0,false); } val *= v; }
        else if c == b'/' { *idx += 1; let (v, o) = parse_factor(input, idx); if !o || v == 0 { return (0,false); } val /= v; }
        else if c == b'%' { *idx += 1; let (v, o) = parse_factor(input, idx); if !o || v == 0 { return (0,false); } val %= v; }
        else { break; }
    }
    (val, ok)
}

fn parse_factor(input: &[u8], idx: &mut usize) -> (i64, bool) {
    // skip spaces
    while *idx < input.len() && input[*idx] == b' ' { *idx += 1; }
    if *idx >= input.len() { return (0, false); }
    if input[*idx] == b'(' {
        *idx += 1;
        let (v, ok) = parse_expr(input, idx);
        if !ok { return (0, false); }
        while *idx < input.len() && input[*idx] == b' ' { *idx += 1; }
        if *idx < input.len() && input[*idx] == b')' { *idx += 1; return (v, true); }
        return (0, false);
    }
    if input[*idx] == b'-' {
        *idx += 1;
        let (v, ok) = parse_factor(input, idx);
        return (-v, ok);
    }
    // number
    let start = *idx;
    while *idx < input.len() && input[*idx].is_ascii_digit() { *idx += 1; }
    if *idx == start { return (0, false); }
    let mut n: i64 = 0;
    for &b in &input[start..*idx] {
        n = n * 10 + (b - b'0') as i64;
    }
    (n, true)
}

fn run_case(command: &[u8], jobs: &mut Jobs, output: &mut impl FnMut(&[u8])) -> u64 {
    // case WORD in PAT) BODY ;; ... esac
    let rest = &command[5..];
    // find " in "
    let Some(in_pos) = find_subslice(rest, b" in ") else { output(b"Usage: case WORD in PAT) BODY;; esac\n"); return 2; };
    let word = trim_bytes(&rest[..in_pos]);
    // expand word? use as-is env not substituted here; just use raw bytes as string
    let word_str = core::str::from_utf8(word).unwrap_or("");
    let after = &rest[in_pos + 4..];
    // remove trailing "esac" if present
    let after = if let Some(p) = find_subslice(after, b"esac") { trim_bytes(&after[..p]) } else { trim_bytes(after) };
    // split by ";;"
    // iterate patterns
    let mut pos = 0usize;
    let mut matched = false;
    let mut status = 0;
    while pos < after.len() {
        // find next ";;" or end
        let next = find_subslice(&after[pos..], b";;").map(|p| p + pos);
        let segment_end = next.unwrap_or(after.len());
        let segment = trim_bytes(&after[pos..segment_end]);
        // split at first ')'
        if let Some(paren) = segment.iter().position(|&b| b == b')') {
            let pat = core::str::from_utf8(trim_bytes(&segment[..paren])).unwrap_or("");
            let body = trim_bytes(&segment[paren + 1..]);
            let is_match = if pat == "*" || pat == word_str { true }
                else if pat.contains('*') {
                    // simple glob: prefix*suffix
                    if let Some(star) = pat.find('*') {
                        let pre = &pat[..star];
                        let suf = &pat[star + 1..];
                        word_str.starts_with(pre) && word_str.ends_with(suf)
                    } else { pat == word_str }
                } else { pat == word_str };
            if is_match && !matched {
                matched = true;
                if !body.is_empty() {
                    let c = parse(body);
                    status = run_simple(c, jobs, output);
                }
            }
        }
        pos = if let Some(n) = next { n + 2 } else { after.len() };
    }
    status
}

fn run_function_def(command: &[u8], output: &mut impl FnMut(&[u8])) -> u64 {
    // function name { body }  or  function name() { body }
    let rest = &command[9..]; // after "function "
    let name_end = rest.iter().position(|&b| b == b' ' || b == b'(').unwrap_or(rest.len());
    let name = core::str::from_utf8(trim_bytes(&rest[..name_end])).unwrap_or("");
    let brace = match rest.iter().position(|&b| b == b'{') { Some(b) => b, None => { output(b"Usage: function name { body }\n"); return 2; } };
    let body = trim_bytes(&rest[brace + 1..]);
    let body = body.strip_suffix(b"}").unwrap_or(body);
    let body = trim_bytes(body);
    let mut key = [0u8; 64];
    let mut kl = 0;
    for &b in b"FUNC_" { if kl < key.len() { key[kl] = b; kl += 1; } }
    for &b in name.as_bytes() { if kl < key.len() { key[kl] = b; kl += 1; } }
    let _ = libwoven::env_set(&key[..kl], body);
    0
}
#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    libwoven::exit(101)
}
