# WovenTerminal

WovenTerminal is a separate Ring-3 console application. The desktop Terminal
window accepts commands up to 128 bytes, including spaces, and displays
built-in output, shell diagnostics, and foreground and background child stdout and stderr
in a bounded transcript. Child redirections take precedence over transcript
capture.
Left/Right, Home/End, and Backspace edit the command line. Up/Down recalls
commands, and Page Up/Page Down scrolls the transcript. It provides bounded
`help`, `ls PATH`, `cat PATH`, `calc EXPR`, and `exit` commands through the
existing `libwoven` filesystem and process ABI. Other commands are executed
from `/bin` through a bounded shell path supporting single/double quoting,
backslash escapes, `$NAME`/`${NAME}` expansion, up to four pipeline stages,
`<`, `>`, `>>`, `2>`, `2>>`, trailing `&`, `jobs`, and `fg %N`. A single
`if CONDITION then COMMAND [else COMMAND]` block branches on exit status.
Every pipeline stage is
forked with inherited descriptors and process-group assignment; foreground
jobs temporarily own the terminal foreground group and background jobs are
reaped from a four-entry job table. Directory output is capped at 128 entries
and file output at 16 × 512-byte chunks per command. The parser does not
allocate and rejects overlong commands. Pass
`--interactive` to run a bounded stdin loop with the same line limit; EOF and
input errors terminate cleanly. In interactive QEMU, run
`python scripts/run-interactive-qemu.py`, sign in, and open the Terminal icon.

Build with `cargo build --release` from this directory; the local Cargo
configuration selects the pinned `x86_64-unknown-none` target and static ELF
link contract. Signed packaging and the 1/2/4-CPU Ring-3 acceptance matrix
are run by `scripts/test-terminal-qemu.py`.

Top-level external commands, pipelines, and the desktop `sleep` builtin
keep the window event loop active. Compound shell scripts still run
synchronously. The text transcript handles ANSI foreground colors, screen and
line clearing, carriage return, and backspace. The Copy and Paste controls
exchange command-line text with the shared desktop clipboard.
The ANSI alternate screen supports a bounded cell grid with positioning,
erase, scroll and foreground colors. It sends supported navigation and
text keys to the foreground process through a bounded pipe. PTY-specific
terminal negotiation and complete VT compatibility remain open.
Overwrite redirection truncates
writable files, including through the native WovenFS backend.
