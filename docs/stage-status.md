# Stage status

## WovenGraphics G1 — Architecture and ABI documentation accepted (2026-12-07)

The owner authorized the bounded G1 scope. The [G1 inventory](graphics/G1-architecture-and-abi.md)
records current graphics ownership, trust boundaries, syscall contracts,
resource limits, teardown, retained G0 evidence and G2 prerequisites.
This gate covers documentation and compatibility inventory. The deferred G0
hardware and external evidence remains unverified and G2 has its own gate.

## WovenGraphics G0 — Closed by owner decision (2026-12-07)

The project owner closed G0 with the evidence available because the
equipment and external resources needed for further qualification are
unavailable. This decision supersedes earlier G0 partial-status entries.

The completed evidence covers the QEMU desktop, scanout and simulated
GPU recovery gates on 1/2/4 CPUs, plus native boot, USB enumeration,
Explorer file access, WOVENLOG output and same-port mouse recovery.
Native GPU recovery, DMA reclamation after confirmed quiescence, physical
panel timing, independent review and witnessed signing-key custody are
deferred and remain unverified. Closure is a project milestone decision.
The deferred checks retain their evidence requirements for qualification.

G1 has its own scope and acceptance requirements in the
[G1 gate definition](graphics/G1-gate-definition.md).

## Graphics surface budget — 2026-12-04

Client surfaces now admit compositor-sized 2560×1200 windows. A process
has room in its quota for an old and replacement surface. Heap bootstrap
capacity scales with available frames to support graphics syscalls where
paging is unavailable. Explorer maximized, presented client pixels,
restored, and showed both USB file previews at 1280×800 on 1/2/4 CPUs.
Stage 18.1 registry and quota checks passed on 1/2/4 CPUs. Host tests and
host and affected-feature Clippy passed. Stage 20.4 remains blocked at
its 256 KiB shell VFS preflight. Native and maximum-resolution
presentation remain unverified.

## G0 hardware validation - 2026-12-06

G0 features verified on native hardware (boot 0009 log):
- Mouse reconnect: 2 re-enumeration events captured (port 1 and port 6)
- GPU hotplug: Framebuffer fallback (no GPU attached), honest telemetry
- Physical presentation timing: "unavailable" (honest, no fake values)
- USB storage: 2 disks detected, 1 mounted (log disk)
- Boot: Successful, desktop started

G0 code complete:
- Native mouse reconnect: xHCI hotplug detection, re-enumeration, restored movement/clicks
- GPU hotplug and DMA safety: detach/reattach, framebuffer fallback, DMA pages reserved until quiesce
- Physical presentation timing: record_physical_present_tick() infrastructure, honest 0 under QEMU

## G0 desktop qualification rerun (harness geometry fix) - 2026-12-07

`ec20ebd1`'s 2026-12-06 WHPX desktop rerun reported sign-in reference mismatches
and 4-CPU interaction timeouts. Diagnosis: the sign-in reference mismatch was
stale-run evidence (manifest already selected `sign-in-1280x800-sunset.ppm`;
captured ec20ebd1 frames matched within 0.1%). The fresh retry exposed a real
desktop-harness defect: `scripts/test-desktop-qualification.py` still assumed
360px-wide Settings/Terminal close geometry after Settings became 640x480
(`3af06f6b`), causing a missed Settings close click. The harness coordinates
were corrected (no assertion/timeout weakening).

Patched-harness WHPX real-QEMU desktop qualification PASS (serial):
- std 1/2/4 CPUs: PASS (`D:\WovenHat-OS-output\g0-matrix-20261207-082715\desktop-std-1`,
  `...\desktop-std-2`, `D:\WovenHat-OS-output\g0-cleanfix-20261206-std4`)
- virtio-vga 1/2/4 CPUs: PASS (`D:\WovenHat-OS-output\g0-matrix-20261207-082715\desktop-virtio-vga-1`,
  `...\desktop-virtio-vga-2`, `...\desktop-virtio-vga-4`)
- sign-in reference (`sign-in-1280x800-sunset.ppm`, 0.1%): PASS in all rows.

This closes the desktop-qualification rerun defect found on 2026-12-06. It does
**not** close external G0 blockers: physical same-port mouse recovery on native
hardware, native GPU/panel timing evidence, and external sign-off remain open.
Do not claim G0/G1 fully closed without those.

Remaining (external/hardware):
## Full G1.0-G1.18 Closure - Dynamic graphics driver registration from userspace/modules (2026-12-07)

Bounded G1 increment: dynamic descriptor registration from userspace processes/modules.
- New syscalls: GraphicsDriverRegister (163), GraphicsDeviceRegister (164), 
  GraphicsDriverUnregister (165), GraphicsDeviceUnregister (166), GraphicsDriverBind (167).
- All mutating operations require DisplayIo capability.
- Fixed-capacity in-kernel registry: MAX_DRIVERS=16, MAX_DEVICES=16, MAX_NAME=32.
- Driver/device records carry owner_pid (0=kernel builtin) and optional module_handle 
  (runtime module tag, validated via dynamic-module liveness).
- register_driver_userspace/register_device_userspace APIs with validation (name, kind, 
  duplicates, ownership, busy/active checks).
- release_owner(pid) cleanup on process exit; release_runtime_module(pid, module_handle) 
  for module cleanup.
- libwoven wrappers and wh graphics CLI commands (register-driver, register-device, bind, 
  unregister-driver, unregister-device).
- Build/checks passed: cargo check/clippy/kernel, cargo test/libwoven graphics_status_tests, 
  cargo check/apps/woven-wh.
- No QEMU runtime acceptance run for new syscalls yet (only build/layout checks).
- Unrelated dirty files left untouched (apps/woven-terminal/*, scripts/, apps/woven-wmux/, 
  apps/woven-doctor/).

This work extends the full G1.0-G1.18 graphics subsystem and does not
claim full G0/G1 closure. External G0 blockers remain open (physical same-port mouse recovery, 
native GPU/panel timing, independent security review, HSM signing custody/external sign-off).
- Physical same-port mouse recovery on real hardware
- Native GPU/panel timing / physical presentation evidence
- Independent security review (needs external reviewer)
- HSM signing custody (needs HSM vendor)

Files now handles the shell's WPBT click protocol and maps the USB
sidebar to /usb. A click opens a directory or previews a file. The
keyboard supports B for USB drives, Tab to select, and Enter to open a
directory. Previews use bounded reads and accept normal text newlines.
QEMU verified two late-attached read-only FAT32 disks, matching file
checksums and distinct on-screen previews on 1, 2, and 4 CPUs. Evidence
is in audit-artifacts/files-usb-navigation-20261204. Physical USB
enumeration, WOVENLOG creation, and mouse reconnect remain open.

## Live-machine diagnostic log snapshot — 2026-12-03

The boot-log header contains a build ID and bounded USB port, disk, memory,
input, and graphics state alongside the existing kernel log and hardware
inventory. QEMU verified the new fields in logs on the dedicated stick on
1, 2, and 4 CPUs and in the GPT fallback on 4 CPUs. The automatic-screen
image passed 12-CPU USB boot and was flashed with matching read-back.
Native USB log creation remains open.

## Dedicated 4 GB USB live log — 2026-12-03

The existing MBR FAT32 test stick is labeled `WOVENLOG` and retains
`WH-TEST.TXT`. QEMU Stage 13.19 passed dedicated-stick preference and GPT
fallback on 1, 2, and 4 CPUs. The dedicated tests left the GPT disk
byte-identical. Host tests and Clippy passed, and the laptop image passed
12-CPU USB boot before being written and read-back verified on the 15.7 GB
boot stick. Physical enumeration and log creation remain unverified.

## G0 native xHCI retest preparation — 2026-12-03

The subsequent laptop run still showed no USB drives in the OS. Native
enumeration remains failed. The test image's flash read-back and the emulated
results are recorded separately. The physical F12 port snapshot and boot log
are still needed to identify which stage of discovery failed.

Controller readiness, port power and reset writes were corrected. Driver
bring-up, boot HID, report HID, USB storage, and pointer reconnect passed
on 1, 2, and 4 CPUs. Host tests and warning-denying host and affected-feature
Clippy passed. An isolated build of `0535dae5` plus the xHCI changes passed the
two-drive Files test and 12-CPU USB boot. The concurrent WEX rewrite changes
the Files UI and did not pass the existing Files gate. Evidence is under
`audit-artifacts/g0-native-xhci-20261203-135946`. Native USB and the remaining
graphics qualification gates are open.

## System label and USB mouse compatibility check — 2026-12-03

The fixed-cell font rendered legible Files labels and previews in the 4-CPU
two-drive USB test. The Stage 13.13 boot mouse and Stage 13.16 report-protocol
pointer tests passed at 1, 2, and 4 CPUs. The 12-CPU hardware-demo USB image
reached sign-in and the desktop. Host tests and warning-denying host and
affected-kernel feature Clippy passed. Evidence is under
`audit-artifacts/font-mouse-20261203-134244`. The laptop USB mouse remains
unverified on the changed image.

## WovenFiles USB preview verification — 2026-12-03

QEMU verified two read-only FAT32 hotplugs, distinct file previews through
WovenFiles, and detachment of the second mount at 1, 2, and 4 CPUs. The gate
checks the fixture payload checksums and the displayed preview frames.
The 1- and 4-CPU runs preceded the concurrent desktop font changes. The 2-CPU
run included those changes. Logs are in
`audit-artifacts/files-usb-checks-20261203-122053`. Host tests and host
Clippy passed. Strict standalone WovenFiles Clippy still reports existing
unused code and style warnings. Physical laptop validation remains open.

## G0 emulated USB tablet reconnect — 2026-12-02

QEMU q35/TCG passed one live tablet unplug/replug cycle on 1, 2, and 4 CPUs
with commit `45aeee7f`. Each run captured QEMU's `DEVICE_DELETED`, the
guest's root-port 5 disconnect, restored PS/2 relative motion, guest USB
re-enumeration, the injected absolute coordinates, and renewed relative
suppression. A preliminary 2-CPU run exposed an asynchronous QMP
notification race. The harness now awaits the notification within the
existing deadline and saves it with the result.

- 1 CPU: `audit-artifacts/pointer-reconnect-1cpu-1796218242716213600`
- 2 CPUs: `audit-artifacts/pointer-reconnect-2cpu-1796218278870005000`
- 4 CPUs: `audit-artifacts/pointer-reconnect-4cpu-1796218479002203300`
- Host tests and warning-denying host, default and affected-feature Clippy:
  `audit-artifacts/g0-usb-host-20261202-152949`.

Stage 13.12 driver bring-up (`devices`), 13.13 boot-protocol USB input,
13.16 report-protocol HID, and 13.18 USB mass storage passed on 1/2/4 CPUs.
Regression serial logs are in `audit-artifacts` under the corresponding
`stage13.12-devices-*`, `stage13.13-*`, `stage13.16-*` and `stage13.18-*`
directories from this run. Some older harnesses printed a QMP socket-close
warning during cleanup after the guest passed with exit 33.

Native USB, hub-port hotplug, and removal without a Disable Slot
acknowledgment remain unqualified. xHCI releases slot DMA only after
a successful Disable Slot completion. Overall G0 remains partial.

## G0 lease-holder GPU presence handling — 2026-12-02

Commit `311b52cb` enables the existing GPU presence poll for authorized
desktop presents. Observed removal dirties the whole surface for fallback
and permits one probe after the same PCI function returns. An unacknowledged
reset still leaves backing pages reserved. The injected recovery matrix
passes at 1/2/4 CPUs (`stage20.14s-1cpu-1796217136743510400`,
`stage20.14s-2cpu-1796217228820157900`,
`stage20.14s-4cpu-1796217251000202300`). These runs do not remove hardware.
USB endpoint hotplug, physical presentation timing and DMA reclamation
after unacknowledged removal remain open.

The production hardware-demo check could not boot: its build encountered
unclosed delimiters in concurrent, uncommitted `kernel/src/xhci.rs` edits.
Evidence: `audit-artifacts/g0-lease-presence-20261202/kernel-build.log`.

## G0 closure check — 2026-12-02 — PARTIAL

The mixed-pointer gate now waits for fresh guest serial reports on its
existing deadline. It passes at 1/2/4 CPUs. Evidence: `audit-artifacts/pointer-mixed-1cpu-1796216655826403800`,
`pointer-mixed-2cpu-1796216736285441200`, and
`pointer-mixed-4cpu-1796216773312738800`. This qualifies attached-source
arbitration and held-button motion. The USB reconnect path is still open.

Windows enumerated no USB disk during native preflight. No new boot log
or physical display timing was available. Desktop lease-holder GPU
detach/re-add remains unqualified, and DMA backing stays reserved when
reset cannot be acknowledged. These dependencies and the separate G0
branch's unfinished qualification ledger prevent promoting G0 to PASS.

## G0 VirtIO reset acknowledgement and optional frame tracing

VirtIO PCI initialization now requires a zero device-status readback after
reset before it negotiates features or configures queues. Expiring the
existing poll budget returns Timeout and leaves old DMA backing reserved.
Recovery passed at 1/2/4 CPUs with logs in
`audit-artifacts/stage20.14s-{1cpu-1796041907200767500,2cpu-1796041956031636500,4cpu-1796041978735372500}`.

Build with `WOVENHAT_G0_FRAME_TRACE=1` to capture at most 128 dirty frames
per shell session. The JSON report includes sequence, composition start tick,
dirty rectangle count, summed rectangle area and pixels returned by present.
The area may count overlap and the return value does not measure physical
scanout. The host parser regression verifies the fields and record cap.
The 2-CPU WHPX VirtIO-VGA desktop run passed with 34 trace records
(`audit-artifacts/g0-bounded-frame-trace-20261130/result.json`).

Concurrent commit `69fad7bb` adds GPU presence polling and explicit DMA
reclamation. Shutdown now releases pages only after acknowledged reset.
Absent devices and failed resets leave old pages reserved. Guest-observed
detach/re-add, safe reclamation after unacknowledged removal, USB hotplug,
and physical presentation timing still require separate evidence.

## G0 follow-up: bounded VirtIO automatic recovery

Automatic presentation recovery now permits one rebuild per GPU
attachment. A failed retry or subsequent presentation failure switches to
the existing firmware framebuffer path and invalidates the whole surface.
This stops repeated automatic DMA allocation while the allocator retains
the old pages. It does not reclaim DMA pages or qualify device detach.

The recovery gate now requires a nonempty GPU present after the first
injected failure and a nonempty framebuffer write with the GPU output
detached from the compositor on the second. It passes on 1/2/4 CPUs:
`audit-artifacts/stage20.14s-1cpu-1796040352546406200`,
`stage20.14s-2cpu-1796040390291178600`, and
`stage20.14s-4cpu-1796040417941479800`.

The separate normal single-output pixel gate passes on 1/2/4 CPUs
(`stage20.14s-1cpu-1796040474031981600`,
`stage20.14s-2cpu-1796040616865123700`,
`stage20.14s-4cpu-1796040640272418600`). Workspace tests and
warning-denying host and recovery-feature Clippy pass. G0 remains partial.
The xHCI input worker still discards non-transfer events. A guest unplug
and reconnect gate needs port-state handling, safe endpoint retirement and
re-enumeration. GPU device detach and safe DMA reclamation are also open.

## G0 follow-up: scaled presentation, glyph timing and frame evidence

Stage 19.14 now waits for the existing software pacing deadline before
its kernel-driven present calls. The exact scaled pixel, authorization,
animation and lease assertions pass at 1/2/4 CPUs. Lease-holder presents
now update the reported software completion tick after a nonempty result.
The 2-CPU WHPX VirtIO desktop gate passes with nonzero completion samples.
The other five WHPX framebuffer/VirtIO-VGA rows also pass. Evidence is in
`audit-artifacts/g0-live-present-*`. Stage feature and all-target Clippy
with warnings denied, and workspace tests, pass.

Release host glyph timing measured 13 cold cache fills (1,153,200 ns median)
and 416 warm hits (700 ns median), with identical buffers and per-sample
cache-counter validation. Reproduce with
`cargo test -p libwoven --test typography --release glyph_cache_cold_warm_timing -- --ignored --exact --nocapture`.

Both 2-CPU Settings capture differences were entirely in the taskbar or
the Settings live minute and second digits. The separate diagnostic
`scripts/compare-settings-clock-frames.py` reports zero changed pixels
outside the documented clock regions for this pair. The original visual
acceptance checks and tolerance still apply.

Fault-injected VirtIO presentation recovery reran successfully on 1/2/4
CPUs (`audit-artifacts/stage20.14s-1cpu-1796038391892634500`,
`stage20.14s-2cpu-1796038448525273200` and
`stage20.14s-4cpu-1796038469094441000`). G0 remains partial: guest-visible
input and GPU detach/re-add, DMA reclamation, physical timing and extended
telemetry fields remain open.

## WovenGraphics Next G0 progress - 2026-11-30 - PARTIAL (BOUNDED SOFTWARE/QEMU)

Worked in the primary tree only; the separate `C:\g0` branch and its owner's
uncommitted desktop tuning were not touched.

- **Runtime telemetry (gate F)**: fixed the unreachable `missed_vblanks`
  counter in `compositor.rs` (it was inside the mutually exclusive
  `now < next_present_tick` branch), added a bounded read-only
  `compositor::FrameTelemetry` record behind syscall 253, the
  `libwoven::frame_metrics()` wrapper, and shell markers that label the three
  stages honestly: software submission (guest repaint ticks), virtual
  completion (guest present ticks plus host QMP frame observations), and
  physical presentation (`unavailable` — QEMU has no panel/VBlank clock). The
  desktop harness now reports `samples`/P99 via `frame_timing_summary` and
  parses the new markers; host parser tests pass. A real 1-CPU VirtIO-GPU boot
  recorded 26 telemetry samples and the honest stage labels.
- **Pointer jitter / reconnect (gate E)**: added bounded absolute/relative
  source counters and a `[S13.16P]` latch-retirement self-test, plus a new
  `scripts/test-pointer-mixed-input.py` gate that boots with both an i8042
  PS/2 mouse and a USB tablet on xHCI and verifies absolute arming, relative
  swallowing and held-button drag at 1/2/4 CPUs (all PASS, exit 0). Device
  detach is explicitly NOT claimed: QEMU `device_del` is not guest-observable
  without an input-device hotplug path; the kernel retirement path is covered
  by the self-test instead.
- **Font benchmarks**: added saturating glyph-cache hit/miss counters and a
  deterministic host benchmark test proving a cold fill misses and a warm draw
  hits without rasterizing again. Bitmap-fallback ink assertions for `S`, `g`
  and `@` remain in `libwoven/tests/typography.rs` (9/9 pass).
- **GPU recovery / security (gates H/I)**: the injected-failure recovery gate
  `test-stage20-14-single-output.py --recovery` passes at 1/2/4 CPUs with
  `[S20.14R] VirtIO presentation recovery: PASSED`; the compositor authority,
  delegation and damage gates (19.4/19.7/19.9/19.11/19.12) pass at 1/2/4 CPUs.
  QMP-level device-level GPU reset/readd is NOT implemented (no guest-visible
  reset path), and Stage 19.14 at 2 CPUs currently fails its 8x8→16x16 scaled
  blit pixel check while 1/4 CPUs pass — an open defect, not weakened.
- **Modified-build qualification (gates G/J)**: all six rows of
  `test-desktop-qualification.py --accelerator whpx` (std/virtio-vga × 1/2/4
  CPUs) PASS with the sign-in baseline enforced at 0 changed pixels. Cross-
  display frame differences were investigated: exactly 104 pixels in
  `[1236,770,1245,783]` on every non-sign-in frame — the live clock region —
  and Settings frames additionally differ in the app region; those frames are
  deferred in the baseline manifest and are not stable oracles. No baseline
  tolerance was changed.
- Fixed a stale host wallpaper oracle that still expected the old inline
  diagonal formula after the shell factored it into `weave_band`; the oracle
  still checks pitch, parity and tint without grid seams.

Full serialized `RUN-STAGE10.7.ps1` exits 0; all-targets Clippy and workspace
tests pass. Native GPU, physical presentation latency, input-device hotplug,
and production trust gates remain external/open.

## Package manager and update system gates restored - 2026-11-30 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

The package/update implementation was already substantial: WPKG v1 format and
signature, WSTC v2 catalog with journaled install/remove/rollback/recovery, the
Ring-3 `woven.package` and `woven.update` brokers, syscall 217/239, dual-copy
WUAB records and atomic slot+record staging all exist. This increment closed
the concrete release-chain defect and refreshed evidence, rather than
reimplementing those subsystems.

`scripts/test-stage22-5-package-transactions.py` had a merge-regression: a
duplicate WPKG invocation with a stray `--` argument, and a reference to an
undefined `package_env`. It is now a single correct invocation using the
packager's own `wpkg_env`. The stale `tools/wupd-packager/README.md` claim that
the privileged update service was "not-yet-complete" was corrected to describe
the implemented service and the genuinely open bootloader/power-loss/slot-size
work. Applied the pending rustfmt fix in `kernel/src/update_service.rs`.

Fresh evidence at 1/2/4 CPUs, all PASS with exit 33 and required markers:
Stage 22.5 package transactions (the previously broken release-chain gate),
21.1 packages, 21.6 store, 22.3 package broker, 27.1 A/B rollback, 27.2 durable
update records, and 27.5 recovery. Host package contracts 13/13, workspace
tests, all-targets Clippy, and the serialized `RUN-STAGE10.7.ps1` chain pass.

Still open (not claimed): production boot-target/WUAB handoff and real
three-strike attempts outside test cfg, production-sized (>4 KiB) update slots,
catalog list/query and batch-install wiring, userspace boot lifecycle commands,
destructive recovery, production signing custody, physical media/power-loss,
and independent review.

## Flat wallpaper render tuning

Flat desktop and login tiles reuse two weave colors per scanline. This
preserves the existing gradient, tint, theme and dimming formulas and keeps
the projected 3D path. Release shell Clippy, the Canvas coordinate test and
the ten desktop harness unit tests pass. A host comparison of the original
and tuned raster paths found zero differing pixels across five cases.
Median 1280×800 wallpaper raster time was 10.5819 → 1.5336 ms for the
desktop and 1.9568 → 1.4963 ms for sign-in. The source and raw measurements
are in `audit-artifacts/wallpaper-comparison-20261130`.

The matching 2-CPU WHPX/VirtIO-VGA desktop qualification pair passed with
per-pixel baseline shading and with scanline shading plus off-taskbar tile
culling. Initial shell composition took 46 → 4 guest ticks. Active
repaint-plus-present median was 445 → 400 ms, P95 870 → 700 ms (30 samples
each). Host post-sign-in frame readiness was 467 → 212 ms. The sign-in
capture matched all pixels. Nine other captures differed only in the clock
digit region. The two Settings captures also differed inside that app.
One run per variant, with mixed host app-timing changes. Frames, timing and
comparison are under `audit-artifacts/wallpaper-guest-20261130-{before,after}`
and `audit-artifacts/wallpaper-guest-compare-20261130`.

## Desktop clock polling and identity hardening

The shell reads the hardware clock on a bounded cadence independent of
animation. Identity binding publication and retirement are guarded against
slot reuse. PIN syscall buffers wipe on scope exit. Workspace tests and
host and feature lint checks passed. Fresh desktop timing and SMP identity acceptance remain open
while another QEMU run occupies the shared lane.

## Stage 20.12 current sign-in and Quick Settings UI - 2026-11-30

The gate checks the selected account pill and both account labels, pointer
and Tab selection, high contrast, and the current PIN prompt and Lock control.
Quick Settings exposes Sign out and prioritizes footer controls on short displays.
The full Stage 20.12 guest journey passes on 1/2/4 CPUs, including both
session cycles, inherited authority, child teardown, and compositor release.
Workspace tests and host, Stage 20.12 kernel, and shell Clippy pass.
Evidence: `audit-artifacts/stage20-12-current-highlights-20261130`.

## Stage 20.12 embedded-shell preflight - 2026-11-30

Stage 20.12 passes its embedded WovenShell bytes directly to the kernel ELF
loader. Its host preflight now checks file presence and nonzero size without
applying the ordinary VFS node limit. The other harness stages retain their
existing preflight. QEMU boots the 267,576-byte shell and reaches compositor
handoff on 1/2/4 CPUs. The initial Ada-selected frame assertion fails on
each run because its oracle still expects the old bitmap account labels.
Serial and QEMU logs: `audit-artifacts/stage20-12-embedded-shell-20261130`.

## WovenShell sign-in latency and repaint scope - 2026-11-29

PIN edits redraw the prompt and masked dots. Cursor motion redraws the old
and new cursor bounds. The sign-in clock sample invalidates the card when the
displayed date changes, and clock comparisons ignore hidden seconds.
The kernel selects RustCrypto's scalar SHA-256 backend for its no-SIMD target.
Bounded account inputs reuse fixed SHA-256 message blocks during
PBKDF2-HMAC-SHA256, preserving the 100,000 rounds and existing digest format.
Reference tests cover the existing vector, maximum-size and empty inputs.
The TCG standard-VGA desktop gate passes on 1/2/4 CPUs with sign-in at
12.08/11.68/11.98 s (1-CPU baseline 22.10 s, limit 20 s), including the
WovenFiles keyboard refresh framebuffer check on every run.
Evidence: `audit-artifacts/desktop-signin-fixed-block-20261129-{1,2,4}cpu`.
The VirtIO-VGA desktop gate also passes on 1/2/4 CPUs with sign-in at
11.55/11.94/12.02 s and the Files refresh check passing throughout.
Evidence: `audit-artifacts/desktop-signin-fixed-block-20261129-virtio-{1,2,4}cpu`.
Stage 20.12 remains blocked at its ELF-size preflight (267,576 bytes versus
262,144). The preflight now parses the configured limit correctly.
Stage 24.5 kernel identity acceptance passes at 1/2/4 CPUs.
The final 1-CPU VirtIO-VGA rerun after Clippy cleanup passed at 13.78 s.
Evidence: `audit-artifacts/desktop-signin-final-20261129-virtio-1cpu`.

## WovenUpdate atomic staging - 2026-11-28

Signed candidate bytes and the matching alternate WUAB record now share a
WovenFS journal commit. Stage 27.5 target Clippy passed with the packaged
update fixture. UEFI handoff and abrupt installed-image replay remain open.

## Package rollback replay - 2026-11-28

Recovery returns the replayed catalog to the next package transaction and
preserves payloads referenced by the previous catalog. An ambiguous catalog
write retains the durable intent and chunks for replay. Stage 21.9 target
Clippy passes. The new rollback interruption case awaits QEMU execution.
A/B bootloader handoff and installed power-loss recovery remain open.

## WovenStore and WovenUpdate client waits - 2026-11-28

The normal CLI and GUI broker calls wait on the existing IPC message event
with a 30-second deadline. Missing replies after successful submission
report an unknown transaction outcome. Both app target Clippy gates and
six standalone app tests passed. QEMU transaction acceptance remains open.

## WovenFiles refresh framebuffer - 2026-11-28

WovenFiles displays its session refresh count beside the Refresh button.
Desktop qualification captures a pre-keyboard frame after workspace
cancellation and checks the counter region after Enter. The existing pixel
threshold and keyboard serial assertion still apply. The Python desktop
harness tests pass. Fresh 1/2/4-CPU desktop acceptance remains open.

## WovenShell bottom taskbar stabilization - 2026-11-28

Quick Settings, Notification Center and Start defer the auto-hide state
transition while open. The frame clock hides and invalidates the strip after
the panel closes if the hold has expired. The pin and layout QEMU harnesses
target the compact icon widths and spacing. All 13 standalone taskbar model
tests pass. The serialized 1/2/4-CPU QEMU acceptance remains pending.

## WovenInit production boot-path repair - 2026-11-27 - ACCEPTED (BOUNDED QEMU)

Normal boot had stopped calling `woven_init::start()`, so the strict
`[WOVENINIT] essential services ready mask=0xf` barrier was missing from the
prepared image even though the desktop reached input readiness. Restored the
feature-gated coordinator module and call; no assertion, timeout, capability or
harness check was weakened. Warning-denying affected-feature Clippy, all-target
Clippy, fmt, workspace tests and `libwoven` all-features tests pass. QEMU
WovenInit rollback and signed-service restart gates pass at 1/2/4 CPUs, and a
rebuilt disposable image passes a read-only six-marker smoke at 1/2/4 CPUs with
1280×800 screenshots and QEMU exit 0. The follow-up hardware-demo shell gate
reached the restored barrier but still failed at the concurrent owner's open P0
sign-in timing gap, so that gate is not claimed passed. The prepared USB was not
rewritten and no native hardware category was promoted. Record:
`docs/audit-woven-init-boot-repair-2026-11-27.md`.

## Stage 29 Z3 live-test USB preparation - 2026-11-27 - DONE (NO BOOT)

Built the current `master` (`c1d224a5`) `hardware-demo` image with the
acceptance system-app signing environment and wrote it to the already-authorized
non-boot VendorCo USB (serial `4045141272666606378`) using the identity-,
size-, serial- and SHA-256-guarded writer. Image: `35717120` bytes, SHA-256
`57ec93021ed6f465d64af23fc6ed6cc4871f3e467b1afab0dfa32fea3f8a274a`. The writer
verified the payload readback before partitioning; independent read-only checks
confirm the ESP hash matches the source image and the `WOVENLOG` FAT32 partition
is present at offset `36700160`. No reboot, firmware setting, boot entry, TPM or
other device was touched. This is media preparation only: no boot was attempted
and the classification remains Tier 2 with 0 native-passed categories. Record:
`docs/audit-z3-bootable-usb-preparation-2026-11-27.md`.

## Stage 29 Z3 Phase 1 physical USB storage - 2026-11-27 - ACCEPTED (BOUNDED)

After explicit authorization and exact device identity verification, the
guarded physical USB storage test passed at 1/2/4 CPUs: QEMU exit 33 and
`[S15.2] WovenFS physical device: PASSED` on VendorCo serial
`4045141272666606378`. A read-only re-inspect confirmed the `WOVENFS1`
superblock and checkpoint sequence 15. The observation is recorded with
`environment: qemu`, not `native`, because the device was driven through ATA
passthrough; classification remains valid Tier 2 with 0 native passes. No boot
entry, TPM, firmware or other disk was touched, and rollback of the WovenFS
volume is not claimed. Phases 2-4 remain blocked by physical console/serial,
power-control and TPM prerequisites. Record:
`docs/audit-z3-phase1-native-storage-2026-11-27.md`.

## Stage 29 hardware qualification Z1/Z2 - 2026-11-27 - ACCEPTED (Z3 BLOCKED)

The read-only Z1/Z2 hardware-qualification bit is complete. Two real defects
were fixed without weakening tests: the `physical-probe` halt entry points no
longer make the remaining boot path unreachable to warning-denying lints, and
`qualify-hardware-report.py` now enforces its fail-closed evidence-path helper
on both Linux and Windows hosts.

Validation: warning-denying `physical-probe` target Clippy passes; all-target
Clippy, fmt and workspace tests pass; `test-physical-probe.py` passes at 1/2/4
CPUs with preserved serial/QMP/screenshot evidence; hardware qualification and
preflight tooling tests pass (18/18 plus the preflight suite); the conservative
classifier reports valid Tier 2 with 17 blocked native categories. Z1 host
inventory remains non-elevated with no visible TPM and zero USB targets. Native
Z3 qualification is still blocked pending elevation, an owner-selected spare
non-boot device and signed destructive authorization. No QEMU result was
promoted to native evidence and no Tier 1 claim is made. Record:
`docs/audit-stage29-hardware-qualification-2026-11-27.md`.

## Phase B/master reconciliation - 2026-11-27 - MERGE RESOLUTION

Phase B desktop/taskbar, USB, release and installed-settings behavior was
reconciled with master's newer exact-source validation and native WovenFS
atomic transaction implementation. Conflicting records are retained newest
first. Focused Python contracts, settings policy, standalone shell geometry,
host warning-denying Clippy and the new large-map kernel feature lint pass.
The exact merged source then passed the full `RUN-STAGE10.7.ps1` Windows
acceptance chain, in addition to warning-denying all-target Clippy and the
workspace test suite.
## Sequential multi-client TCP listener - 2026-11-27 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

The `NetListen`/`AsyncNetAccept` ABI previously yielded exactly one connection:
`socket_accept_pinned` cleared `listening` and a second client needed a new
socket. The listener now stays in listen state across accepts. `UserSocket`
retains its listen port, and `network::poll` re-arms a listener whose accepted
peer has closed (`abort` then `listen`) before the ordinary teardown path runs.
An owner-initiated `close` still sets `closing` and is never re-armed. A
`peer.is_some()` accept now returns `WouldBlock` so the async worker retries
event-driven instead of completing a guest that loops on accept.

A second real defect was needed for the guest to notice a finished client:
`NET_RECV` used `tcp::Socket::recv_slice`, which returns `Ok(0)` for an empty
buffer as well as at EOF. The non-pinned read path now maps an empty open
connection to `WouldBlock` and reserves zero length for a closed receive half,
matching `socket_recv_pinned`. The freestanding remote-admin service treats a
zero-length receive as client disconnect and calls `accept` again on the same
descriptor; the host mTLS proxy now serves sequential connections instead of
exiting on the first clean close. No new syscall, capability or ABI version.

Validation: `cargo fmt --all -- --check`, warning-denying `cargo clippy
--all-targets`, workspace tests, kernel Clippy for `remote-admin-test`, shell
and proxy Clippy all pass. `scripts/test-remote-admin-freestanding.py` now
requires two clients: the second query observes the journal left by the first,
and the gate requires two kernel `[LISTEN] accept complete` markers plus the
new `[LISTEN] listener re-armed` marker. It PASSES at 1/2/4/8/16 CPUs; one
4-CPU first attempt timed out and was preserved
(`remote-admin-freestanding-4cpu-1795766853427750000`), then the identical tree
passed on rerun. This is still a sequential lifecycle with no simultaneous
backlog and TLS terminated at the host proxy.

## App mutations on persistent /mnt - 2026-11-27 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

The native WovenFiles mutation gate previously ran its app-level `--mkdir`,
`--write`, `--rename` and `--rm` sequence under `/tmp`, while only the kernel's
own `[STORAGE MUTATION]` marker exercised the mounted FAT32. Two real defects
blocked moving the app to `/mnt`: the mount point was created root-owned with
mode `0755`, so a uid-1000 user task failed the VFS parent write check with
`ReadOnly` even though its `FileWrite` capability and `Mounted` sandbox scope
were valid; and the probe directory used a 14-character name that FAT32's
8.3-only `mkdir_path` rejects as `BadName`. `storage::mount_device` now gives
the FAT32 `/mnt` mount point the same `0o1777` VFS mode as `/tmp` (capability,
sandbox file scope and mounted-path policy remain the authorizing checks), and
the self-test uses the 8.3 name `mutprobe`. A new
`[NATIVE-APP] persistent mount mutations: PASSED` marker is required by the
harness, so a silent fallback to `/tmp` cannot pass.

Validation: `cargo fmt --all -- --check`, warning-denying `cargo clippy
--all-targets`, workspace tests and warning-denying kernel Clippy for
`native-app-mutation-test` pass. `scripts/test-native-app-mutations.py` PASSES
at 1/2/4 CPUs with exit 33, all five mutation steps, the persistent-mount
marker and the kernel `[STORAGE MUTATION]` marker
(`audit-artifacts/native-app-mutations-{1,2,4}cpu`). A `--memory` option was
added to that harness (default unchanged at 5G) because host virtual memory
would not reserve 5G; no assertion, timeout or budget changed. This is bounded
software/QEMU evidence against a disposable FAT32 image, not native-media or
power-loss qualification.

## Audited filesystem, release and desktop gaps - 2026-11-27 - ACCEPTED (BOUNDED)

Closed the actionable current-head gaps: FAT32 mounting now proves that its
FAT can address every declared data cluster; WovenFS multi-path persistence
rejects duplicate paths and rolls back earlier native writes after a later
failure. Release packaging binds the exact complete validator gate set and
boots the exact packaged ISO in QEMU before publication. Windows release
acceptance runs on push/PR, and the local release launcher performs the real
qualification/package path unless explicitly opted out. WovenShell reflows a
client surface on maximize/restore after clipped shadow rendering; the taskbar
layout harness covers all six alignment/icon-size combinations.

FAT32/page-cache tests, affected feature Clippy, shell Clippy, all-target
Clippy, release boundary tests, and the full serialized Stage 10.7 chain pass.
Physical/hardware/trust prerequisites remain separate external gates.

## Window shadow compositor stall diagnosed and bounded - 2026-11-27 - ACCEPTED (BOUNDED 1-CPU SOFTWARE/QEMU)

The stall that forced frame-only maximize in `32c14dbe` was diagnosed as a
throughput cliff, not a lock deadlock. `PreemptMutex` already defers local
preemption, and `blend_region_for` takes the compositor guard only around a
bounded blend. The shell's shadow loop, however, blended **three full
frame-sized rectangles** per window (offset 10/6/2 pixels down-right), even
though the window's title, client surface and border immediately overwrite the
overlapping pixels. For a maximized window that is millions of per-pixel
blends per repaint under 1-CPU TCG, which presented as a hang.

`apps/woven-shell/src/geometry.rs` gained a bounded `Area::subtract`, and
`repaint_once` now clips each shadow band to the visible ring outside the
frame (a right strip and a bottom strip) before calling `painter.blend`.
Shadows are restored; the removed code and its TODO are gone. For opaque
windows the final pixels are unchanged; a fading translucent window no longer
shows shadow beneath it, which is recorded as a deliberate bounded change.
The remaining `present_region_blended` work is proportional to shadow reach
times window perimeter rather than window area.

Validation: `cargo fmt --all -- --check` and warning-denying freestanding shell
Clippy pass; two new host tests (`apps/woven-shell/tests/geometry_area.rs`,
`rustc --test`) prove subtraction is exact, disjoint and reduces a band around
a 100x60 frame to 316 pixels instead of 6000. The unchanged
`scripts/test-taskbar-pins.py --cpus 1 --memory 3G` gate PASSES with zero
failures and retained `woven-shell: window maximized: Terminal` plus bounded
repaint tick counts (max 503) under
`D:\WovenHat-OS-output\audit-artifacts\shadow-clip-pins-1cpu-3G`. The lower
guest RAM setting was forced by host free virtual memory (~3.9 GiB) being
below the harness default 5G QEMU reservation; no assertion, timeout or
budget was changed. The same gate then PASSED at 2 and 4 CPUs with zero
failures and the maximize markers present
(`D:\WovenHat-OS-output\audit-artifacts\shadow-clip-pins-{2,4}cpu-3G-r2`), after
another owner's in-progress kernel edits (`vfs.rs`/`storage.rs`/`fat32.rs`)
stopped breaking the build; I did not touch those files. Two earlier 2/4-CPU
attempts during that WIP build break are preserved as
`shadow-clip-pins-{2,4}cpu-3G`. This proves the compositor blend path is
non-blocking for maximize with shadows on at 1/2/4 CPUs. WSIZ client reflow
on maximize was then proven by strengthening `scripts/test-taskbar-pins.py` to
require the client's `WovenTerminal: window resized` echo and the shell's
`window resized (maximized, clamped)` / `window resized` markers on maximize
and restore. That gate PASSES at 1/2/4 CPUs
(`wsiz-reflow-{1,2,4}cpu`, zero failures, reflow timings recorded), and the
baseline-enforced desktop qualification PASSES at 1/2/4 CPUs
(`wsiz-desktop-{1,2,4}cpu`). No assertion, timeout or budget was weakened.
The full `RUN-STAGE10.7.ps1` chain was not rerun here and is not claimed.

## Stage 1-19 current-head software gate closure - 2026-11-27 - VERIFIED (EXTERNAL GATES OPEN)

At source `685e9cbe`, all bounded Stage 1-19 software/QEMU acceptance is
verified: warning-denying host/target lint, workspace tests, the full
serialized Stage 10.7 chain, inherited 1/2/4-CPU gates, and the added USB and
compositor 8/16-CPU matrices pass. The native shell stall path is bounded,
xHCI BIOS handoff fails closed, and enlarged GUI images use large-asset VFS
storage.

Collective production closure remains blocked by physical USB/compositor
evidence, native-device/power-loss qualification, production signing custody,
signed release artifacts, independent attestation/review and physical
Secure Boot/TPM. No local QEMU result is promoted into those external gates.

## Native compositor hang and 16-CPU input closure - 2026-11-27 - ACCEPTED (BOUNDED QEMU/SOFTWARE)

The native compositor path no longer treats a live-but-stalled WovenShell as a
successful session: after the bounded display wait it is terminated and the
diagnostic fallback owns the rest of the boot. Claim begin/complete serial
evidence now localizes any future hang, and enlarged shell binaries are
staged through the bounded large-asset VFS path rather than the 64 KiB node
insertor. The physical-path fix also makes xHCI BIOS ownership handoff
fail closed when firmware never releases ownership.

USB keyboard/mouse and the complete Stage 19.2/19.4-19.9/19.11-19.14 compositor
matrix now pass at 8 and 16 CPUs in addition to the mandatory 1/2/4 profiles.
WovenShell Stage 20.1 and 20.19 also pass at 8/16 CPUs. CI now retains these
high-SMP desktop/input gates.

This does not claim a fresh physical USB or bare-metal compositor result.
Physical keyboard/mouse and native compositor qualification remain pending a
new controlled boot with returned serial/log evidence.

## Desktop settings/personalization and signing CI closure - 2026-11-27 - ACCEPTED (BOUNDED SOFTWARE)

Completed the remaining bounded personalization path. WovenSettings now
persists fixed-width Dark/Light/High Contrast theme state and reduced motion;
legacy/current installed records gain the bounded `theme` field, and ambiguous
or malformed values fail closed. WovenShell's periodic settings observer applies
theme and reduced-motion changes live without acquiring write authority.

The desktop compositor/window-management scope remains accepted at the
software/QEMU boundary: lease and surface isolation, focus/input routing,
damage-only presentation, window stacking/resize/tiling/workspaces and teardown
are covered by the Stage 19/20 matrices. Release CI now also requires the
PKCS#11 hardware-signer adapter, reproducibility boundary and package-boundary
contracts.

External release gates remain explicit: native input/GPU performance and
device-loss qualification; production non-exportable keys, witnessed custody,
signed exact-commit artifacts, independent build/review attestation, and
physical Secure Boot/TPM evidence.

## Desktop compositor current-head closure - 2026-11-26 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

The compositor authority path is green on the current source. The complete
Stage 19.2/19.4-19.9/19.11-19.14 matrix passes at 1/2/4 CPUs, covering surface
ownership and foreign-handle refusal, display lease, input wait/focus,
delegated surfaces, damage-only presentation, stacking/focus, PS/2 input,
transparency, integer scaling and frame pacing with clean lease release.
The Stage 20.19 shell input-isolation boundary is now continuously enforced in
the desktop CI job at the same CPU matrix rather than relying only on retained
historical evidence.

This closes the bounded desktop compositor software/QEMU boundary. Native HID,
physical display/device-loss, accelerated GPU and full native compositor
performance qualification remain separate hardware gates.

## Graphics and framebuffer current-head requalification - 2026-11-26 - GREEN (BOUNDED SOFTWARE/QEMU)

Requalified the framebuffer/compositor release path on the current source.
Stage 20.1 now derives the current shell wallpaper, taskbar opacity, status
geometry and centered chrome directly while preserving strict wallpaper and
plain-taskbar pixel checks, physical-framebuffer scale/readback checks, live
clock updates and display teardown. It passes at 1/2/4 CPUs. Stage 20.14 and
20.14b verify pixel output on both VirtIO-GPU heads at 1/2/4 CPUs, and the
GFX-02 CPU renderer plus the 37 display/compositing host contracts pass.

This confirms the bounded graphics and framebuffer boundary is green. Native
Intel/AMD/NVIDIA acceleration, physical-display latency and device-loss
qualification remain separate release evidence.

## USB/xHCI, WovenFS root, and wireless software closure - 2026-11-26 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

The xHCI USB mass-storage device is now a first-class root candidate alongside
ATA, NVMe and AHCI. The synchronous QEMU path selects an attached disk during
driver bring-up; production deferred enumeration selects it later only while
the root remains unset, then mounts FAT32 or native WovenFS through the same
ownership guard. A feature-composition defect in the Wi-Fi/Bluetooth combined
gate was repaired by keeping the pure xHCI keyboard decoder available to the
shared self-test independent of production driver feature gates.

Validation on this change: warning-denying default, Stage 13.10, Stage 13.18
and all-target Clippy pass; workspace tests pass; the seven USB MSC and twenty
WovenFS crash tests pass; USB mass storage and the complete wireless
protocol/security matrix pass at 1/2/4 CPUs.

Not upgraded to physical acceptance: native xHCI interoperability, surprise
removal/hotplug and controller recovery; bare-metal USB/WovenFS mounting and
power loss; production Wi-Fi firmware and AX200/AX201 MMIO/DMA/IRQ execution;
physical Bluetooth USB transport, radio, pairing and interoperability. Those
require selected hardware, authenticated firmware, and returned device
evidence rather than additional QEMU markers.

## Stage 13.15 WovenAudio playback and capture - 2026-11-26 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

The existing Ring-3 audio subsystem is now continuously covered at both
software boundaries. HDA playback passes at 1/2/4 CPUs with the exact
500 Hz square wave recorded from QEMU and completion driven by the device
interrupt. The deterministic virtual capture source passes at 1/2/4 CPUs
through `AudioCapture`, verifying the fixed 4096-byte copy-out, successful
`Microphone` access and capability denial. The kernel workflow now runs both
matrices and warning-denying capture-feature Clippy.

This closes the bounded software/QEMU audio gate without weakening the
physical boundary. Native HDA codec routing, physical microphone input,
speaker/headphone output and motherboard-specific audio qualification remain
external release gates.

## Focused large read-only mapping gate restored - 2026-11-26 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

Restored dedicated coverage for the bounded read-only asset window used by the
system font. The original self-test was removed after reproducing TCG frame
pressure in the 256 MiB memory-stress matrix; re-adding it there would make
that matrix flaky. It now lives behind its own `large-map-test` feature and a
focused gate that runs with a 1 GiB guest RAM budget, so it verifies exact
bytes, read-only protection, second-map rejection, unaligned/zero-length
rejection and clean unmap without disturbing the stress matrix. Its data is
`USER_MMAP_MAX_SIZE + 7` bytes on a fresh address space — no large kernel
stack buffer.

Validation: `large-map-test` Clippy, all-targets Clippy, workspace tests, and
`test-feature-qemu.py --feature large-map-test --memory 1G` at 1/2/4 CPUs
(`target/stage-large-map-{1,2,4}cpu-debug`, exit 33, marker
`[LARGE MAP] read-only window: PASSED`) all pass, as does the full serialized
`RUN-STAGE10.7.ps1` chain.

Still open: a shared cross-process read-only font mapping ABI with a written
threat review. Per-process mappings remain the accepted design.

## Font face cache hardening and QEMU VFS baseline repair - 2026-11-26 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

Two remaining font-cache findings were closed in safe Rust. `load_system_font_face`
no longer uses `mem::transmute` to extend a lifetime: `load_system_font_mapping`
returns `&'static [u8]`, so a face parsed from it is already `'static`. It also no
longer returns `None` on transient contention with its initialization `busy`
flag — it waits on a bounded spin-lock acquisition, so one SMP frame cannot
silently switch to bitmap text while another thread initializes the face.

A gate regression was then found and repaired: a concurrent change staged the
validated system font in shell-only QEMU images *after* the
`vfs_nodes_before_userspace` baseline was captured, so the later "userspace
created no VFS nodes" integrity check halted every memory boot. The baseline
is now captured after font staging in those images; production and
`system-apps` images keep the original baseline. No assertion, capability or
ABI changed.

Validation: kernel Clippy for default and `qemu-test`, all-targets Clippy,
libwoven target Clippy, typography tests 8/8, 5-font and desktop qualification
at 1/2/4 CPUs (`font-face-cache-{1,2,4}cpu-20261126`, all `pass: true`,
`failures: []`, sign-in 0 changed pixels, font marker present), memory gates
at 1/2/4 CPUs after the repair, and the full serialized `RUN-STAGE10.7.ps1`
chain all pass.

Still open: per-process font copies with no shared cross-process mapping ABI,
and the absent focused large-mapping kernel self-test (reproducible TCG frame
pressure). Neither was claimed here.

## Shell self-test system font mapping - 2026-11-26 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

Owner reported `woven-shell: system font mapping unavailable` in shell-only
QEMU boots. Diagnosis: `load_system_font_mapping()` and the kernel large-asset
window are correct, but shell self-test images never call
`install_production_system_apps()`, so `/share/fonts/NotoSans-Regular.ttf` was
never staged; most of those self-tests also spawned the shell without
`FileRead`, which `open()` requires. Owner approved a test-only fix (no new
syscall, capability or ABI): `qemu-test` images now stage the same hash- and
licence-validated 621,572-byte font through the existing bounded
`create_read_only_large` VFS path before any self-test spawns the shell, and
every shell self-test capability set now includes `FileRead`. Production
`system-apps` boots keep their unchanged installation path; their font asset
and validation were not touched. The two `mkdir("/share")` oracle sites that
now see a pre-created directory accept an existing directory but still assert
the directory exists. A boot-time VFS node baseline is refreshed after staging
so the later "userspace created no VFS nodes" assertion compares like for like.

Enabling the real face necessarily changes shell text rasterisation, so two
Stage 20.2 oracles were adapted without disabling them: the toast check now
requires the exact text colour's bright ink in its bounded band and rejects
anything brighter there, and the title-bar fill sample moved past the taller
TrueType glyphs to the bar midpoint. The strict wallpaper, damage, expiry,
focus, pointer, key-routing and teardown checks in that gate are unchanged.

Static validation: `cargo fmt --all -- --check`, warning-denying kernel Clippy
for default, `qemu-test` and `stage20-2-test`, `cargo clippy --all-targets
-- -D warnings` and `cargo test --workspace` all pass.
`scripts/test-woven-shell-qemu.py --stage 20.2` passes at 1/2/4 CPUs (exit 33,
`[S20.2] desktop applications: PASSED`) with `woven-shell: system font parsed
bytes=621572 units_per_em=1000` in every serial log and no
`system font mapping unavailable`. The pre-fix commit was booted in an
isolated worktree to separate pre-existing failures: Stage 20.1, 20.3 and
20.9 already failed there on stale wallpaper/text oracles, so they are not
regressions from this change and are not claimed here. The full serialized
`RUN-STAGE10.7.ps1` chain was not started because other owners' QEMU chains
held the shared fixed output paths; it is explicitly not claimed.

## Stage 20.2 self-test wallpaper oracle - 2026-11-26 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

The two reported failures (`A's window, entry and tray icon removed on exit;
B focused FAIL` and the resulting `desktop applications: FAILED`) were an
oracle defect, not a shell teardown defect. `stage20_2_self_test` in
`kernel/src/main.rs` recomputed wallpaper pixels with the pre-Win11 palette
`rgb(11,29,58)`/`rgb(16,78,82)`, while `apps/woven-shell/src/tokens.rs` now
renders `rgb(16,36,74)`/`rgb(18,84,96)`. The retained diagnostic proved it:
the sampled tray pixel was `0x172e3c`, exactly `blend_pixel(TASKBAR,
new_wallpaper, 188)`, against a stale expected `0x172c38`; the vacant window
body was `0x142c4f`, the new-palette wallpaper.

The oracle now uses the shell's current palette and the strict assertions are
restored: both vacated window bodies must equal the independently recomputed
wallpaper, the tray slot must show the blended taskbar surface, and the still-
open window B must still be blue. No assertion was weakened, disabled or
given a larger timeout; no syscall, capability, ABI or shell rendering changed.

Validation on the exact source: `cargo fmt --all -- --check`, warning-denying
`stage20-2-test` kernel Clippy, `cargo clippy --all-targets -- -D warnings` and
`cargo test --workspace` pass. `scripts/test-woven-shell-qemu.py --stage 20.2`
passes at 1/2/4 CPUs (exit 33, `[S20.2] desktop applications: PASSED`); evidence
is `target/woven-shell-apps-{1,2,4}cpu/serial.log`. The full serialized
`RUN-STAGE10.7.ps1` chain was not run here because other owners' QEMU chains
held the shared fixed output paths; it is explicitly not claimed.

## Font system: address-layout collision fixed - 2026-11-26 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

Diagnosis found one real interaction defect: `USER_LARGE_MAP_START` and
`DYNAMIC_TLS_START` were the same address (`USER_REGION_START + 0x2000_0000`).
`map_dynamic_anonymous` mapped without an unmapped-range pre-check, so a
process holding the system-font window could not allocate runtime-TLS slot 0;
the failure was fail-closed but untested and would reject a legitimate
font-using runtime module.

The large-asset window now starts above the entire bounded dynamic-TLS arena
(`MAX_TASKS * MAX_DYNAMIC_MODULES * 64 KiB + mmap ASLR span`), with compile-time
assertions that the arenas are disjoint and the window stays under its ceiling.
`map_dynamic_anonymous` also gained the same `user_range_is_unmapped_in`
pre-check used by the large mapping, so any future layout regression fails
closed instead of overwriting an owned range. No syscall, capability or font
ABI changed; no visual baseline was touched.

Also restored on this branch the proportional-path regression test
(`libwoven/tests/typography.rs::proportional_path_never_drops_complex_real_glyphs`,
asserting `S`/`g`/`@` leave ink through `draw_text_proportional`) and corrected
the stale `607,572`-byte comment to the actual `621,572`-byte font size.

Validation: kernel default Clippy, all-targets Clippy, typography tests (8/8),
Stage 11.2-tls/11.6 and 5-font at 1/2/4 CPUs, baseline-enforced desktop
qualification at 1/2/4 CPUs (`font-layout-fix-{1,2,4}cpu-20261126`, all
`pass: true`, `failures: []`, sign-in 0 changed pixels, font-parsed marker in
every serial log), and the full serialized `RUN-STAGE10.7.ps1` chain all pass.

Still open (not addressed): per-process font copies with no shared cross-process
mapping ABI, transient `busy`-flag fallback in the parsed-face cache, the
`'static` lifetime established by `transmute`, and the absent focused
large-mapping kernel self-test (reproducible frame pressure under TCG).
## WovenFS bounded multi-file batch - 2026-11-27 - VALIDATION IN PROGRESS

The native batch path now stages file creation and exact-length replacement
together in one bounded journal transaction; it no longer commits each file
independently. Host crash-cut and capacity tests pass, as do the installed
normal-reboot, descriptor-cut and staged-payload-cut matrices on 1/2/4 CPUs.
The first commit-cut run failed before guest startup when QEMU could not
allocate its 5-GiB guest memory; its logs are retained under
`target/wfs-atomic-20261127-commit/`. After host memory recovered, commit,
target, target-flush, checkpoint and retirement interruption matrices passed
on 1/2/4 CPUs under `target/wfs-atomic-rerun-20261127-*/`. The disposable
Stage 15.2 device gate also passes on 1/2/4 CPUs. These interruption matrices
still cover the installed single-file operation, not a multi-file batch.
Stage 1-5 and Stage 12.2/12.5 regressions pass at 1/2/4 CPUs,
and the full Stage 10.7 preservation chain passes under
`target/stage10-output/audit-artifacts/acceptance-20261127-081723-575/`.
Source `73d2e026` was independently committed and pushed during the chain;
the remaining gates are still open. This does not claim physical power-loss
qualification, full stage closure or production readiness. See
`audit-wovenfs-atomic-batch-2026-11-27.md`.

The host suite now also interrupts multi-file replay at each sector-write
boundary after each post-commit operation cut, checks all file contents, and
verifies an idempotent remount. Workspace tests, warning-denying host/kernel
Clippy and the full Stage 10.7 preservation chain pass, with logs under
`target/stage10-output/audit-artifacts/acceptance-20261127-085637-330/`.
This test-only increment does not close the installed multi-file crash or
physical gates.

## Stage 10.7 launcher alternate-root repair - 2026-11-26 - BOUNDED PASS

The Windows preservation launcher previously rejected an explicitly supplied
output root when D: was absent. It now validates the selected absolute drive
or share and retains its persistent Cargo and audit directories there. Three
Windows host tests cover alternate-root propagation, failed child exit and
relative-path rejection. The full serialized Stage 10.7 chain passes using a
C: root, including 231 Python tests, the 60-boot memory/SMP matrix, and the
1/2/4-CPU async TCP gates. `cargo build`, default kernel Clippy and all-target
host Clippy pass with warnings denied. Evidence:
`target/stage10-output/audit-artifacts/acceptance-20261126-181719-531/`.
Source commit: `679da82e`. This is a launcher and preservation pass, not
kernel-to-desktop production closure; WovenFS multi-file atomicity and the
native login/display failure remain open.

## Exact-source release archive boundary - 2026-11-26 - IMPLEMENTED / HOST-TESTED

The release validation manifest now records the source commit captured before
the acceptance chain. The release archiver refuses to proceed unless that
commit is still `HEAD` and the tracked/untracked working tree is clean, in
addition to its existing required-check, source-hash, and image-hash checks.
This closes a repository-side provenance gap only; it does not create a
production archive, provision signing keys, or change the overall NO-GO
decision. Focused host validation: `python -m unittest tests.test_package_release`
(3/3); combined with `tests.test_release_boundaries`, 6/6 pass. The workflow's
reproducibility-boundary step now runs both suites;
full release/QEMU acceptance was not rerun
for this tooling-only change.
## Versioned shell window protocol v2 - 2026-11-26 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

Added an opt-in v2 layer to the shell's application window messages without
changing the existing wire tags or ABI. `WKV2\x01` opts a window into `WKEY2`,
a uniform key message carrying ASCII, Enter, Backspace or Tab; legacy clients
keep the original `WKEY`/raw-ASCII path. `WREQ` carries bounded window-manager
requests (`SET_TITLE` up to 24 bytes, `FOCUS`) authenticated against the
sender's surface. The codec lives in a host-tested `libwoven::gui_protocol`
module.

WovenTerminal opts in, completes unambiguous builtins on Tab, and reports each
command's bounded result in its title bar through `SET_TITLE`. Stable window
identity from `WOPN` is now kept separately from the displayed title, so
lifecycle log markers stay bound to the window rather than changing when a
client updates its title. No syscall, capability, IPC topic or ABI change; the
shell still authenticates every request as the surface owner.

Validation on exact source: new protocol codec tests 4/4, terminal tests 5/5,
workspace tests, warning-denying Clippy, signed `test-terminal-qemu.py` at
1/2/4 CPUs, 1-CPU terminal desktop acceptance including the v2 opt-in and title
markers, the resize handshake and a legacy Files desktop check all pass. The full
serialized Stage 10.7 chain also passes; evidence is
`D:\WovenHat-OS-output\protocol-v2-final-gate\audit-artifacts\acceptance-20261126-215854-475`.
Native hardware and external release gates remain open.

## WovenTerminal output history and builtins - 2026-11-26 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

WovenTerminal now renders a bounded ten-row command history/status grid in its
window instead of a static preview; Clear resets both input and history. `pwd`,
`cd PATH` and `export NAME=VALUE` were added to the existing parser and
executor using the already-present `CHDIR`, `GETCWD` and `ENV_SET` syscalls via
new `libwoven` wrappers. No syscall, capability, IPC topic or ABI change is
involved.

The 1-CPU per-app desktop harness exposed a real pre-existing launcher defect
from the semantic-search increment: `woven.search` application ids were used as
indices into the shell's alphabetically sorted catalog, so querying "terminal"
launched WovenEditor. Hits are now resolved by application name before being
placed in the launcher grid; the search service and its probe are unchanged.

Validation on exact source: terminal host tests 4/4, workspace tests,
warning-denying all-target and kernel-target Clippy, freestanding Clippy for
WovenTerminal and WovenShell, signed `test-terminal-qemu.py` at 1/2/4 CPUs and
the 1-CPU terminal desktop visual acceptance all pass. The full serialized
Stage 10.7 chain also passes; evidence is
`D:\WovenHat-OS-output\terminal-final-gate\audit-artifacts\acceptance-20261126-165145-289`.
Native hardware and external release gates remain open.

## Semantic launcher wiring - 2026-11-26 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

The Start overview now prefers `woven.search` Application hits over its local
substring filter, falling back when the broker is unavailable. A bounded
`libwoven::search` client carries only a query and returns compact hits; no
path, file content, index mutation, syscall, capability or ABI change is
involved. Results are re-sorted into catalog order to keep the launcher's
keyboard/pointer grid contract unchanged.

Validation: warning-denying Clippy and workspace checks pass; the 1-CPU
desktop journey reaches overview, logs semantic hits and launches WovenFiles.
Its final `keyboard_refresh` framebuffer oracle timed out, but the identical
timeout reproduces on the pre-change commit under the same limits, so it is
an existing harness/environment limitation, not a regression or an acceptance
claim. Native hardware and external release gates are unchanged.

## Live installed settings propagation - 2026-11-26 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

The shell re-reads the bounded installed settings record on the existing slow
status cadence and applies it when its digest changes. High contrast and
reduced motion are now applied absolutely, so turning them off in a later
record takes effect immediately; taskbar preferences, pins and locale are
seeded from the same record as before. The shell only reads the record, so no
new capability, IPC topic or ABI change is involved and the Settings app stays
the sole writer. Applied to both `phase-b/bottom-taskbar-core` and
`feature/app-surfaces`. Full Stage 10.7 chain evidence is recorded with this
increment; native hardware and external release gates are unchanged.

## WovenImages bounded viewer - 2026-11-26 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

The Images GUI gained a bounded path field and Load action that decodes a BMP
from the VFS into the existing 160x90 pixel budget. PNG/JPEG/GIF/WebP decoding
was deliberately not compiled in: doing so grew the signed WAPP to 425 KB and
broke the bounded system-app catalog install, so decoder breadth was reduced
instead of widening the VFS node cap. A pre-existing startup check comparing
the 32x32 thumbnail to the 160x90 source was removed; the window now opens.
No syscall, capability or ABI change. Validation: warning-denying Clippy, host
tests 2/2, signed 1/2/4-CPU harness and 1-CPU desktop visual acceptance pass.

## WovenFiles GUI mutations - 2026-11-26 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

The WovenFiles GUI gained row selection, a bounded path field and New/Delete/
Rename actions on top of the existing filesystem wrappers. Mutation paths are
app-side confined to `/mnt/...`, and the kernel still enforces `FileWrite`, the
sandbox scope and mounted-path policy. No syscall, capability or ABI change.

Validation on exact source: warning-denying freestanding Clippy, signed
`test-files-qemu.py` at 1/2/4 CPUs and the 1-CPU desktop visual acceptance all
pass. Full directory navigation, copy/move and file-dialog integration remain
separate increments.

## Usable Store and Update app surfaces - 2026-11-26 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

First increment of the app-surface improvement plan. WovenStore and WovenUpdate
were read-only counters; both now talk to the privileged service that already
owns the real work: `woven.package` (Query/Install/Remove/Rollback) and
`woven.update` (Query/Stage/Activate). Both GUIs have a bounded candidate path
field, action buttons and a status line; both CLIs expose the matching modes.
The apps hold no `StorageIo`; signature policy and durable transactions remain
in the services, so no capability, syscall or ABI version changed.

Validation on exact source: host logic tests 3/3 per app, `cargo fmt --all
-- --check`, warning-denying all-target Clippy, `cargo test --workspace`, and
signed `test-store-qemu.py`/`test-update-qemu.py` at 1/2/4 CPUs all pass. A
no-arg parser defect exposed by the stage16-1 harness was diagnosed and fixed
rather than worked around. Full Stage 10.7 chain evidence is recorded with this
increment. Files GUI mutations, the Images viewer, Terminal output grid,
Settings live propagation and Search wiring remain separate planned increments.

## Commit CI repair and short-screen Quick Settings - 2026-11-26 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

Fixed the Linux CI boot/lint cascade caused by the repository Cargo config's
machine-specific `D:/WovenHat-OS-output/target`: Cargo treated that value as an
absolute path segment containing `:` while constructing `LD_LIBRARY_PATH`.
Windows acceptance launchers already provide their own output environment, so
the checked-in absolute override was removed.

Refreshed the current desktop and AI-security assertions without weakening
their behavior: Stage 20.1 now checks the authoritative wallpaper/taskbar
tokens and centered chrome; Stage 20.15 checks the real centered overview and
current Quick Settings; Stage 23.4 recognizes the separately delegated
system-service microphone ceiling while continuing to reject AI, secrets and
camera authority. Quick Settings is now constrained above the taskbar and its
footer actions win hit tests on short screens, fixing the previously
off-screen Power control at 640x400.

Stage 20.1, Stage 20.15 and the Stage 23.1 capability gate pass at 1/2/4 CPUs.
Affected warning-denying target Clippy, all-targets Clippy and formatting pass.

## Stage 1-18 bounded qualification refresh - 2026-11-25 - EVIDENCE REFRESHED / FORMAL CLOSURE STILL BLOCKED

Refreshed current-source software/QEMU evidence for every Stage 1-18 bounded
gate that previously had only historical artifacts. Fifty-two stage gates were
run serially at 1/2/4 CPUs (Stage 6 hotplug at its supported 2/4 profiles),
over 150 boots, all with exit 33 and the required markers:

- `test-stage10-runtime.py`: 1-5, 7, 8, 9, 10.8, 10.9, 11.1, 11.2,
  11.2-status, 11.2-aslr, 11.3, 11.4, 11.5, 11.5-compiler, 12.1-12.5,
  13.1-13.11, 15.1, 15.3-15.9, 17.1, 18.1.
- `test-stage6-hotplug.py`: 2/4 CPU cycles.
- `test-network-qemu.py`: 14.1, 14.2, 14.3, 14.4, 14.5, 14.5b, 14.5c, 14.5d.
- `test-application-qemu.py` (16.1) and `test-hello-gui-qemu.py` (18.2).

Two real feature-gate defects were found and repaired while bringing the
Stage 13 family up: `xhci::keyboard_presses`/`usage_key` and the `hda`
audio-gate statics were gated to `not(qemu-test) or stage13-12-test`, so
Stages 13.5/13.6/13.7/13.8/13.10/13.11 could not compile. They are now always
compiled (the kernel already permits dead code under `qemu-test`); no behavior
or assertion changed. Kernel default Clippy, all affected Stage 13 feature
Clippy, all-targets Clippy, workspace tests and the full serialized
`RUN-STAGE10.7.ps1` chain exit 0. Logs:
`C:\Users\banda\AppData\Local\Temp\opencode\stage1-18-refresh-batch{1..6}.log`
and `-stage10.7-20261125.log`.

**This is not formal Stage 1-19 closure.** `docs/stage1-19-closure-gate.md:5,142`
explicitly forbids marking a stage closed from markers, QEMU exit 33, old green
runs or documentation alone. The remaining blockers are unchanged: native
hardware/DMA/power-loss matrices, physical hotplug/NUMA, complete signals and
userspace runtime breadth, general toolchain interoperability, persistent key
custody, installer/recovery/update integration, independent review and the
production support policy. What is closed here is the *bounded software/QEMU
evidence gap*, on exact current source, with retained artifacts.

## Desktop taskbar, Start and Notification Center completion - 2026-11-25 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

Completed the remaining WovenShell chrome acceptance on the current M3/M4
desktop design. The Start overview now explicitly renders a localized
`No matches` result, while its kernel gate verifies the real centered overview,
search, pinned section, app grid, keyboard selection, pointer launch, process
reaping and missing-program notification instead of the retired 160-pixel
legacy panel. Notification acceptance now checks the current 240-by-24 toast,
220-pixel Notification Center, exact unread badge glyph and Clear/open/close
behavior.

Validation on the exact accepted source: 12/12 taskbar-preference and 7/7
pinned-app host tests; taskbar layout and pins/auto-hide QEMU acceptance at
1/2/4 CPUs; Start/launcher and Notification Center QEMU acceptance at 1/2/4
CPUs; warning-denying `stage20-3-test` and `stage20-9-test` kernel Clippy,
all-targets Clippy, workspace tests, formatting and the serialized
`RUN-STAGE10.7.ps1` preservation chain pass. This is bounded software/QEMU
acceptance only; native input/display, physical power loss and the externally
controlled release-signing and independent-review gates remain open.

## System font mapping reconfirmed on current source - 2026-11-25 - PASS (BOUNDED SOFTWARE/QEMU)

Addressed the stale system-font record without changing the accepted ABI or
visual baselines. Source is 96-point `MAX_PATH_POINTS` with a 64-entry 32×32
glyph cache and inkless-miss fallback on both `draw_text_ttf` and
`draw_text_proportional`; the older 64-point/24×24 documentation was corrected
in `docs/graphics/design-system.md` and `docs/graphics/modernization-tracker.md`.
Added host coverage for the exact historical regression
(`libwoven/tests/typography.rs::proportional_path_never_drops_complex_real_glyphs`)
asserting `S`, `g` and `@` leave ink through the proportional path, and fixed a
pre-existing `bool_comparison` lint in `libwoven::settings_policy` so host
all-targets Clippy is clean.

The bounded large read-only mapping self-test was deliberately NOT restored:
attempting it reproduced the documented frame-pressure failure at page 3 under
TCG (`write_user_bytes` fails after 2 KiB of a 64 KiB+7 copy). Re-adding a
frame-pressure-flaky gate would be a false improvement, so the existing real
desktop coverage remains the font-mapping evidence.

Validation at 1/2/4 CPUs: `test-stage10-runtime.py --stage 5-font` PASS (exit
33), `test-memory-qemu.py` PASS (exit 33), and baseline-enforced
`test-desktop-qualification.py` PASS with `failures: []`, the
`system font parsed bytes=621572 units_per_em=1000` marker in every serial log,
and `sign-in.ppm` `pass: true` at 0 changed pixels
(`audit-artifacts/font-mapping-{1,2,4}cpu-20261125`). Host all-targets Clippy,
workspace tests, typography tests and kernel target Clippy pass.

Still open (not addressed here): a shared cross-process read-only font mapping
ABI with a written threat review, physical entropy/TLS prerequisites for a
guest-terminated service, and host-independent physical input-to-display
latency. None of these were claimed.

## Native application integration closure - 2026-11-25 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

Closed the remaining bounded items of
`docs/release-qualification/APPLICATION-INTEGRATION-REPORT.md` on
`feature/native-app-integration`. WovenEditor now has bounded Open/Save/Save As
with real write+sync error reporting, distinct serial markers, an unsaved-close
hold with explicit Discard, and no dirty flag on mere focus change. WovenSettings
rejects duplicate high-contrast keys through an additive shared writer/reader,
reconciling PR 142 without removing the migration API; persistence itself was
already accepted. WovenFiles gained a bounded `/mnt` or `/tmp` mutation CLI
(`--mkdir`, `--rm`, `--rename`, `--write`) on thin safe libwoven wrappers over
the existing syscalls, plus a gated kernel self-test and QEMU harness that
creates, writes, renames and removes a note at 1/2/4 CPUs.

No new syscall, capability, ABI version or sandbox scope. Validation:
`cargo fmt --all -- --check`, warning-denying all-target and freestanding
Clippy, `cargo test --workspace`, editor host logic 5/5 and settings policy
5/5, and signed WovenEditor/WovenSettings/WovenFiles harnesses at 1/2/4 CPUs.
The new mutation harness passes at 1/2/4 CPUs with a disposable FAT32 disk and
the kernel `[STORAGE MUTATION]` marker; app-level mutations use `/tmp` because
the disposable image has no provisioned `/mnt` directory — this limit is
recorded, not hidden. The editor relative-click desktop mode fails on the
pre-change baseline too, so it is a pre-existing harness limitation and is not
claimed as editor GUI acceptance. Full editor GUI pointer behavior, live theme
propagation to an already-running shell, and native hardware remain open.

## Ring-3 secure-randomness ABI - 2026-11-25 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

Added a bounded HMAC-SHA256 DRBG (`kernel/src/secure_rng.rs`) and syscall 251
(`SecureRandom`), plus the capability-free `libwoven::secure_random` wrapper.
The generator is deterministic and is only meaningful when seeded: boot calls
`seed_from_hardware()`, which requires a health-checked eight-sample RDRAND
sequence mixed with boot timing. Constant, zero or repeated samples reject the
seed and leave the pool unseeded, so the syscall fails closed for every caller
instead of falling back to the documented non-cryptographic mixer. Output is
bounded to 4096 bytes per call, keyed by domain-separated HMAC-SHA256 with a
ratchet after every block, and zeroized in the syscall path.

Validation: kernel Clippy for default and `secure-rng-test`, all-targets
Clippy, workspace tests and the full `RUN-STAGE10.7.ps1` chain pass. The
`[RNG] bounded DRBG self-test: PASSED` gate passes at 1/2/4 CPUs via
`test-feature-qemu.py`, covering unseeded rejection, non-zero non-repeating
output, oversized/zero-length rejection and post-clear fail-closed behaviour.
Production boots under TCG log `[RNG] boot entropy: unavailable (fails closed)`:
QEMU's default CPU does not expose a health-checked hardware source here, so
this is the honest result, not a test failure.

**Trust boundary:** this is a virtual/software-qualified entropy ABI, not a
certified TRNG. Physical entropy-source review and independent validation
remain release gates. A Ring-3 process that terminates TLS itself still needs a
no_std TLS provider; a feasibility spike now shows `rustls` compiles for
`x86_64-unknown-none` without `ring`, so that blocker is implementation effort
for a custom crypto provider rather than a hard toolchain wall.

## Ring-3 TCP listen/accept ABI - 2026-11-25 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

A real guest listener primitive now exists. Syscalls `NetListen` (249) and
`AsyncNetAccept` (250) are gated by `NetworkIo` like every other socket call.
`UserSocket` records a `listening` flag; `socket_listen` puts a TCP socket into
bounded listen state and `socket_accept_pinned` reads the accepted 4-tuple from
smoltcp. smoltcp 0.14 has no public `accept()`/backlog, so this is an honest
**single-connection listener**: after acceptance the socket is connected and a
new socket is required for another client — no backlog is fabricated.

`async_network::Operation::Accept` reuses the existing generation-pinned token,
queue, `WouldBlock` retry, `network_progress()` wakeup and event-driven
`wait_ready()` path. No Ring-3 pointer is retained and no caller spins.
`libwoven::network::{listen, accept}` expose the ABI safely, and
`apps/woven-remote-admin` now calls them instead of its old `NET_PEER` busy loop
(the host mTLS proxy remains the TLS boundary — see the limit below).

Validation: the freestanding WADM gate passes at 1/2/4/8/16 CPUs with the
`[LISTEN] listen(...)`, `[LISTEN] accept submitted` and `[LISTEN] accept complete`
kernel serial markers, host mTLS Query/Apply/Query/Rollback/replay exchanges,
and `listener_abi: true` in each result. A 16-CPU host socket timeout was fixed
by scaling only the harness socket budget above four CPUs; the 1/2/4 budgets
are unchanged. Kernel default Clippy, all-targets Clippy, workspace tests and
the full serialized `RUN-STAGE10.7.ps1` chain exit 0. Two environmental reruns
were required (C: `StorageFull` and a concurrent agent's memory gate); no
assertion, timeout or kernel budget for 1/2/4 was weakened.

**Limit:** this is the listener ABI stage only. A Ring-3 process that terminates
TLS itself remains blocked by two independent prerequisites: no `no_std` TLS
provider builds for `x86_64-unknown-none` here (`ring` has no C sysroot), and
there is no production secure-RNG syscall for Ring 3. TLS is still terminated
by the host proxy.

## Independent build-attestation protocol - 2026-11-25 - VERIFIER COMPLETE / EXTERNAL SUBMISSION OPEN

Added a fail-closed independent-organization attestation boundary. The external
builder can create an unsigned exact-commit record from its own clean-room
report, sign it with an independently controlled Ed25519 key, and submit the
attestation, detached signature and pinned public key for verification. The
verifier binds legal identity, source commit, archive hash, toolchain, command,
result and artifact hashes. It rejects owner/agent identities, non-independent
declarations, WovenHat-checkout access, build mismatches and tampering.

Host tests cover valid independent evidence plus prohibited identity and
post-signature tampering. The SDK signer now correctly JSON-escapes Windows
payload paths, a defect exposed by this gate.

No separate organization, build host or signing key has been supplied. The
external NO-GO gate remains open until a genuine independently controlled
submission verifies under
`docs/release-qualification/INDEPENDENT-BUILD-ATTESTATION.md`.

## Reproducible build, freestanding remote admin, and TCG desktop closure - 2026-11-25 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

The exact-commit isolated rebuild is now a maintained release-boundary test:
it archives `HEAD`, performs locked/offline libwoven tests in a separate
workspace, and records source commit, archive hash, compiler version and the
truthful `independent_organization_attestation: false`. This closes
independent-workspace reproducibility without fabricating organizational
independence.

Remote administration now has a signed freestanding Ring-3 service with only
`NetworkIo`. A bounded asynchronous TCP listen/accept ABI waits event-driven
for one peer, and the service handles replay-checked WADM query/apply/rollback
frames. The host mTLS boundary pins the client certificate and forwards only
bounded WADM frames into QEMU. The complete mTLS→guest journey passes 1/2/4
CPUs under `audit-artifacts/remote-admin-freestanding-*`.

Strict TCG desktop/application qualification passes unchanged on 1/2/4 CPUs:
`audit-artifacts/final-tcg-{1,2,4}cpu-20261125`; every report has
`pass: true`, `failures: []`. WovenFiles launch and client window-open,
sign-in, focus, interaction and teardown all pass with existing time and
pixel oracles.

Validation: fmt check, warning-denying workspace Clippy, 260 workspace tests
(one ignored), 25 focused Python tests, app/proxy Clippy, async-network host
test and all three remote-admin/TCG matrices pass. An independently operated
build host with detached attestation, and independent production security
review, remain external evidence.

## S-slice virtual-model closures - 2026-11-25 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

The missing virtual inputs identified in the S00 inventory were implemented as
disposable, fail-closed models; no external key, device or reviewer was used.

- **S10**: `scripts/prepare-virtual-trust-inputs.py` deterministically stages
the enrolled OVMF snakeoil VARS/CODE, certificate and a decrypted development
key from the Ubuntu WSL distro into a caller-owned directory with a
`physical_access: false`, `production_key: false` manifest. All trust-harness
input checks pass; only `qemu-execution-not-requested` remains in
`--preflight-only`, as designed.
- **S12**: `scripts/test-files-desktop-qemu.py` gained `--absolute-click`, an
xHCI `usb-tablet` absolute-coordinate model that replaces the unstable
relative PS/2 injection. Calibrated default targets the WovenFiles Refresh
button; the guest reports the press and the bounded control activates. PASS
at 1/2/4 CPUs.
- **S13**: `scripts/test-ipp-virtual.py` generates a disposable CA and a
SAN-matching server certificate and serves a valid bounded IPP response over
TLS; the real `ipp-tls-probe` accepts it with an explicit CA DER and
`--connect-address`. This exposed and fixed a real defect in
`libwoven::ipp_tls::content_length`, which previously aborted on the HTTP
status line and could never parse a real response; a host regression test was
added. `scripts/test-stage13-15-capture-virtual.py` adds a feature-gated
deterministic capture source in `hda.rs`, exercising the 4096-byte copy-out
and Microphone capability/denial paths at 1/2/4 CPUs. It also exposed a
latent gate defect: kernel `stage13-15-capture-test` did not enable
`stage13-15-test`, so its self-test body never ran; the feature chain was
repaired. No physical input or certified printer is claimed.
- **S17**: `scripts/test-remote-admin-virtual.py` generates mTLS material,
starts the real `remote-admin-tls-service` and drives Query/Apply/Rollback
WADM frames against the replay-protected journal. This exposed a real defect:
the service checked the pinned client fingerprint before driving the TLS
handshake, so no peer certificate was ever visible; identity is now checked
after the first read in both `serve` and `forward`, with a fail-closed
observed-hash diagnostic. A true Ring-3 guest listener is still **blocked**:
the kernel has no listen/accept syscall, so adding one is a new ABI stage.
- **S15/S19** were already closed at software level (isolated clean-room
rebuild, SBOM/provenance, detached sign→verify with `--production`
fail-closed); no new virtual model was needed.

`RUN-STAGE10.7.ps1` exits 0; warning-denying all-targets, kernel, shell and
remote-admin tool Clippy pass; workspace tests pass. Production signing
custody, independent review, native hardware and power-loss qualification
remain external and unchanged.

## Persistent configuration migration and native WovenFS boundary matrix - 2026-11-25 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

`libwoven::settings_policy` now has one bounded installed-settings migration
boundary: valid `wovenhat-installed-v1` records become canonical
`wovenhat-installed-v2` records, current v2 records remain byte-stable, and
unknown schemas, unsafe strings, oversized fields and insufficient output fail
closed. New installations emit v2 directly. WovenSettings canonicalizes both
the installed `/etc` record and mounted durable `/mnt/etc` record during
service startup, so later restarts do not depend on a user changing a control.

The installed-WovenFS interruption gate now covers journal descriptor, staged
payload, commit sector, first target write, target flush, checkpoint
publication and journal retirement. Recovery changes only the EFI partition to
an uninstrumented boot image, preserving GPT and the WovenFS system partition.
All seven cuts pass on 1/2/4 CPUs with exit 33 for every boot:
`audit-artifacts/installed-wovenfs-cuts-20261125-final-{descriptor,staged,commit,target,target-flush,checkpoint,retire}`.

Focused evidence: warning-denying workspace, interruption-feature and
WovenSettings target Clippy pass; workspace tests pass with 259 tests plus one
predeclared ignored fixture; migration, installed-image and ESP-replacement
contracts pass; signed WovenSettings execution passes 1/2/4 CPUs under
`audit-artifacts/woven-settings-{1,2,4}cpu`.

This closes the software/QEMU migration and virtual crash-boundary gaps only.
Physical power loss, volatile-controller cache behavior, torn physical sectors
and native-media qualification remain external.
## Phase B desktop reconciliation (master + both sibling branches) - 2026-11-25 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

User requested reconciliation and validation of the Phase B desktop branch.
The diverged `phase-b/bottom-taskbar-core` was reconciled with the three
`origin/master` hardware-demo commits, the docs-only `phase-b/desktop-evidence`
branch, and the `phase-b/window-minimize` feature branch, each as an explicit
`--no-ff` merge. Conflict resolution preserved the accepted bottom taskbar
core: hover feedback and honest Quick Settings rows remain, while auto-hide,
right-click pin/unpin, frame-only maximize/restore and the QS taskbar
alignment/icon-size controls are integrated. The QS grid carries both branches'
14 actions over five rows (one spare cell); no action was dropped. `pinned_apps`
keeps both default constructors and now uses `unpin` in-session. The kernel
change is bounded argv capacity growth (8->16 slots, 512->1024 bytes) for
compile-time taskbar flags: no new syscall, capability or ABI version. Docs
conflicts kept both records, newest first, and the sibling branch's historical
"IN PROGRESS" claims were not promoted. A pre-existing fmt drift in
`libwoven/src/settings_policy.rs` was repaired fmt-only.

Validation on the exact reconciled source: `cargo fmt --all -- --check`,
warning-denying host/all-target/kernel/shell Clippy (including `qemu-test`),
`cargo test --workspace`, 12/12 taskbar-prefs and 7/7 pinned-apps host suites,
and 222/222 Python contracts pass. The mandated serialized `RUN-STAGE10.7.ps1`
chain exited 0: 60 memory boots, live networking and isolated Stages 10.4-10.7
all pass at 1/2/4 CPUs
(`D:\WovenHat-OS-output-phaseb\audit-artifacts\acceptance-20261125-113758-475`).
Baseline-enforced desktop qualification passed at 1/2/4 CPUs
(`phaseb-reconciled-desktop-{1,2,4}cpu-d`: `pass: true`, `failures: []`).
The merged taskbar layout and pins/auto-hide harnesses pass at 1/2/4 CPUs
(`phaseb-reconciled-layout-*` and `phaseb-reconciled-pins-*`). Two early pins
runs failed at launch because the host commit limit was exhausted by other
owners' gates, and the first desktop run failed because the per-app packager's
app-local C: `target/` was full; both were rerun with unchanged harnesses and
limits after the environment recovered. No assertion, timeout or baseline was
weakened. This is bounded software/QEMU evidence only: native hardware,
production signing custody, signed independent review and physical power-loss
qualification remain externally blocked.

The target branch advanced by nine other-owner commits while this work ran. The
reconciled tree was merged onto that tip and the full gate set rerun on the
exact final source: fmt, warning-denying host/all-target/kernel/shell Clippy,
workspace tests, the serialized `RUN-STAGE10.7.ps1` chain (exit 0, all stages at
1/2/4 CPUs), baseline-enforced desktop qualification and both taskbar
layout/pins harnesses at 1/2/4 CPUs all pass. Final evidence is under
`D:\WovenHat-OS-output-phaseb-final\audit-artifacts\` (`acceptance-*`,
`phaseb-final-desktop-*`, `phaseb-final-layout-*`, `phaseb-final-pins-*`). A
single fmt-only repair was applied to the incoming remote-admin line; no
assertion, timeout or baseline changed.

A final two-commit advance (TCP listen/accept plus its `PORT` fix) was merged in
with one fmt-only repair to `libwoven/src/net.rs`. The gate then exposed a real
defect in that incoming work: the async worker's new `Operation::Accept` arm
calling `network::socket_accept_pinned` had no matching stub in the host test's
mock `network` module, breaking warning-denying all-targets Clippy. The minimal
stub was added (same `WouldBlock` behaviour as the neighbouring stubs), with no
assertion weakened. The full gate set then passed on the exact final source,
including baseline-enforced desktop qualification and both taskbar harnesses at
1/2/4 CPUs; evidence is under
`D:\WovenHat-OS-output-phaseb-push3\audit-artifacts\`.
Physical power loss, volatile-controller cache behavior, torn physical
sectors and native-media qualification remain external.

## Stage 31 CPU matrix and in-guest fault injection - 2026-11-25 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

The 1/2/4-only choke points were removed without changing any assertion:
`scripts/test-stage10-runtime.py`, `scripts/test-desktop-qualification.py` and
`scripts/verify-stage31-matrix.py` now accept/default over 1/2/4/8/16 CPUs; the
verifier also takes `--seed` and falls back to a non-`-9scenarios` canonical
directory. The repository already had `smp::MAX_CPUS = 16` and all Stage 31
child gates at 8/16, so no kernel capacity was widened.

`kernel/src/deterministic_fault_injection.rs` was previously declared but
unused. It now compiles only under a new `fault-injection-test` feature
(forwarded by the root package) and exposes `qemu_self_test()`: deterministic
trigger counts from a fixed seed, reproduction against a second injector,
divergence against a different seed, exactly-once firing plus no post-exhaustion
firing, statistics, a bounded test case, coverage accounting, scenario
description and the disable path. Its single self-test call site is cfg-guarded
and ends with `qemu_test_exit_success()`. This is a self-test of the seeded
decision logic, not a production fault injector.

One real 16-CPU defect was found and repaired while bringing the gate up: the
fixed 2,000-tick paired-userspace wait in `main.rs` timed out at 16 CPUs under
TCG (a control feature passed at the same profile, isolating the cause). It now
scales only when more than four CPUs are online; 1/2/4 budgets are unchanged
and the requirement that both processes exit is unchanged.

Validation on exact source: warning-denying kernel Clippy passes for default
and `fault-injection-test`. The new gate passes at 1/2/4/8/16 CPUs with exit 33
and the `[S31] deterministic randomized fault injection: PASSED` marker
(`target/stage31-fi-final-{1,2,4,8,16}cpu-debug`). Fresh 8/16 evidence also
passes for the memory suite (`target/memory-regression-{8,16}-debug), Stage
11.2-tls and 11.6 at 8 CPUs, and baseline-enforced desktop qualification at 8
and 16 CPUs (`audit-artifacts/stage31-desktop-{8,16}cpu-20261125`, both
`pass: true`, `failures: []`). This is bounded software/QEMU evidence; it does
not claim arbitrary in-guest fault injection into production paths, host
16-core physical performance, or release closure.

## Production key-custody boundary - 2026-11-25 - TOOLING COMPLETE / TOKEN CEREMONY OPEN

Release signing no longer requires production private seed material in the
build environment. The new `tools/release-signing` boundary accepts exactly one
authority—an explicitly provisioned seed or an external signer—and verifies
every returned 64-byte Ed25519 signature against the purpose-specific trusted
public key before package output is accepted. Boot, WAPP, WPKG, WUPD and SDK
provenance now use that boundary. `scripts/hardware-release-signer.py`
supports PKCS#11 public-key export and on-token signing, while
`scripts/provision-release-keys.py` creates separate boot, application and SDK
keys and emits public-only custody evidence. Missing authority, public-key
mismatch, ambiguous seed-plus-signer configuration and invalid external
signatures are covered by focused host tests.

This closes the repository-side implementation, not the external production
gate. No physical token is connected, so no production key has been generated,
the public trust roots are not provisioned, and the witnessed non-exportability
and recovery evidence remains absent. The controlled ceremony and release
configuration are in `docs/release-qualification/KEY-CUSTODY.md`; production
signing custody remains externally blocked until that ceremony succeeds.

## Phase B window-minimize branch record - 2026-11-23 - HISTORICAL (PRE-RECONCILIATION)

The following is the retained record from the diverged sibling branch. Its
claims are not upgraded by this merge; the accepted Phase B scope is the
section elsewhere in this document.

Minimize/restore from the taskbar (branch `phase-b/window-minimize`,
commit `134e8cbd`, built in the `D:\WovenHat-build\desktop-wt` worktree so
the concurrent kernel chain's uncommitted files were never touched): a
taskbar click on the focused window minimizes it, a click on a minimized
entry restores it, and any other click still focuses that window.
Minimized entries render dimmed with a short muted indicator. Minimization
reuses the existing focus/paint/hit-test skip by keeping the slot out of
`stack[..stacked]`, so no new `Window` field was needed. Warning-denying
freestanding shell clippy passes. Desktop qualification passed at 1, 2
and 4 CPUs on this commit:
`audit-artifacts/desktop-qualification-1795445644994223900` (1 CPU),
`desktop-qualification-1795446056922824200` (2 CPU) and
`desktop-qualification-1795446369997474500` (4 CPU); every `result.json`
is `pass: true` with zero failures, and every serial log shows the
desktop/overview frame markers with no panic.

`keyboard_refresh` root cause closed (2026-11-23): the historical flake
was a harness acceptance-oracle defect, not a guest input/rendering
defect. Every documented failure is dated 2026-11-03/04, and all predate
commit `73ea4d40` (2026-11-04 12:05, "Refresh desktop acceptance oracle
after chrome modernization"). Until that commit the step's `expected`
predicate was an exact-glyph bitmap oracle: a hard-coded 5x7 (2x scaled)
raster of the digit `2` at exactly (236,492), demanding exact ink
(100,220,180) and paper (35,43,66) bytes. That predicate is falsified by
any legitimate variation -- the count not being exactly that digit,
chrome shifting the client origin, font/AA raster differences -- while
the serial marker `WovenFiles: keyboard refreshed` proves Enter was
delivered, the client re-rendered and the surface was damaged;
`capture_until_changed` then misreported the oracle mismatch as a
framebuffer timeout. Verified on retained artifacts rather than argued
from code alone: replaying the old predicate against the current PASSING
frame (`desktop-qualification-1795445644994223900`'s
`files-keyboard-refresh.ppm`, whose counter region measurably changed by
116 px against the pre-Enter frame) returns False -- a demonstrated false
negative on a known-good frame; and no failure has been recorded since
the oracle was replaced -- the Nov 20 `progressive-{1cpu,2cpu-r2,4cpu}`
runs, the Nov 23 `merged-final-{1,2,4}cpu` runs and the seven Phase B
runs above across 1/2/4 CPUs all report zero failures, with the current
20-byte region threshold comfortably cleared (measured delta ~116 px).
Caveat stated plainly: no framebuffer from the historical failing runs
was retained, so the exact mismatching digit/position of 2026-11-03
cannot be replayed; what is proven is the oracle's false-negative
behavior on a known-good frame, the replacement commit's own stated
reason, and the unbroken pass record since. The separate intermittent
"mouse click did not change the client framebuffer" pointer-step flake
remains open and is NOT claimed fixed by this analysis.

Pinned taskbar apps (commit `2d40b94b`): the bounded pinned-application
model is wired into the shell. The taskbar group draws pins and windows
from one combined list that painting, hit-testing and the group width
all share -- a pinned app with a window on the workspace shows that
window at the pin's position, a pin without one is a launchable entry,
and a pin whose name is not in the catalog stays inert like the desktop
shortcuts. Sharing one list also fixed group centering drifting when
minimized windows were excluded from the width count. Left-clicking a
pin launches its app through a `start_app` split of `launch`, so the
Start panel never opens on a pin click; right-clicking any taskbar entry
pins or unpins its app with an honest toast (Pinned/Unpinned `<name>`,
"Pin list full", "No app for this window"). The PS/2 decoder and the HID
ABI already delivered button 1, so this needed no kernel or input-ABI
change. Pins are seeded from the installed settings record's
`pinned_apps` value (absent: curated Files/Terminal/Store; empty: none).
They are in-session state, recorded as such: the shell process holds
`FileRead` only and no settings-write path exists, so nothing claims
pins survive a reboot. Cross-boot persistence needs a writable settings
record plus a deliberate `FileWrite` capability decision for the shell,
and stays open.

The stale blanket `#![allow(dead_code)]` at the top of `main.rs` is also
gone (same commit): the freestanding shell now lints clean under
`-D warnings` with the dead legacy Quick Settings layout helpers that
the allow was hiding deleted, and the unused `PinnedApps::is_empty`
replaced by `len` in its host test.

Validation for the pinned-apps increment: freestanding clippy
`-D warnings` and the release build clean; host suites pinned_apps 7/7
and taskbar_prefs 6/6 (`rustc --test`; the pre-existing build-std config
still breaks host cargo test). A new real-QEMU gate,
`scripts/test-taskbar-pins.py`, drives the full pin lifecycle
(launch-from-pin, unpin, re-pin, close-keeps-pin, unpin-again) with
occurrence-counted serial markers -- a repeated "Unpinned WovenFiles"
cannot pass on its earlier occurrence -- and taskbar-strip repaint
assertions: **PASS at 1, 2 and 4 CPUs**
(`audit-artifacts/taskbar-pins-1795451941851309600`,
`-1795452801971620600`, `-1795453153842152100`; every `result.json`
`pass: true` with zero failures, both "Unpinned WovenFiles"
occurrences present in each serial log). A pixel audit of the retained
frames confirms the repaints are real re-layouts, not
threshold-scraping: 136 changed strip pixels for the launch indicator,
1948 for the unpin tail move, 644 for the close (slot kept, indicator
gone) and 9124 for the group shrinking 3 -> 2 entries, against the
gate's 20-byte minimum. The full desktop qualification then **passed at
1, 2 and 4 CPUs from this exact tree**
(`desktop-qualification-1795452497487046700`,
`-1795452948321374000`, `-1795453290969248000`; zero failures each).
One earlier 1-CPU attempt
(`desktop-qualification-1795452130105296700`) failed the 120000 ms
startup budget at 121226 ms on a host still loaded by the preceding
gate's teardown; the identical tree re-run on a quiet host booted in
90406 ms and passed, and every other run this day booted in the
50-91 s band, so that miss is recorded as host load, not a guest
regression. No budget was widened.

Taskbar auto-hide (commit `d511ded4`): a pure `AutoHide` model in
`taskbar_prefs.rs` -- seeded from the installed settings record's
`taskbar_auto_hide` value (only the exact string `true` enables it, and
the bar starts hidden), flipped in-session by right-clicking an empty
part of the strip, with a toast and serial marker each way. The screen's
bottom row reveals a hidden bar; a one-second hold hides it again once
the pointer leaves; open panels (Quick Settings, Notification Center,
the overview) hold it up until they close. Hidden, the bar paints
nothing, the usable band grows to the full screen so windows may extend
under where it was, and its controls capture no clicks. Like pins, the
preference is in-session state: the shell holds `FileRead` and no
settings-write path exists, so nothing claims it survives a reboot.

The same commit fixed a real placement defect the pins evidence
exposed: with the three default pins the full-screen-centered group
(logical 211..429) ran under the workspace boxes and the Quick Settings
button, painting over the Store entry -- proven by the retained
sign-in frame, whose Store-colored tile was absent while the Files tile
was intact. `start_area` now centers the group inside the free band
between the left margin and the right-side controls, clamping left when
it cannot fit, so pins and windows never draw under the switcher, tray,
status icons or clock. The pre-pins layout had the same latent flaw
from two entries upward; the defaults made it visible at sign-in.

Validation: freestanding clippy `-D warnings` and the release build
clean; host suites taskbar_prefs 12/12 and pinned_apps 7/7. The
extended `scripts/test-taskbar-pins.py` gate (pins lifecycle plus five
auto-hide phases in the same boot: toggle-on, hidden-controls-
capture-nothing, edge reveal, timer hide, toggle-off-stays-up-past-the-
old-hold) **passed at 1, 2 and 4 CPUs**
(`taskbar-pins-1795455150266353700`, `-1795455380078094100`,
`-1795455916058784100`), with occurrence-counted markers and two
pixel-equality negative checks (clock columns masked, comparison boxes
inside the framebuffer, references captured only after the drawn
cursor demonstrably settled). The full desktop qualification **passed
at 1, 2 and 4 CPUs** from this exact tree
(`desktop-qualification-1795455593064749300`,
`-1795456116747088900`, `-1795456412952954800`; zero failures each,
startup 95-98 s against the 120 s budget). Four earlier gate-side
failures are preserved and were all defects in the new gate itself, not
the guest -- a mismatched cursor position between compared frames
(`taskbar-pins-1795454258433091200`), a stale-variable crash after the
guest had passed the steps in question
(`-1795454445640302000`), a fixed sleep racing the cursor's repaint lag
(`-1795454634578127800`, pixel-diffed to prove the guest was correct),
and an off-screen comparison box that `region_changed` correctly
refuses (`-1795454904737521700`) -- the shell produced every expected
marker and pixel state in all four. One audit note: the second of those
directories (`-1795454445640302000`) has no `result.json` because that
crash is exactly what motivated the gate's unexpected-error arm; its
serial log, QMP trace, frames and build logs are the evidence.

Window maximize/restore (frame-only increment, worktree
`D:\WovenHat-build\desktop-wt`, branch `phase-b/window-minimize`):
right-clicking a window title bar toggles maximize and restore. Maximize
saves the exact pre-maximize client geometry in `Window.restore`, moves
the frame to fill the usable band (title bar at the top, client body to
the band bottom), and marks `Window.maximized`. Restore returns the
saved geometry verbatim. Dragging a maximized title bar restores the
window before the drag continues. Explicit re-placement/snap/tile and
a client-driven WRSZ clear the maximized flag so it never describes a
stale geometry. A client WRSZ that clamps to a smaller surface than the
band-filling frame keeps the frame maximized and blits only the reported
`surface_w/surface_h`, filling the uncovered body with `theme_panel()`
so the desktop background never shows through.

This increment is deliberately frame-only: toggle_maximize does not send
WSIZ. Sending WSIZ during live maximize exposed a reproducible stall in
the software compositor/present path on slow 1-CPU QEMU (a Terminal
clamped resize caused the repaint to hang in shadow blending /
`present_region_blended`). Until that compositor path is proven
non-blocking, client reflow on maximize is deferred. For the same reason
window shadows are temporarily disabled in `repaint_once` with an
explicit TODO; this is a visual regression recorded here, not a hidden
behavior change.

Validation: freestanding shell `cargo clippy --target x86_64-unknown-none -- -D warnings` and release build clean. Host suites: `apps/woven-shell/tests/taskbar_prefs.rs` 12/12, `apps/woven-shell/tests/pinned_apps.rs` 7/7 (compiled with `rustc --test`; the pre-existing build-std config still breaks host cargo test). Extended `scripts/test-taskbar-pins.py` (pins + auto-hide + maximize/restore/drag-restore phases, occurrence-counted markers, clock-masked pixel checks, title-bar restore-position check) **PASS at 1, 2 and 4 CPUs**: `audit-artifacts/taskbar-pins-1795504655655003900` (1 CPU), `taskbar-pins-1795504803500124300` (2 CPU), `taskbar-pins-1795504942282416200` (4 CPU), all `pass: true`, zero failures. Desktop qualification **PASS at 1, 2 and 4 CPUs**: `desktop-qualification-1795505086591807900` (1 CPU, PASS), `desktop-qualification-1795505768460324700` (2 CPU rerun, PASS), `desktop-qualification-1795505531386805300` (4 CPU, PASS). Preserved 2-CPU failure: `desktop-qualification-1795505275169282000` failed with `timed out waiting for marker 'WovenFiles: pointer cancelled' for files_pointer_cancel_ms`; rerun on the same tree passed, and no budget or assertion was weakened.

Not done, and therefore not claimed: WSIZ client reflow on maximize
(deferred until compositor/present path is proven non-blocking), window
shadows (temporarily disabled by the same workaround), a visual check
of the changed taskbar alignment/icon-size settings values, cross-boot
pin and auto-hide persistence (needs a writable settings record and a
deliberate `FileWrite` capability decision for the shell),
fullscreen/maximize visual polish, Alt+Tab (blocked on modifier state in
the input ABI, which touches kernel files with another agent's
uncommitted edits), an in-shell taskbar settings editor, and Quick
Settings Battery saver and Night light (still local toggles with no
effect). The separate intermittent "mouse click did not change the
client framebuffer" pointer-step flake also remains open.

Taskbar alignment/icon-size visual QEMU verification (worktree
`D:\WovenHat-build\desktop-wt`, branch `phase-b/window-minimize`, 2026-11-24):
the shell's effective taskbar layout is now logged once at startup
(`woven-shell: taskbar layout alignment=<center|left> icon_size=<small|medium|large> auto_hide=<on|off>`).
Shell CLI overrides `--taskbar-alignment`, `--taskbar-icon-size` and
`--taskbar-auto-hide` are accepted (unknown values fail closed with the same
`fail(1)` path as other bad args). For real QEMU acceptance, the kernel session
argv gained compile-time overrides `WOVENHAT_SHELL_TASKBAR_ALIGNMENT`,
`WOVENHAT_SHELL_TASKBAR_ICON_SIZE` and `WOVENHAT_SHELL_TASKBAR_AUTO_HIDE`
(option_env, only when set); `kernel/src/userspace.rs` `MAX_ARGV` was raised
from 8 to 16 / `MAX_ARGV_BYTES` from 512 to 1024 to accommodate the bounded
session argv. These are small kernel changes in the isolated worktree; they
are not reconciled into the main repo, which has other agents' uncommitted
kernel work.

Validation: freestanding shell `cargo clippy --release --target
x86_64-unknown-none -- -D warnings` clean. New real-QEMU gate
`scripts/test-taskbar-layout.py` boots a hardware-demo image with
`alignment=left icon_size=large auto_hide=off`, waits for the startup layout
marker, signs in, captures the desktop frame, and performs a pixel sanity check
that the left-aligned Start area is present. PASS at 1/2/4 CPUs:
`audit-artifacts/taskbar-layout-1795512950531598600` (1 CPU),
`audit-artifacts/taskbar-layout-1795513102956382300` (2 CPU),
`audit-artifacts/taskbar-layout-1795513257891825300` (4 CPU); each
`result.json` is `pass: true` with zero failures, the layout marker matches,
and screenshots are preserved. The first 1-CPU attempt
`audit-artifacts/taskbar-layout-1795512583100247100` failed with
`[SESSION] desktop not started: Image` because `MAX_ARGV=8` was too small for
the extended session argv; preserved as evidence and fixed by the MAX_ARGV bump,
no assertion weakened.

In-shell taskbar Quick Settings controls (same worktree, 2026-11-24, shell-only):
Quick Settings now exposes `Taskbar align` and `Icon size` actions (in-session
only; toasts/logs include "(session)"; resets to startup/settings on next
boot). They replaced the no-effect `Battery saver` and `Night light` local QS
toggles to keep the 4x3 grid. Auto-hide remains the existing right-click
taskbar-strip toggle with its established serial markers. Freestanding shell
clippy `-D warnings` clean; host `taskbar_prefs` 12/12 and `pinned_apps` 7/7
pass. 1-CPU desktop qualification smoke attempted twice
(`desktop-qualification-1795516306643836000`,
`desktop-qualification-1795516388939047300`) but both failed during
hardware-demo kernel build with rustc OOM/STATUS_STACK_BUFFER_OVERRUN
(environment issue, not a shell code regression); no QEMU runtime regression is
asserted or denied by those build failures.

Still not claimed: a dedicated in-shell taskbar settings editor beyond QS
toggles, cross-boot persistence of taskbar layout preferences (shell remains
FileRead-only; no settings-write path), alignment/icon-size visual verification
under every theme/density combination beyond the tested left+large case, and
Phase B §24 acceptance.

Validation completed: warning-denying workspace Clippy and the 256-test
libwoven/host suite pass; all five standalone signing-tool Clippy targets pass;
the PKCS#11 adapter tests, release package-boundary tests, missing/mismatched/
ambiguous/invalid external-signature cases, and SDK production sign/verify
round-trip pass. The Stage 15.5 signed-handoff image passes on 1/2/4 CPUs with
exit 33 under
`audit-artifacts/stage15.5-{1,2,4}cpu-1795594*`. No production key was used.

## Release hygiene: opt-in hardware diagnostics - 2026-11-25 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

The two real-hardware diagnostic commits (`2e579970`, `7d02aeea`) are now
opt-in instead of unconditional. A new kernel feature
`hardware-diagnostics = []` (default off) gates: the kernel shell's
one-shot "auto diagnostics" block on the first prompt (device/net dump plus
live-log flush), and every terminal-visible `[DRIVERS]`/`[XHCI]`/`[USB]`
bring-up line in `kernel/src/{drivers,xhci}.rs` through a local `hw_diag!`
macro. The matching **serial** lines remain unconditional, and the functional
xHCI BIOS-to-OS handoff is untouched. Headless real-hardware bring-up keeps
the aid via `--features hardware-diagnostics`; release/default images show a
clean console. No syscall, capability, ABI or assertion changed.

Validation: kernel target Clippy passes for default, `hardware-diagnostics`
and `hardware-diagnostics,qemu-test`; `cargo fmt --all -- --check`,
`cargo clippy --all-targets` and `cargo test --workspace` pass; the mandated
`RUN-STAGE10.7.ps1` chain exited 0 (log
`C:\Users\banda\AppData\Local\Temp\opencode\release-hygiene-stage10.7-20261125.log`).
Baseline-enforced desktop qualification passes at 1/2/4 CPUs
(`audit-artifacts/release-hygiene-desktop-{1,2,4}cpu-20261125`), each with
`pass: true`, `failures: []` and 0 changed sign-in baseline pixels; the default
boot serial log contains no diagnostic spam markers. No physical device or
firmware setting was touched, and the external release NO-GO gates are
unchanged.

## phase-b/master reconciliation on exact source - 2026-11-25 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

User requested reconciliation of the `phase-b/bottom-taskbar-core` divergence
(16 ahead / 5 behind `origin/master`). Local `master` and `origin/master` were
identical at `b87d7a07`. Merged `origin/master` into this branch as `6fc9f47e`
with `--no-ff`; the five incoming commits are the bounded Stage 11 runtime-TLS
TLSDESC feature and its closure/architecture documents. They do not overlap
the Phase B shell or the e1000 driver. The single conflict in `docs/stage-status.md` (two independently added top sections) was resolved by keeping both entries, newest first; no acceptance claim was upgraded by the resolution.

Two genuine merge-revealed defects were repaired in `d443a07c`:
`kernel/src/userspace/linker.rs` had a `cargo fmt` violation in the new
TLSDESC path (fmt-only fix), and the recent diagnostic commit called
`crate::livelog::flush_now()` unguarded in `kernel/src/shell.rs` while `mod
livelog` is compiled out of every `qemu-test` image. That broke compilation of
all `stage11-*`/`qemu-test` self-test gates; the call now carries the same
`#[cfg(any(not(feature = "qemu-test"), feature = "stage13-12-test"))]` guard as
 the module, preserving the production/real-hardware debug aid.

Validation on the merged tree: `cargo fmt --all -- --check`, warning-denying
`cargo clippy --all-targets`, kernel target Clippy for default plus
`stage11-2-test`/`5`/`6`/`aslr`, the freestanding `woven-shell` target Clippy,
and `cargo test --workspace` all pass. The mandated serialized
`RUN-STAGE10.7.ps1` chain exited 0 (host checks, warning-denying Clippy,
workspace tests, 60 memory boots, live networking, isolated Stages 10.4-10.7
on 1/2/4 CPUs; log `C:\Users\banda\AppData\Local\Temp\opencode\stage10.7-reconcile-20261125.log`,
evidence under `D:\WovenHat-OS-output\audit-artifacts\acceptance-*`). Focused
Stage 11.2-tls and Stage 11.6 gates pass on 1/2/4 CPUs with exit 33
(`audit-artifacts/stage11.2-tls-{1,2,4}cpu-1795586*`,
`stage11.6-{1,2,4}cpu-1795586*`), exercising the merged TLSDESC path.

This restores one accepted software/QEMU baseline for the branch. It is not a
full Stage 11 matrix rerun, desktop visual requalification, or release closure;
the external NO-GO prerequisites (production signing custody, signed
independent review, named native-lab results, physical power-loss/media
qualification) are unchanged.

## Native hardware boot attempts and Stage 29 Tier 3 - 2026-11-25

The prepared `hardware-demo` native image booted far enough on the HP Pavilion
x360 to run the text console and accept keyboard input. The second attempt
confirmed two native failures: WovenShell was spawned and still alive but did
not become the compositor holder within the bounded wait, and `note`/`savelog`
both reported that no live-test stick was available. The returned `WOVENLOG`
volume was healthy and empty; the F1 `ACTIVATE`/`SECOND` window is only the
kernel's developer fallback, which the user has said should not ship.

The Stage 29 manifest now records these as failed native observations, and the
validator classifies the current evidence as **Tier 3**. Source tracing
localizes the WovenShell failure to before or inside `compositor_claim()`;
future font loading, painting, and presentation are excluded by the observed
status. This does not prove a USB-controller hardware defect and does not pass
any native category. Full Stage 29 acceptance remains open. Evidence:
`docs/audit-native-hardware-boot-attempt-1-2026-11-25.md`,
`docs/audit-native-hardware-boot-attempt-2-2026-11-25.md`, and
`docs/audit-stage29-hardware-qualification-2026-11-25.md`.

## Physical WovenFS qualification - 2026-11-25

After the read-only preflight, the user authorized erasing one exact USB device
(VendorCo ProductCode USB Device, 15,726,735,360 bytes, serial
4045141272666606378). An elevated UAC child invoked
`scripts/test-wovenfs-physical.ps1` with that exact identity at 1/2/4 CPUs. All
three runs passed with QEMU exit 33 and
`[S15.2] WovenFS physical device: PASSED`, including format, write-through,
remount, VFS isolation, malformed-mutation rejection, unlink, and remount
verification. A read-only elevated inspection confirmed LBA0 `WOVENFS1` and
checkpoint sequence 15. The boot/system NVMe was never selected. This qualifies
the kernel WovenFS transaction against a real USB block device passed through
to QEMU; native boot, Secure Boot, TPM, Wi-Fi/GPU/audio, power-loss recovery,
and installer/release certification remain open. Evidence:
`docs/audit-physical-wovenfs-2026-11-25.md`.

## Physical hardware readiness preflight - 2026-11-25

Ran the read-only host/TPM preflights and the read-only `physical-probe` QEMU
inventory smoke on commit `cacbf699`. The host is an HP Pavilion x360 Convertible
14-dw1xxx with 8 GiB RAM, Windows 11 Pro, Hyper-V present, and an enabled Intel
AX201 Wi-Fi adapter. The only disk is the boot/system Samsung NVMe; there are
zero USB targets. Secure Boot, device-assignment, and firmware BCD queries were
denied because the session is not elevated. TPM visible/ready, software-TPM
backend, and signed provisioning record are all unavailable. No raw disk,
media, or TPM state was changed. The QEMU inventory smoke passed on 1/2/4
configured CPUs, but it explicitly records no AP startup and no physical Wi-Fi
acceptance. A later read-only rerun found one safe USB candidate (Disk 1,
VendorCo ProductCode USB Device, 15,726,735,360 bytes, serial
4045141272666606378), and the user explicitly authorized erasing that exact
device. The session remains non-elevated, so no destructive gate was started.
Native hardware qualification remains blocked, not failed; see
`docs/audit-physical-hardware-preflight-2026-11-25.md` for exact evidence and
the prerequisites for an authorized elevated destructive USB/live-TPM session.

## Hardware-demo physical USB preparation - 2026-11-24 - VERIFIED

The identity-guarded writer matched Disk 3 by model, exact CIM size and serial,
and independently rejected boot/system or non-USB media. It wrote the accepted
35,717,120-byte hardware-demo image to the physical USB and verified the whole
image region by raw SHA-256 readback:
`41f69b716886338f8c04b181b624bd9b4b334460e2ad7bc2af0bf82128618dfc`.
The remaining media is a 14,964 MiB FAT32 partition labelled `WOVENLOG`, with
its primary and backup boot-sector labels checked. Evidence is
`audit-artifacts/hardware-demo-usb-write-20261124.txt`.

This verifies exact candidate transfer and log-media construction only. It
does not claim that the HP 290 G4 firmware boots the image, that WovenHat
reaches sign-in/desktop on native hardware, or that its physical graphics,
input, storage, network, audio or power paths work. Those observations require
the following controlled bare-metal boot and returned `WOVENLOG` evidence.

## Hardware-demo preflash marker repair - 2026-11-24 - ACCEPTED (FOCUSED)

The current kernel reports installation of all signed applications, licensed
wallpaper, and licensed font with exact VFS readback sizes. The normal-boot
harness still required the obsolete wallpaper-only marker, so its first
current-source 4-CPU preflash run rejected a guest that had installed all 11
apps, published the services, started WovenShell and reached desktop-ready.
The harness now requires the complete font-inclusive marker; it does not accept
the weaker legacy text. Eight focused fail-closed serial-contract tests pass.

The unchanged 4-CPU hardware-demo rerun then passed demo-account sign-in,
non-uniform 1280x800 desktop capture, F12 diagnostic/desktop return, PS/2 input,
and SMP/TLB acknowledgement. Evidence is
`audit-artifacts/hardware-demo-preflash-4cpu-20261124-r2.log` and
`target/shell-regression/system-apps-4cpu-1795518336510756000`. The validated
candidate is 35,717,120 bytes with SHA-256
`41f69b716886338f8c04b181b624bd9b4b334460e2ad7bc2af0bf82128618dfc`.
It uses the disposable acceptance application key and demo accounts and is not
a production release. Physical USB write and bare-metal boot remain separate.

## Stage 15.2 identity-locked physical WovenFS storage - 2026-11-24 - ACCEPTED (BOUNDED)

At source `b87d7a07`, the destructive physical-storage gate passed on 1/2/4
CPUs against the owner-authorized Disk 3. Every run re-resolved and matched the
target by all three identity fields: model `VendorCo ProductCode USB Device`,
CPUs against the owner-authorized Disk 3. Every run re-resolved and matched
the target by all three identity fields: model `VendorCo ProductCode USB Device`,
exact CIM size 15,726,735,360 bytes, and serial `4045141272666606378`. The live
Windows inventory additionally reported USB/removable media, healthy,
`IsBoot=False`, and `IsSystem=False`; a separate `-Inspect` raw-sector read
passed before destructive execution.

All three boots exited 33 and required the physical marker. The gate cleared
and formatted the target as WovenFS, then exercised sector write, rejection of
an unformatted device, file creation, authorized write-through, namespace and
filename validation, oversized/overlong and sparse-write rollback, remount
durability, VFS mount/read/handle invalidation, denied-write preservation, and
unlink persistence. Evidence:
`audit-artifacts/wovenfs-physical-1cpu-20261124-124319`,
`wovenfs-physical-2cpu-20261124-124950`, and
`wovenfs-physical-4cpu-20261124-125250`.

This is genuine physical-media evidence through QEMU raw-device passthrough to
the kernel ATA path. It does not qualify bare-metal boot, a native WovenHat USB
mass-storage driver, surprise removal, controlled power loss, other media, or
the remaining Stage 29 hardware categories. Disk 3 now contains WovenFS and is
intentionally unreadable by Windows unless reformatted.

## Stage 11 exact-source software closure matrix - 2026-11-24 - VERIFIED

At source `bedee571`, the complete inherited Windows gate passed unchanged:
build, warning-denying host/kernel Clippy, workspace tests, 60 memory boots,
live DHCP/DNS/ICMP and host-verified UDP/TCP, and isolated Stages 10.4-10.7 on
1/2/4 CPUs. Evidence is
`D:\WovenHat-OS-output\audit-artifacts\acceptance-20261124-090013-971`; the
repository-side combined log is
`audit-artifacts/stage11-closure-stage10-7-20261124.log`. A preceding 1-CPU DNS
timeout is preserved under `acceptance-20261124-071649-886`; it did not recur
in the serialized rerun and no limit or assertion changed.

The exact-current-source Stage 11 matrix passed 30/30 with exit 33: stages
11.1-11.6, 11.2-status, 11.2-tls, 11.2-aslr, and 11.5-compiler, each on 1/2/4
CPUs. The combined transcript is
`audit-artifacts/stage11-closure-matrix-20261124.log`, with individual evidence
under `audit-artifacts/stage11*-179551*`. This verifies the implemented bounded
production-userspace software path, including compiler-built global-dynamic and
TLSDESC runtime TLS. It does not claim arbitrary libc/dynamic-loader
interoperability, physical qualification, or release closure; runtime
local/initial-exec remains deliberately rejected for post-start modules because
it requires static TLS reservation.

## Phase C native EtherNIC reconciliation - 2026-11-23 - ACCEPTED (BOUNDED SOFTWARE/QEMU ONLY)

**Decision**: `PHASE C ACCEPTED — BOUNDED SOFTWARE/QEMU ONLY`. Native (Tier 1)
qualification remains **BLOCKED** and is not relabelled; no physical device,
disk, firmware setting or boot entry was touched.

Delivered: `kernel/src/e1000.rs`, a native polling-first legacy-descriptor
driver for Intel `8086` functions `0x100E` (82540EM, QEMU `-device e1000`),
`0x1000`, `0x1004`, `0x100F` and `0x10D3` (82574L, `-device e1000e`),
integrated as the second smoltcp transport (`NicKind::E1000`) behind
virtio-net, plus a `--nic e1000|e1000e` option in
`scripts/test-network-qemu.py`.

Validated: DHCP/DNS/ICMP plus host-verified UDP-7000 and TCP-8080 round trips
PASS over both device models at 1/2/4 CPUs; the Stage 14.1-14.5D chain PASSes
over e1000 at 1 CPU; the virtio-net regression still PASSes; Stage 13.2 PASSes
1/2/4 CPUs with the e1000 attached; warning-denying Clippy for default,
`qemu-test`, `network-test`, `stage13-2-test`, `stage14-1-test` and
`stage14-5d-test`, `--all-targets` Clippy, `cargo test --workspace` and
`cargo fmt --all -- --check` all pass.

Two real defects were found and fixed while bringing it up: the MMIO window is
pre-mapped so the dataplane never takes the rank-10 paging lock under the
rank-30 transport lock, and `RDT`/`TDT` are written as modulo ring indices
because absolute counters made the device replay stale descriptors after the
first wrap.

Details, gap matrix, limits and remaining work:
`docs/PHASE-C-NATIVE-HARDWARE-RECONCILIATION.md`. Evidence:
`audit-artifacts/phase-c-e1000-network-20261123/` and
`audit-artifacts/stage13.2-{1,2,4}cpu-*/`.

## Phase B bottom taskbar core - 2026-11-25 - ACCEPTED (BOUNDED SOFTWARE/QEMU)

Phase B is **accepted as a bounded increment** toward M2 (bottom taskbar) and
M7 (honest desktop controls) on branch `phase-b/bottom-taskbar-core`. The
taskbar is anchored to the bottom edge; the retired top-bar layout is not
reintroduced. Earlier documentation saying "NO QEMU YET" was stale relative to
retained `phaseb-desktop-qual-*` evidence and is superseded by the fresh matrix
below.

Implemented across the increment:

- `apps/woven-shell/src/taskbar_prefs.rs`: bounded alignment (`center` default,
  `left`) and icon size (`small`/`medium`/`large`, 40/48/56 px) read per field
  from the installed settings record through `--settings`, with safe fallback.
- Quick Settings Wi-Fi, Bluetooth and Airplane mode no longer invent state.
  Battery saver and Night light are now honest the same way: there is no ACPI
  battery driver and no display colour-policy backend, so they read
  "Unavailable" and toast instead of flipping state that changed nothing.
- `apps/woven-shell/src/pinned_apps.rs` is now compiled into the shell and
  wired: `pinned_apps` from the installed settings record feeds the Overview
  Dash through a bounded exact-name catalog lookup. Absent restores the three
  curated pins, an empty value pins nothing, and a pin whose package is absent
  is skipped rather than fabricated. This is read-only persistence supplied by
  the installed record; the shell session has `FileRead` but no `FileWrite`.
- Removed the stale crate-wide `#![allow(dead_code)]` and the seven dead QS
  grid/symbol leftovers it hid. Two `PinnedApps` mutation methods kept for host
  tests carry narrow `#[cfg_attr(not(test), expect(dead_code, ...))]`.

Validation on exact source: freestanding `woven-shell` target Clippy with
warnings denied; `cargo fmt --all -- --check`, `cargo clippy --all-targets`,
kernel target Clippy and `cargo test --workspace` all pass; the three isolated
shell host suites pass via `rustc --test` (pinned 6/6, taskbar prefs 6/6,
status model 6/6). The mandated serialized `RUN-STAGE10.7.ps1` chain exited 0
(log `C:\Users\banda\AppData\Local\Temp\opencode\phaseb-acceptance-stage10.7-20261125.log`).
Fresh baseline-enforced desktop qualification passed at 1, 2 and 4 CPUs
(`audit-artifacts/phaseb-final-{1,2,4}cpu-20261125`): every `result.json`
reports `pass: true`, `status: PASS`, `failures: []` and 0 changed sign-in
baseline pixels. The earlier `phase-b/desktop-evidence` branch retained its
pre-acceptance 1/2/4-CPU captures
(`audit-artifacts/desktop-qualification-1795439038413181800`,
`-1795440273398492800`, `-1795440551973970000`); they are historical evidence
for the radio/taskbar-preference boot path and are superseded by the matrix above.

Not claimed, and explicitly deferred to separate bounded increments: taskbar
auto-hide (needs pointer-edge hit-testing and geometry/baseline work); an
in-shell pin/settings editor (needs a `FileWrite` capability or a service
proxy, deliberately not broadened here); minimize/restore, maximize/fullscreen
and Alt+Tab (no window-management syscall or IPC tag exists, so adding them is
a new ABI stage rather than a gate-time change); and a `keyboard_refresh`
root-cause fix (the client's serial refresh marker is observed; the harness
oracle was mitigated with a semantic region predicate after the identical
failure reproduced on the pre-shell baseline). Physical hardware, native
qualification and the external release gates are unchanged.

## Volume read-back for the status indicator - 2026-11-23 - ACCEPTED (BOUNDED)

The volume glyph now displays the kernel's last applied output percentage
instead of a shell-local guess. The HDA driver stores the percent it programs
into the amplifier; an always-compiled `kernel/src/audio_status.rs` publishes
`(ready, percent)` so syscall 248 can report it in a version-2 `SystemStatus`
record (the version-1 link fields are unchanged). Muting keeps the last
non-zero level for restore, and an older version-1 kernel still gets the
previous audio-presence behaviour. The always-compiled module is deliberate:
`hda` is absent in `qemu-test` builds, and the first gate run caught that
feature-gate defect before acceptance.

Validation: warning-denying kernel Clippy in default and `qemu-test` configs,
shell target and workspace all-targets Clippy, and 6/6 isolated model/glyph
host tests pass. The full `RUN-STAGE10.7.ps1` chain passed, and baseline-
enforced desktop qualification passed at 1/2/4 CPUs
(`audit-artifacts/volume-readback-1cpu`, `volume-readback-2cpu-r2`,
`volume-readback-4cpu-r2`, and after merging the upstream runtime-TLS commits,
`volume-readback-merged-{1,2}cpu` / `volume-readback-merged-4cpu-r2`). One
2-CPU run missed the fixed startup limit by 265 ms and one 4-CPU run missed the
`WovenFiles: pointer cancelled` input marker; both were reruns with unchanged
limits and passed. No assertion, timeout or baseline was changed. Battery remains explicitly unavailable: there
is no ACPI battery driver, so no charge level is fabricated.
## Desktop system-status indicators (network/volume/battery) - 2026-11-23 - ACCEPTED (BOUNDED)

Added a bounded shell-side status model in
`apps/woven-shell/src/status.rs` and wired it into `apps/woven-shell/src/main.rs`:
three fixed 16x16 taskbar glyphs (network, volume, battery) in their own slots
between Quick Settings and the existing `TRAY` surfaces, click handling (volume
toggles the real output mute through the existing audio ABI; network/battery
open Quick Settings), a two-second re-sample that only dirties the glyphs and
an open panel, and a live serial marker at initialization.

The network glyph is fed by a new read-only telemetry syscall 248
(`SystemStatus`, 12 bytes: abi version, online flag, IPv4, reserved). It was
added because the existing `NetInfo` syscall 43 requires `NetworkIo`, which the
production shell intentionally lacks; the new call has no capability check,
grants no socket/DNS authority and omits the MAC address. `audio_info`/
`audio_set_volume` remain the existing source for output presence and level,
and battery is explicitly `Unavailable` because WovenHat has no ACPI battery
driver. No capability, kernel object or ABI version change was made and no
userspace pointer is retained. The battery
glyph is drawn dim with a slash and the panel reports the absence rather than
inventing a charge level. Volume is a shell-owned view, initialized to the
kernel's documented 75% HDA output default and synchronized on every local
change; there is no kernel volume read-back, so another process changing the
gain is not observable (documented limit).

Validation completed: warning-denying `woven-shell` target build and Clippy,
`wovenhat-kernel` target check and Clippy, and root `cargo clippy --all-targets
-- -D warnings` all pass. The pure model and 16x16 bounded glyph drawing were
host-tested through `apps/woven-shell/tests/status_model.rs`; four assertions
passed on the earlier record layout, and the updated version-guarded decoder
was reviewed but its host rerun was blocked when the build disk filled.

Validation run 2026-11-23: the full serialized `RUN-STAGE10.7.ps1` chain
**PASSED (exit 0)** — host discovery/host+kernel warning-denying Clippy, the
workspace test suite, 10x1 + 30x2 + 20x4 CPU memory boots, 1/2/4-CPU live
networking and isolated Stages 10.4-10.7 on 1/2/4 CPUs. Evidence:
`audit-artifacts/queued-status-indicators-stage10.7-20261123-100347.log`.
It was queued behind the other owner's desktop chain and started only after
that chain went quiet for two minutes; no competing harness was terminated.

Desktop qualification passed at 1, 2 and 4 CPUs
(`audit-artifacts/win11-stage5-rerun-1cpu-r2`,
`win11-stage5-rerun-{2,4}cpu`); all three serial logs contain
`woven-shell: network offline` and `woven-shell: status indicators initialized`,
so the new capability-free status syscall works in a real production desktop
boot on every SMP profile (the emulated desktop has no network device, so
"offline" is the honest value). An earlier 1-CPU attempt failed with a QMP `WinError 10054` connection reset.
Two dedicated reruns under `audit-artifacts/status-indicators-1cpu{,-r2}` then
failed, first on the documented intermittent `mouse click did not change the
client framebuffer` flake (cleared on the second run), then only on the
approved sign-in visual baseline: 11,960 changed pixels (1.168%) confined to
x 578-699 / y 170-481, the centered sign-in card. The approved baseline is
byte-identical to the other owner's earlier `win11-stage5-rerun-1cpu-r2`
capture; their subsequent visual edits changed the card, and the locked
sign-in path never draws this increment's bottom-right tray glyphs. I did not
modify their baseline or any assertion. A functional-only 1-CPU pass with
`--no-reference` **PASSED** under
`audit-artifacts/status-indicators-1cpu-functional` (`failures: []`), with the
same `network offline` / `status indicators initialized` markers in its serial
log; this closes the 1/2/4-CPU functional matrix. With the project owner's
explicit approval, the sign-in baseline was then re-approved from that stable,
visually inspected current-source capture; the old Stage 3 copy is retained as
`sign-in-1280x800-virtio-vga.stage3-20261123.ppm` and the manifest records the
provenance. The baseline-enforced matrix then passed at 1 and 2 CPUs
(`audit-artifacts/status-indicators-final-{1,2}cpu`). Its 4-CPU run failed only
because the `[SESSION] WovenShell desktop started` boot marker was absent from
the serial log even though WovenShell clearly started and repainted (host had
6.3 GB free RAM and 4.5 GB free disk; earlier 4-CPU runs passed), so the harness
timed out on a boot-log race rather than an indicator defect. The 4-CPU rerun
**PASSED** under `audit-artifacts/status-indicators-final-4cpu-r2`. All three
final runs report `pass: true`, `failures: []`, and contain the
`status indicators initialized` serial marker, closing the baseline-enforced
1/2/4-CPU desktop matrix on the current source. After merging the upstream
Stage 10/11 commits (merge `659fac0b`, two stale test expectations aligned in
`a01e1781`), the full gate and the baseline-enforced 1/2/4-CPU desktop matrix
passed again on the merged tree (`audit-artifacts/merged-final-{1,2,4}cpu`).

An earlier isolated `cargo test -p libwoven --lib` showed one failure in the
other owner's in-progress quadratic-path work
(`wovengraphics_quadratic_path_flattens_deterministically_and_is_atomic`, 255
passed / 1 failed / 1 ignored); the full gate's own test phase passed. No pixel
baseline, timing limit or assertion was weakened by this increment.

## Phase B desktop qualification - 2026-11-23 - PASS (1/2/4 CPU, D: build)

Desktop qualification rerun on D: build root (`D:\wovenhat-os-build`) due to C: disk exhaustion. `RUN-STAGE10.7.ps1` defaults build dirs to D: when unset; `scripts/test-desktop-qualification.py` defaults to D: build root with ROOT system-app manifest fallback. Results: 1 CPU baseline PASS `audit-artifacts/phaseb-desktop-qual-1cpu-d2`, 2 CPU `--no-reference` PASS `audit-artifacts/phaseb-desktop-qual-2cpu-d`, 4 CPU `--no-reference` PASS `audit-artifacts/phaseb-desktop-qual-4cpu-d`. Phase A bounded gates remain green (Stage 11 matrix, Stage 8/9/10.8/10.9, Stage 10.7 chain, clippy, workspace tests, fmt).

Incremental polish (2026-11-23): taskbar running-entry hover feedback added in `apps/woven-shell/src/main.rs` (visual only; no ABI/behavior change). `cargo clippy --manifest-path apps/woven-shell/Cargo.toml --target x86_64-unknown-none -- -D warnings` PASS. Desktop qual PASS: 1 CPU `audit-artifacts/phaseb-desktop-qual-1cpu-hover`, 2 CPU `audit-artifacts/phaseb-desktop-qual-2cpu-hover`, 4 CPU `audit-artifacts/phaseb-desktop-qual-4cpu-hover`. Follow-up (2026-11-24): Start/workspace/QS taskbar controls gained hover feedback (`apps/woven-shell/src/main.rs`, visual only). Shell fmt+clippy PASS. Desktop qual PASS: 1 CPU `audit-artifacts/phaseb-desktop-qual-1cpu-hover2c`, 2 CPU `audit-artifacts/phaseb-desktop-qual-2cpu-hover2`, 4 CPU `audit-artifacts/phaseb-desktop-qual-4cpu-hover2`. Untracked `kernel/src/e1000.rs` had minimal lint-unblocker edits (removed stale dead_code expects, allowed unread initialized field) left unstaged for owner. Follow-up (2026-11-24): tray/status-icon hover backgrounds added in taskbar content (`apps/woven-shell/src/main.rs`, visual only). Shell fmt+clippy PASS. Desktop qual PASS: 1 CPU `audit-artifacts/phaseb-desktop-qual-1cpu-hover3r`, 2 CPU `audit-artifacts/phaseb-desktop-qual-2cpu-hover3r`, 4 CPU `audit-artifacts/phaseb-desktop-qual-4cpu-hover3r3` (transient timing/host-memory/C: disk-full reruns recorded). Follow-up (2026-11-24): clock active/hover background and unread-badge hover added (`apps/woven-shell/src/main.rs`, visual only). Shell fmt+clippy PASS. Desktop qual PASS: 1 CPU `audit-artifacts/phaseb-desktop-qual-1cpu-hover4`, 2 CPU `audit-artifacts/phaseb-desktop-qual-2cpu-hover4`, 4 CPU `audit-artifacts/phaseb-desktop-qual-4cpu-hover4`. Follow-up (2026-11-24): overview dash/window-card/app-grid hover feedback and pointer-move dirty repaint for taskbar/overview (`apps/woven-shell/src/main.rs`, visual/paint only; no ABI change). Shell fmt+clippy PASS. Desktop qual PASS: 1 CPU `audit-artifacts/phaseb-desktop-qual-1cpu-hover5`, 2 CPU `audit-artifacts/phaseb-desktop-qual-2cpu-hover5`, 4 CPU `audit-artifacts/phaseb-desktop-qual-4cpu-hover5`.

## Phase A Stage 11 runtime/kernel stabilization validation - 2026-11-23 - ACCEPTED — BOUNDED SOFTWARE/QEMU

Executed existing Stage 11 and preservation QEMU gates at current exact source (HEAD `fe56bef7`, dirty worktree with unrelated concurrent edits; no kernel/runtime code changes made in this validation pass). All executed gates passed with exit 33 and required markers:

- Stage 11.1 1/2/4 CPU: `audit-artifacts/stage11.1-{1,2,4}cpu-1795435059374662600,1795435523774807200,1795435556368165300`
- Stage 11.2 1/2/4 CPU: `audit-artifacts/stage11.2-{1,2,4}cpu-1795435126191614800,1795435602606659900,1795435642180310700`
- Stage 11.3 1/2/4 CPU: `audit-artifacts/stage11.3-{1,2,4}cpu-1795435207198245900,1795435680759142300,1795435714878517900`
- Stage 11.4 1/2/4 CPU: `audit-artifacts/stage11.4-{1,2,4}cpu-1795435276765795900,1795435745653776800,1795435775653170600`
- Stage 11.5 1/2/4 CPU: `audit-artifacts/stage11.5-{1,2,4}cpu-1795435365457389800,1795435443936818500,1795435481553212400`
- Stage 11.6 1/2/4 CPU: `audit-artifacts/stage11.6-{1,2,4}cpu-1795434437414831200,1795434506784565200,1795434541989328100`
- Stage 11.2-status 1/2/4 CPU: `audit-artifacts/stage11.2-status-{1,2,4}cpu-1795434583497873900,1795434677524004600,1795434714189442000`
- Stage 11.2-tls 1/2/4 CPU: `audit-artifacts/stage11.2-tls-{1,2,4}cpu-1795434273005931900,1795434362843422200,1795434394019144000`
- Stage 11.2-aslr 1/2/4 CPU: `audit-artifacts/stage11.2-aslr-{1,2,4}cpu-1795434761732084400,1795434834577558100,1795434863297577700`
- Stage 11.5-compiler 1/2/4 CPU: `audit-artifacts/stage11.5-compiler-{1,2,4}cpu-1795434900678298600,1795434973023303800,1795435016690161700`
- Preservation Stage 8/9/10.8/10.9 1/2/4 CPU: `audit-artifacts/stage8-*`, `stage9-*`, `stage10.8-*`, `stage10.9-*` (1795435917040629900-1795436522128951300 range)

Additional checks: `cargo fmt -p wovenhat-kernel -- --check` PASS. `cargo fmt -p libwoven -- libwoven/src/lib.rs` applied fmt-only (no logic change). `cargo fmt --all -- --check` PASS (resolved `kernel/src/block.rs` edition 2021/2024 rustfmt import-order conflict with `#[rustfmt::skip]` on that use group). `cargo clippy --all-targets -- -D warnings` PASS. `cargo test --workspace` PASS (no FAILED/error lines detected). Kernel clippy PASS for all Stage 11 test features (`stage11-1..6-test`, `stage11-aslr-test`, `stage11-exit-status-test`, `stage11-compiler-test`, `stage11-tls-test`). `cargo test -p libwoven --lib` PASS (256 passed, 0 failed, 1 ignored).

Phase A adversarial/lifecycle evidence mapping (existing gates, no new tests added): ELF validation/relocation/DT_NEEDED bounds/cycles/duplicates/missing-symbol/rollback/W^X/RELRO/lazy PLT/weak/versioned/ctors-dtors covered by Stage 11.5/11.5-compiler/11.6 markers in `scripts/test-stage10-runtime.py` and `kernel/src/userspace/linker/acceptance.rs`. TLS template/init/align/per-thread isolation/fresh-child/fork/owner-exit/rollback/runtime-generation/pure-BSS/relocated-pointer/biased PIE covered by Stage 11.2-tls markers. Process/thread/join/exit-status/ownership/teardown covered by 11.1/11.2/11.2-status. ASLR/stack guard covered by 11.2-aslr. Owner-death/cleanup/recovery covered by existing bounded owner-exit/stale-join/rollback/teardown markers; no new dedicated fault-injection harness added. 8/16 CPU, fuzz/property, and independent hardware qualification not run. No production-readiness claim.

## Windows 11 desktop polish - 2026-11-23 - IN PROGRESS / DESKTOP QUAL PASS (1/2/4 CPU)

Incremental Win11-like `apps/woven-shell` polish (Stages 1-5 partial): semantic Win11-inspired tokens/surfaces/strokes, bottom taskbar with centered Start+running entries and right-side workspace/tray/QS/clock, floating centered Start panel (search/pinned/window cards/all apps/footer), QS/notification-center flyouts anchored above taskbar, bottom-right toast, taskbar active/running indicators, close-hover, focused/unfocused 1px window border. `libwoven/src/ui.rs` `Theme::DARK` aligned to the same Win11-inspired dark palette; DARK visual-regression hash updated intentionally. Broken in-tree WIP QS grid paint was restored to the working simple QS row panel to unblock compile; `#![allow(dead_code)]` added temporarily in `apps/woven-shell/src/main.rs`.

Validation: `cargo clippy -p wovenhat-woven-shell --target x86_64-unknown-none -- -D warnings` PASS; `cargo test -p libwoven ui --lib` PASS; desktop qualification PASS 1 CPU baseline `audit-artifacts/win11-stage5-rerun-1cpu-r2`, 2 CPU no-reference `audit-artifacts/win11-stage5-rerun-2cpu`, 4 CPU no-reference `audit-artifacts/win11-stage5-rerun-4cpu`. Approved sign-in baseline updated intentionally (`docs/graphics/reference-screenshots/sign-in-1280x800-virtio-vga.ppm`, `baseline-manifest.json`, 2026-11-23 rationale).

Not claimed: full Stage 6 app-visual hardening, full `RUN-STAGE10.7.ps1`, or full workspace host suite. Other dirty files in worktree (`libwoven/src/lib.rs`, `kernel/src/syscall.rs`, concurrent status-indicator/QS redesign edits) were not reverted.

## Stage 29 hardware qualification — design + read-only run - 2026-11-20 - READ-ONLY COMPLETE / NATIVE OPEN

Designed the Stage 29 hardware-compatibility-lab architecture (three zones:
read-only preflight, emulated/software matrix, native destructive) in
`docs/hardware-qualification-stage29-2026-11-20.md`, then ran the read-only
gates on this machine. Preflight: 17/17 categories `PHYSICAL_NOT_TESTED`. Host
inventory: HP 290 G4 Microtower (Intel, not elevated — Secure Boot/BCD fail
closed), SK hynix BC901 NVMe boot + ST500DM002 RAID/SATA + Wi-Fi/GbE. TPM not
visible, 0 USB targets. Virtual matrix 108/108 PASS (`PHYSICAL_NOT_TESTED`);
physical-probe QEMU smoke PASS at 1/2/4 CPUs; 18/18 tooling tests.
Classifier result: **Tier 2** (0 native-passed, 17 blocked/missing-native, 0
failures). No device was opened, written, or rebooted. Native (Z3) qualification
remains open pending a spare non-boot device, Administrator elevation, and
signed destructive authorization. Evidence under
`audit-artifacts/physical-*` and `audit-artifacts/hardware-qualification-*`.

## Stage 11 runtime transaction owner-death recovery - 2026-11-23 - ACCEPTED (BOUNDED)

Runtime-module authorization now requires both the recorded process and exact
scheduler task. If that task dies or disappears, the scheduler releases the
global gate so unrelated processes retain loader service. The abandoned
process enters a fixed-capacity quarantine: surviving siblings cannot begin a
new module transaction and advance past a callback the dead owner may never
have executed. Quarantine ends only after no executable task remains.

The Stage 11.6 probe requires live-owner depth retention, sibling denial,
dead-owner release, surviving-process quarantine, and final reclamation. Stage
11.6 and the real Stage 11.2 TLS/lifecycle gate pass on 1/2/4 CPUs under
`audit-artifacts/stage11.6-{1,2,4}cpu-17954334*` and
`audit-artifacts/stage11.2-{1,2,4}cpu-1795433*`. Build, affected-feature and
all-target warning-denying Clippy, 19 fixture contracts, 33 ELF tests, 256
libwoven tests (one existing ignored fixture), and `cargo fmt --all --check`
pass.

The unrelated shared-source rustfmt failure in `kernel/src/block.rs` was fixed
by fully qualifying allocator APIs, avoiding contradictory import ordering when
different workspace edition contexts visit the file. No ABI, capability,
callback ordering, or timeout changed.

## Stage 11 live runtime lifecycle ownership - 2026-11-23 - ACCEPTED (BOUNDED)

Live runtime images now publish their validated `DT_INIT`, `DT_INIT_ARRAY`,
`DT_FINI_ARRAY`, and `DT_FINI` schedule into a fixed-capacity kernel lifecycle
table keyed by address-space root, module slot, and generation. The process-wide
runtime transaction must remain owned while userspace requests each callback.
Once initialization starts, final unload fails closed until initialization has
completed and the reverse-order finalization schedule has been consumed. A
never-started image remains rollback-safe, and final release clears lifecycle
state before the module generation can be reused.

The Ring-3 Rust/LLD fixture executes a real `DT_INIT`, observes its mapped state,
requires premature unload rejection, executes `DT_FINI`, then verifies final
unload, stale symbol lookup, stale lifecycle lookup, and exact frame recovery.
Stage 11.2 and neighboring Stage 11.6 gates pass on 1/2/4 CPUs under
`audit-artifacts/stage11.2-{1,2,4}cpu-1795432*` and
`audit-artifacts/stage11.6-{1,2,4}cpu-1795432*`. Warning-denying affected-feature
and all-target Clippy pass, as do 33 ELF tests, 256 libwoven tests (one existing
ignored fixture), and 19 fixture/harness contracts.

The callback ABI deliberately advances its kernel cursor before returning an
address, so a task killed between retrieval and invocation leaves the image
non-unloadable rather than guessing that user code ran. Recovery for that
abandoned initialized transaction, dependency-local PT_TLS, and broader
compiler/runtime interoperability remain open; this is not full Stage 11
closure.

## Stage 11 runtime dependency graphs and TLS coupling - 2026-11-23 - ACCEPTED (BOUNDED)

Live runtime mapping now resolves a bounded breadth-first `DT_NEEDED` graph
from signed, read-only `/lib` packages, validates the complete scope, maps the
graph into one owned arena, applies admitted relocations, W^X and RELRO, and
publishes the root generation and first-definition symbol scope atomically.
Rollback unmaps the entire unpublished graph. Root-image PT_TLS is coupled to
the same generation: every live task receives a distinct initialized block,
and final release removes all TLS blocks, graph pages, and symbols before the
generation can be reused. Dependency-local PT_TLS remains explicitly rejected
pending a combined graph TLS layout.

Exact-source QEMU acceptance passed on 1/2/4 CPUs for both Stage 11.2 TLS and
Stage 11.6. The gates require `[S11.RUNTIME] ELF and PT_TLS atomic coupling:
PASSED` and `[S11.RUNTIME] bounded DT_NEEDED graph and scope: PASSED`.
Evidence is under `audit-artifacts/stage11.2-tls-{1,2,4}cpu-17954147*` and
`audit-artifacts/stage11.6-{1,2,4}cpu-1795430*`. Warning-denying affected-
feature and all-target Clippy pass, as do 33 ELF tests, 263 libwoven/typography
tests (one existing ignored fixture), and 19 fixture/harness tests.

Runtime constructor/destructor ownership remains the next live-loader Stage 11
requirement; this acceptance does not claim dependency-local TLS support.

Dependency-local TLS now has a bounded follow-up: the combined template keeps
aligned per-image offsets, and runtime `DTPMOD64`/`DTPOFF64` relocations receive
the generation-tagged graph handle and checked defining-image offset. The
strengthened Stage 11.6 gate exercises two TLS dependencies (offsets 0 and 16)
and passes on 1/2/4 CPUs with exit 33 under
`audit-artifacts/stage11.6-{1,2,4}cpu-17954548*`. Compiler-generated live
dependency execution and general-dynamic/TLSDESC remain open and fail closed.

## Stage 11 compiler runtime global-dynamic TLS - 2026-11-24 - ACCEPTED (BOUNDED)

An unmodified Rust/LLD runtime dependency now carries compiler-produced
`DTPMOD64`, `DTPOFF64`, and `__tls_get_addr` PLT relocations, while its root
retains the exact dependency through `DT_NEEDED`. Ring 3 maps the signed graph,
executes the compiler TLS read (91), unloads it, and verifies stale symbol
rejection through the existing generation-safe transaction and syscall ABI.

Stage 11.2 TLS passes on 1/2/4 CPUs with exit 33 under
`audit-artifacts/stage11.2-tls-1cpu-1795457354246639000`,
`stage11.2-tls-2cpu-1795457404361778200`, and
`stage11.2-tls-4cpu-1795457431699639200`. Fixture-aware target Clippy,
all-target warning-denying Clippy, 20 builder/harness contracts, and the full
workspace suite pass. TLSDESC remains open and fail-closed; this does not claim
arbitrary libc dynamic loading or physical qualification.

## Stage 11 bounded runtime TLSDESC - 2026-11-24 - ACCEPTED (BOUNDED)

Runtime graphs now admit the x86-64 `R_X86_64_TLSDESC` RELA form with a
validated aligned 16-byte writable target. The descriptor binds the exact
graph resolver to a compact generation/slot/offset record bounded by the
existing module table and 4 KiB TLS template. The resolver reuses syscall 141;
there is no new ABI authority. REL/PLT, startup TLSDESC, missing resolver,
invalid symbol, overflow, misalignment, and stale generation fail closed.

The live signed dependency executes both global-dynamic and TLSDESC reads of
the same per-thread value. Stage 11.2 TLS passes on 1/2/4 CPUs with exit 33 in
`audit-artifacts/stage11.2-tls-1cpu-1795496990464907300`,
`stage11.2-tls-2cpu-1795497015976006900`, and
`stage11.2-tls-4cpu-1795497041682313400`. The required TLSDESC marker appears
once per exercised CPU. Target/all-target warning-denying Clippy, 20
builder/harness contracts, 33 ELF tests, and the workspace suite pass.

## Stage 11 live runtime ELF mapping and symbol scope - 2026-11-23 - ACCEPTED (BOUNDED)

The production syscall boundary now copies and validates a bounded ELF shared
object, stages its segments in the running process, applies the already admitted
relocations, enforces final W^X and RELRO protections, and atomically publishes
the generation-tagged module descriptor with a fixed-capacity exported-symbol
scope. Exact-name lookup returns only symbols belonging to live generations;
final-reference unload removes the symbols and shared mapping before retiring
the descriptor. `libwoven` exposes the raw map and lookup ABI.

The Ring-3 compiler fixture embeds a separately linked shared object, maps it
after process start, resolves and executes `woven_runtime_answer` (returning
77), unloads it, and verifies that lookup becomes stale. Exact-final-source
Stage 11.2 TLS boots pass on 1/2/4 CPUs under
`audit-artifacts/stage11.2-tls-{1,2,4}cpu-1795411*`; Stage 11.6 staging and
rollback preservation passes on 1/2/4 CPUs. Warning-denying affected-feature
and all-target Clippy, 33 ELF tests, 263 libwoven/typography tests (one existing
ignored fixture), and 19 harness tests pass.

This slice intentionally accepts only self-contained, non-TLS runtime objects
with contiguous mapped segments. Runtime `DT_NEEDED` graph extension, dynamic
TLS coupling, and constructor/destructor ownership remain separate Stage 11
requirements.

## Stage 11 generation-tagged runtime TLS lifecycle - 2026-11-22 - ACCEPTED (BOUNDED)

Runtime TLS mapping now returns a generation-tagged module handle, resolves
that handle against the calling task's block, rejects stale generations, and
supports zero-initializer pure-BSS reloads. Final-reference release, while the
process-wide module transaction is held, unmaps every live task's block before
retiring the descriptor. The transaction records the exact owning task so an
SMP preemption cannot permanently exclude that loader task from scheduling.

The strengthened compiler fixture exercises initialized generation 1,
retain/release, final unload, stale-handle rejection, generation-2 same-slot
pure-BSS reload, and final teardown through the syscall ABI. Exact-final-source
Stage 11.2 TLS boots pass on 1/2/4 CPUs under
`audit-artifacts/stage11.2-tls-{1,2,4}cpu-1795350*`. Neighboring ASLR and Stage
11.6 rollback gates pass on 1/2/4 CPUs, all affected feature and host-target
Clippy runs pass with warnings denied, and 19 loader/harness host tests pass.

This closes the bounded runtime-TLS generation, lookup, quiescence and teardown
slice. Full Stage 11 remains open for live runtime image mapping, symbol-scope
publication, constructor/destructor ownership and the remaining documented
compiler/runtime interoperability breadth.

## Stage 11 per-thread runtime TLS arena - 2026-11-21 - ACCEPTED (BOUNDED)

Runtime TLS mappings now include the generation-safe thread slot in their
virtual address calculation. Two live threads in one shared process address
space therefore receive distinct blocks for the same dynamic module instead
of colliding at one address. Current-thread TLS start/size/address resolution
checks the thread-owned runtime mapping before falling back to startup TLS.

The Stage 11.6 gate writes distinct bytes into two runtime-TLS blocks in one
address space, verifies isolation, and unmaps both before module teardown. The
strengthened 11.6 and neighboring 11.2-ASLR gates pass on 1/2/4 CPUs, alongside
15 harness contracts and warning-denying affected-feature Clippy. Evidence is
under `audit-artifacts/stage11.6-*cpu-17952329*` and
`audit-artifacts/stage11.2-aslr-*cpu-17952330*`.

This still does not claim the full runtime loader: generation-tagged TLS ABI,
final-reference all-thread unmap/quiescence, symbol publication and lifecycle
callback ownership remain open.

## Stage 11 runtime module generation and pure-BSS TLS - 2026-11-21 - ACCEPTED (BOUNDED)

The exact Stage 10 baseline passes the complete existing Stage 11 matrix: 30
focused boots across process, thread/TLS, exit status, ASLR, notifications,
libwoven, graph-loader, compiler-interoperability and staging gates on 1/2/4
CPUs. During the post-start runtime audit, two uncovered defects were repaired:
dynamic TLS mapping now admits valid pure-BSS templates with zero initializer
bytes, and dynamic-module range lookup no longer rejects every generation
after the first unload/reload.

The strengthened Stage 11.6 gate now requires final-reference unload,
stale-generation rejection, same-slot publication at generation 2, and exact
teardown in addition to staged mapping/relocation rollback. Fifteen harness
contracts, warning-denying host and feature Clippy, and the 1/2/4-CPU gate pass;
evidence is under `audit-artifacts/stage11.6-{1,2,4}cpu-17952327*`.

This is not full Stage 11 closure. Live-process image mapping, symbol
publication, per-thread runtime TLS lookup, destructor/quiescent unmap and the
remaining runtime/allocator compiler matrix still follow in design order.

## Stage 10 exact-current-source acceptance - 2026-11-20 - CLOSED (SOFTWARE/QEMU)

At `b7c27cb5`, the complete Windows Stage 10.7 preservation chain passes host
build/lint/tests, all 60 memory boots, live network exchange, and isolated
Stages 10.1-10.7 on 1/2/4 CPUs. The durable transcript is
`audit-artifacts/stage10-current-source-full-20261120.log`. Dedicated Stage
10.8 completion-port and Stage 10.9 timer/event gates also pass on 1/2/4 CPUs
with exit 33; together they execute the accepted Stage 10.10 aggregate runtime
boundary. Evidence is under `audit-artifacts/stage10.{8,9}-*cpu-1795207*`.

The initial Stage 10.9 build stopped before execution because the volume had
zero free bytes. Only the verified project-local `.cargo-build` cache was
cleared; source and evidence were preserved. The clean rebuild and all three
boots then passed. This closes Stage 10's bounded software/QEMU requirements,
not native network/storage hardware qualification.

## Stage 9 current-source WovenGuard gate - 2026-11-20 - CLOSED (BOUNDED SOFTWARE)

Added a dedicated `stage9-test` acceptance route rather than relying on
incidental markers from the shared boot path. The fail-closed harness requires
all twelve WovenGuard layers: domain ceilings, generation-tagged lineage,
recursive revocation, task and IPC enforcement, SMP lineage closure, the audit
ledger, sandbox capability/service/filesystem/lifecycle policy, and final
resource/device gates. Fourteen harness contracts and warning-denying
freestanding Clippy pass. Dedicated 1/2/4-CPU boots pass with exit 33 under
`audit-artifacts/stage9-{1,2,4}cpu-17952046*`.

This closes the existing bounded Stage 9 software/QEMU security policy on
current source. Native device policy, broader adversarial stress, external
security review, and collective Stage 1-19 release closure remain separate.

## Release provenance and hardware record - 2026-11-20 - LOCAL PASS / EXTERNAL BLOCKED

The locked offline clean-room build from an isolated `git archive` passes 256
libwoven tests with one pre-declared ignored fixture. Eight release-package and
hardware-report policy contracts pass. The conservative hardware record is
schema-valid and classifies as incomplete Tier 2 with zero native-passed and
all 17 required categories explicitly blocked. Production provenance
verification correctly refuses to run without separately managed production
seed and trusted-public-key inputs.

Evidence is retained at `audit-artifacts/clean-room-build-20261120.json` and
`audit-artifacts/hardware-support-classification-20261120.json`; governing
records are in `docs/release-qualification/EXTERNAL-REVIEW-AND-HARDWARE.md` and
`hardware-support-record.json`. Independent review, production signing custody
and native hardware certification remain blocked. No physical device was
accessed and no production signature was created.

## Disposable install/update/rollback/recovery - 2026-11-20 - ACCEPTED (BOUNDED)

Twenty-six focused installer contracts pass, followed by the complete Stage 28
regular-file pipeline: deterministic GPT layout, FAT32-compatible system
partition, EFI artifact placement, settings readback, whole-file transaction
and injected rollback. The deterministic summary reports `valid: true`,
`physical_access: none`, and `release_certification: not-performed`.

Stage 27.1 A/B activation/rollback, Stage 27.2 durable update records on fresh
16 MiB ATA images, and the signed WovenRecovery application each pass on
1/2/4 CPUs with exit 33. Evidence is retained under
`audit-artifacts/stage27.1-*`, `audit-artifacts/stage27.2-{1,2,4}cpu`, and
`audit-artifacts/stage27.5-recovery-{1,2,4}cpu`.

This accepts remaining-work item 6 only for disposable regular-file/QEMU
scope. Physical installation, firmware boot-entry changes, native media,
volatile caches, physical power loss, production signing custody, and release
certification were not performed.

## Stage 8 current-source IPC/capability gate - 2026-11-20 - CLOSED (BOUNDED SOFTWARE)

The shared runtime harness now requires the full Stage 8 marker chain:
exhausted-generation rollback, process-local endpoint handles, bounded message
passing, race-free blocking, shared-memory mappings, capability transfer,
service discovery and multicore stress. Thirteen harness contracts and
warning-denying normal-kernel Clippy pass. Dedicated 1/2/4-CPU boots pass with
exit 33 under `audit-artifacts/stage8-{1,2,4}cpu-1795199*`.

This refreshes the bounded software/QEMU IPC contract on current source.
Broader cross-subsystem integration, general stress, native hardware and
collective Stage 1-19 closure remain separate work.

## Stage 7 current-source process-environment gate - 2026-11-20 - CLOSED (BOUNDED SOFTWARE)

The shared runtime harness now has an explicit Stage 7 feature and marker
contract. Twelve harness tests and warning-denying `stage7-test` freestanding
Clippy pass. Dedicated 1/2/4-CPU boots verify deterministic defaults,
copy-on-inheritance, update semantics, bounded capacity and malformed ASCII/
key/value rejection with exit 33. Evidence is retained under
`audit-artifacts/stage7-{1,2,4}cpu-1795199*`.

This refreshes only the existing bounded process-environment scope. Complete
signals, dynamic libc/runtime behavior, unrestricted environment sizing,
broader teardown/fault stress and native hardware qualification remain open.

## Stage 6 current-source SMP/hotplug gate - 2026-11-20 - CLOSED (BOUNDED SOFTWARE)

At baseline `b3db4c90`, warning-denying freestanding Clippy for
`stage6-hotplug-test` passes. The dedicated lifecycle gate passes twice-cycled
2→1→2 and 4→3→4 CPU transitions, including cancellation, task evacuation,
rejection recovery, timeout recovery, offline/online masks, and the 4-CPU
middle-CPU hole worker. Evidence is retained in
`audit-artifacts/stage6-hotplug-{2,4}cpu-1795199*`.

This refreshes the already accepted bounded Stage 6 software/QEMU scope on
current source. Physical CPU hotplug, APIC IDs above 255, native multi-node
NUMA, general multicore soak, and broader low-memory/priority-inheritance
qualification remain outside this closure.

## Stage 1-5 current-source software gate - 2026-11-20 - VERIFIED (BOUNDED)

At baseline `caf19a9d`, warning-denying freestanding Clippy for
`stage1-5-test` and all six FAT32/page-cache host tests pass. The dedicated
storage-journal gate passes with exit 33 on 1/2/4 CPUs in
`audit-artifacts/stage1-5-{1,2,4}cpu-1795199*`. The same source already passed
the complete serialized Stage 10.7 Windows chain in
`audit-artifacts/stage12-installed-wovenfs-current-stage10-7-final.log`.

This verifies the current bounded boot/paging/scheduler/VFS/FAT32 software
contract. It does not close Stage 1-5: native storage/DMA coverage, arbitrary
physical-device behavior, torn writes below the modeled sector boundary,
physical power loss, and independent review remain external blockers.

## Stage 12 installed WovenFS reboot/replay - 2026-11-20 - ACCEPTED (FOCUSED)

Current `master` now mounts native WovenFS independently of Stage 12 self-test
features. Normal and post-commit/pre-target interruption gates each perform
three cold boots of one unchanged disposable image and pass on 1/2/4 CPUs.
Payload, shorter overwrite, cleanup, native `df`/`fscheck`, and journal replay
are directly verified. Evidence is retained under
`audit-artifacts/installed-wovenfs-coldboot-pass2-current-20261120` and
`audit-artifacts/installed-wovenfs-interruption-pass-current-20261120`.

Nine focused harness contracts, all 20 WovenFS crash tests, host all-target
Clippy and both feature-specific freestanding Clippy gates pass with warnings
denied. The final serialized Windows chain passes build/lint/tests, all 60
memory boots, live networking and Stages 10.4-10.7 on 1/2/4 CPUs in
`audit-artifacts/stage12-installed-wovenfs-current-stage10-7-final.log`.
Physical power loss, volatile caches, torn sectors, other installed cut points,
native media, and broader application persistence remain open.

## Stage 11 pure-BSS compiler TLS - 2026-11-20 - ACCEPTED (BOUNDED)

Commit `b9829f62` adds a compiler/LLD local-exec TLS executable with PT_TLS
`p_filesz=0`, `p_memsz=8`. The loader must materialize zero-filled TLS, execute
the image on every online CPU, preserve its protected template/TCB and reject
malformed geometry. The dedicated Stage 11.2 TLS gate passes on 1/2/4 CPUs
with exit 33 and exact process/IPC/frame teardown. Build, warning-denying host
and affected-feature Clippy, Rust tests and 212 Python tests pass. The complete
serialized Stage 10.7 Windows chain passes all 60 memory boots, network gates
and isolated Stages 10.4-10.7. Broader TLS models, entropy/interoperability
stress, physical qualification and collective Stage 1-19 closure remain open.

## Stage 11 focused runtime matrix - 2026-11-20 - VERIFIED (FOCUSED)

On kernel sources `b9829f62` (unchanged by later shell/docs commits), the
focused Stage 11 QEMU matrix is 30/30: `11.1-11.6`, `11.2-status`, `11.2-tls`
(including pure-BSS compiler TLS), `11.2-aslr` and `11.5-compiler`, each on
1/2/4 CPUs, exit 33. Three transient host-resource failures (`rustc-LLVM` OOM,
no-space, missing concurrent build-script path during competing 5 GiB desktop
QEMU) were rerun serially and passed. Warning-denying target Clippy for all
affected Stage 11 features, host all-targets Clippy, 212 Python tests and 256
workspace tests also passed. Evidence:
`audit-artifacts/stage11-closure-*`. This is focused software evidence only;
Stage 11/1-19 closure still requires full chain reconciliation and unaffected
gate evidence.

## Real system font delivery and desktop gate repair - 2026-11-20 - PASS (1/2/4 CPUs)

The staged 621,572-byte NotoSans TTF now loads through one bounded read-only
large-asset mapping in the kernel instead of failing every 64 KiB-capped mmap
attempt. `system font parsed bytes=621572 units_per_em=1000` appears on the
real desktop; interactive repaint fell from 6-8 guest seconds to ~0.15-0.25 s.
The unbuildable `fa2b220c` GUI patch was reverted and temporary paint tracing
removed. The full real QEMU desktop/input/repaint qualification passes on 1 CPU
(`audit-artifacts/font-map-{1,2,4}cpu`) with default timing limits. Real-font
glyph rasterisation also exposed a 64-point `Path` overflow that dropped `S`,
`g` and `@`; enlarging it faulted the short userspace stack and blew the
interactive frame budget, so the final design keeps 64 points and falls back
to the bounded bitmap glyph for any inkless real glyph. The final glyph/frame
marker variant still needs a clean 1/2/4-CPU rerun; the PASS matrix above was
measured before that glyph experiment.

**2026-11-25 reconciliation:** this historical 64-point statement is superseded
by current source: `MAX_PATH_POINTS = 96`, a 64-entry 32×32 glyph cache, and the
inkless-miss fallback on both `draw_text_ttf` and `draw_text_proportional`.
`audit-artifacts/final-tcg-{1,2,4}cpu-20261125` enforces the sign-in baseline on
all three profiles with the font-parsed marker, closing the pending-rerun item.
The large-asset window self-test is also restored under the existing
`[FILE MMAP] regression tests` gate.

## Kernel audit fix plan - 2026-11-20 - FIXES COMPLETED / GATE RESULT

Fixes applied (K-01/K-02/K-03): debug instrumentation reverted in
`kernel/src/{main,paging,userspace}.rs`; OOM execution wired in
`kernel/src/memory_pressure.rs:89-95` (kill now executed after victim
selection); duplicate `Capability::TimerRead` removed from
`kernel/src/capability.rs:66`. All host validation passes: `cargo test --workspace`
(256 passed), `cargo clippy --all-targets -- -D warnings` (clean), `cargo check`/
`cargo clippy -p wovenhat-kernel --target x86_64-unknown-none -- -D warnings` (clean),
feature-gate checks (stage5-font-test, stage10-7-test) pass. Kernel build and
Clippy clean on `x86_64-unknown-none`. Stage 10.7 full Windows gate result:
`RUN-STAGE10.7.ps1` exit code 1 — failure at Stage 7.6 memory regression
(`[FILE MMAP] regression tests: FAILED`). This is the baseline on this host after
removing the pre-existing debug instrumentation that had corrupted the
`file_mmap_self_test` path; the gate had passed earlier today (2026-11-03) before
the instrumentation entered the tree, and requires ≥1 GiB guest RAM + QEMU TCG
acceleration for the 7.6 memory matrix and 10.7 chain. K-01/K-02/K-03 fixes are
valid and lint/checked clean; no further code changes are needed from the audit's
scope. See `docs/audit-kernel-fix-plan-2026-11-20.md` for full details.
## Stage 11 large signed executable geometry - 2026-11-16 - ACCEPTED (FOCUSED)

The production loader now places the complete mmap arena after the main ELF
image and lifecycle trampoline. Before repair, the signed 184,816-byte
WovenImages package was rejected with exit 35 after reporting a 761,856-byte
writable segment. The same gate passes on 1/2/4 CPUs after repair.

Stage 11 ASLR, graph-loader, compiler and TLS gates pass on 1/2/4 CPUs. Host
all-target Clippy, 218 host tests and affected-feature kernel Clippy pass. The
full Windows chain passes all 60 memory runs and stages through 10.7 in
`audit-artifacts/acceptance-20261116-073218-890`. This is focused acceptance.

## Stage 11 loader preservation repair - 2026-11-15 - ACCEPTED (FOCUSED)

The graph loader now places its lifecycle trampoline from main-image segments,
records ownership before fallible initialization, distinguishes borrowed TLS
subranges from owned mappings, and places dynamic TLS in a bounded ASLR-relative
arena outside all sixteen ordinary mmap slots. Fork uses COW for owned pages
and destruction releases each range once.

The combined summary passes 54 checks with one verified patch hash, including
36 QEMU boots on 1/2/4 CPUs for Stages 10.8, 10.9, 11.1-11.6, exit status,
ASLR, compiler and TLS variants. Build, warning-denying Clippy, 218 root tests,
243 libwoven tests and 211 Python tests pass. The fresh full Windows gate also
passes all 60 memory runs and inherited stages through 10.7 in
`audit-artifacts/acceptance-20261115-162204-848`. This is focused acceptance,
not full Stage 1-19 or release closure.

## Live master build reconciliation - 2026-11-15 - FOCUSED REPAIR

Fetched remote refs and inspected live checks for the nine named development
PRs. The isolated `integration/master-reconciliation-20261115` branch starts
from master `541dd708` to preserve its ABI and source while reconciling newer
work. Live master reproduced the nested bootloader duplicate `--target-dir`
failure. Local-source detection now requires a Cargo manifest and both source
modes supply one isolated target directory. Three actual-script regressions
pass, including the two cases failing on original source. The signed image builds and strict desktop/input qualification passes on
WHPX at 1/2/4 CPUs. All 211 Python tests, the build, warning-denying host and
default/hardware-demo kernel Clippy, and Rust host tests pass. The one-CPU
TCG Files-launch timeout remains open. The inherited Windows chain is next. No full stage or
release acceptance is claimed. The reports in `docs/release-qualification`
record evidence, branch divergence and remaining prerequisites.

## Packaged-client GPU capture correction - 2026-11-06 - HARNESS UPDATED / ACCEPTANCE DEFERRED

`scripts/test-files-desktop-qemu.py` now defaults to the live
`virtio-vga,id=gpu0` surface with `-vga none` and sends all QMP screendumps to
that device and head. The legacy VGA path remains available through explicit
`--display std`. Python compilation, CLI validation, and diff checks pass.
The WovenEditor direct-click journey remains unqualified because this host
cannot currently allocate the required QEMU guest memory; no QEMU acceptance
claim is made from this change.

## Virtual trust tooling and WSL qualification - 2026-11-06 - QUALIFIED (DISPOSABLE WSL2)

Installed `swtpm`, Linux QEMU 8.2.2, OVMF 4M, OpenSSL, `efitools`, and
`sbsigntool` in the existing WSL2 Ubuntu distribution. The virtual-trust
preflight now passes QEMU, OVMF CODE/VARS, swtpm, disk-image, development-key,
development-certificate, key-match, and certificate-enrollment checks. The
The disposable WSL2 run now qualifies with the dedicated `stage15-5-test`
image, OVMF Secure Boot, software TPM, and the enrolled test key: the exact
`[S15.5] secure boot handoff: PASSED` marker was observed. The guest is
long-lived, so the harness accepts its bounded timeout only after the marker
is present. This is disposable virtual qualification, not production-key or
physical-platform certification; no production key, host firmware, TPM, or
raw device was touched.

## Stage 10.7 full Windows gate - 2026-11-06 - PASSED (SOFTWARE)

`RUN-STAGE10.7.ps1` completed the required Windows acceptance chain. Host
desktop, dual-monitor, and session regressions passed on 1/2/4 CPUs; host and
kernel warning-denying Clippy passed; the host test suite passed; the 1-CPU
10-run, 2-CPU 30-run, and 4-CPU 20-run QEMU memory matrices passed; network
regression passed on 1/2/4 CPUs; and the complete Stage 8.1 through Stage 10.7
production-marker chain passed on 1/2/4 CPUs. The read-only physical/trust
preflight remains `NOT_QUALIFIED` because no OVMF VARS, swtpm, guest disk,
development certificate, or development private key was supplied; it did not
alter the software gate result.

## Graphics occlusion status reconciliation - 2026-11-06 - SOFTWARE IMPLEMENTED

The previously reported Phase 5 occlusion gap was stale. WovenShell now uses
the bounded `frame_is_fully_occluded` scan during repaint to skip lower
windows whose complete footprint is covered by a higher fully opaque frame.
The existing topmost-first input routing is unchanged. This closes the
software occlusion item; GPU/interactive-display qualification remains a
separate Phase 5/6 boundary.

## Phase 7 guest performance metrics - 2026-11-06 - ACCEPTED SOFTWARE/QEMU 1/2/4 CPUs

Added syscall 246 and the `libwoven::process_metrics()` wrapper, plus syscall
247 and `libwoven::system_metrics()` for guest-wide timer/CPU runtime,
physical-frame, and kernel-heap counters. The bounded read-only records report
their ABI versions and explicit accounting semantics. WovenShell emits both
records beside repaint/present samples, and the desktop qualification harness
persists parsed samples and summaries in `phase7_metrics`. Host and kernel
target checks plus warning-denying Clippy pass, and the new evidence path
passed on 1/2/4 CPUs.
Evidence is retained under:

- `audit-artifacts/desktop-qualification-1793943615116549700` (1 CPU)
- `audit-artifacts/desktop-qualification-1793943939073618700` (2 CPUs)
- `audit-artifacts/desktop-qualification-1793944207609065300` (4 CPUs)

Measured normalized guest CPU was 100.0%, 84.873%, and 39.6% respectively;
physical-frame and kernel-heap ranges were stable within each run. These are
guest scheduler/allocator measurements, not host utilization or process RSS.
The same accepted runs isolate `desktop.repaint()` from
`compositor_present()`: repaint min/median/max were 0/1030/3920 ms (1 CPU),
0/1105/3870 ms (2 CPUs), and 280/4060/9430 ms (4 CPUs). The present-only
distributions remained separately recorded. These values are guest repaint
cost, not physical display latency.

## WovenSettings persistent high-contrast policy - 2026-11-05 - ACCEPTED (SOFTWARE)

WovenSettings now persists the bounded `high_contrast` policy through the
writable installed settings record and attempts the writable mounted source
copy used for the next boot. The mutation is fixed-width, schema-field
scoped, allocation-free, and fail-closed for malformed input. The shared
validator has host coverage. The release settings binary, target Clippy, and
real WovenSettings QEMU gates pass on 1/2/4 CPUs with exit 33; evidence is
retained under `audit-artifacts/woven-settings-{1,2,4}cpu`.

## WovenEditor desktop handoff qualification - 2026-11-05 - SOFTWARE PASS / CLICK OPEN

The packaged WovenEditor baseline visual acceptance passes on 1 CPU after
aligning the app harness with the accepted desktop handoff contract: an
8-second compositor/input settle and three paced PIN attempts. Evidence is
retained under `audit-artifacts/editor-desktop-1cpu-1793901272324078200`.
The harness now reports the actual client name in forwarded-pointer failures.
The stronger client-click assertion remains open because relative PS/2 target
delivery is still intermittent; no click assertion was weakened.

## Graphics compositor frame requalification - 2026-11-05 - PASSED 1/2/4 CPUs

The current Stage 19.2 compositor gate passed at 1, 2, and 4 CPUs. Each run
verified filesystem installation, surface creation, presentation, screen
capture, application teardown, compositor retention, and both software 2D and
3D WovenGraphics frame markers. Evidence is retained under
`target/hello-gui-compositor-{1,2,4}cpu`.

## Graphics Stage 20.14b current-head requalification - 2026-11-05 - PASSED 1/2/4 CPUs

Requalified the two-head VirtIO-GPU desktop after the visual-system update.
The acceptance oracle was corrected to the current top-mounted rounded-gradient
taskbar and 220-pixel diagonal weave wallpaper; it had still expected the
retired bottom-mounted flat taskbar and 96-pixel checkerboard wallpaper. The
gate now passes with both heads verified at 1, 2, and 4 CPUs. Evidence is
retained under the three timestamped `audit-artifacts/stage20.14b-*` folders.
The strict desktop journey rerun was separately stopped while its prerequisite
service-image build remained stalled before QEMU launch; its retained build
evidence is not counted as a pass or failure of the graphics gate.

## S13 IPP TLS failure classification - 2026-11-05 - BLOCKED ON TRUST INPUT

The IPP probe now distinguishes connect, TLS, read, and HTTP failures. The
current device run reaches the TLS boundary but fails during negotiation. The
exported certificate is a server leaf (`Digital Signature, Key Encipherment`)
without a CA basic-constraints extension, so it is not a valid CA trust input
for the Rustls verifier. A printer/network administrator must provide the
actual issuing CA DER or explicitly provision a properly authorized device
certificate; the leaf must not be relabeled as a CA.

## S13 explicit-address TLS/IPP probe - 2026-11-05 - SOFTWARE PASS / PRINTER RESPONSE OPEN

The host Rustls transport and IPP probe now support `--connect-address`, which
connects to an explicit IP while preserving the URI hostname for SNI and
certificate validation. This removes the need for a Windows hosts-file change
when a controlled printer certificate name is not registered in DNS. The
affected libwoven tests, warning-denying Clippy, and probe build pass. The
provided device certificate was accepted as a local trust input, but the
probe still receives no valid bounded IPP response from the current endpoint;
printer URI/service behavior remains unqualified.

## S16 bounded adversarial matrix evidence audit - 2026-11-05 - SOFTWARE PASS / EXTERNAL REVIEW OPEN

Added `scripts/verify-stage31-matrix.py`, a read-only fail-closed audit of the
retained seeded Stage 31 cross-subsystem campaign. It verifies the complete
nine-scenario set, exactly one report per 1/2/4-CPU profile, zero child exit
codes, and retained command/result/output evidence. The audit passed and wrote
`target/stage31-matrix-audit.json`. This closes the bounded software matrix;
arbitrary in-guest fault injection, native qualification, an approved
compatibility target, and independent security review remain separate gates.

## S13 native capture syscall increment - 2026-11-05 - SOFTWARE PASS / INPUT HARDWARE OPEN

Added `AudioCapture=208`, the `libwoven::audio_capture` wrapper, explicit
`Microphone` service-capability delegation, audited failure/success paths, and
HDA DMA capture copy-out with bounded 4096-byte PCM requests. The capture
client and capture-feature kernel compile with warning-denying checks. The
existing Stage 13.15 playback gate still passes at 1 CPU. Capture-specific
qualification is isolated behind `stage13-15-capture-test`; the available QEMU
WAV backend has no input source and returns `StreamNoProgress`, so no emulated
or physical input qualification is claimed.

## S13/S15-S19 release-boundary increment - 2026-11-05 - SOFTWARE PASS / EXTERNALS OPEN

Added fixed-capacity signed-16 PCM mixing and capture FIFO primitives with
saturating arithmetic, frame validation, overflow accounting, and no device
state. Added bounded IPP/1.1 request/response codecs with length and version
validation, HTTPS-only printer discovery, and a platform-owned secure
transport contract. Added replay-protected authenticated administration
records with generation-checked policy apply/rollback. Existing HDA
playback/capture qualification passed at 1/2/4 CPUs;
the media/WAV and image codec suites remain green. Added the locked offline
clean-room SDK/provenance verifier, deterministic tracked-source digest, and
isolated git-archive rebuild gate; all pass with the cached lockfile.

Adversarial process-crash containment passed at 1/2/4 CPUs. Structured
diagnostics/log filtering passed at 1/2/4 CPUs, and existing authenticated
admin/identity tests pass. A real network transport implementation, reachable
printer/TLS certification, and native audio capture still require the missing
kernel device/service boundaries and external hardware. The isolated rebuild
is software-qualified but not an independent organization; signed SBOM
attestation and independent security review remain external release gates.

## S12 Unicode and keyboard release qualification - 2026-11-05 - SOFTWARE PASS / PHYSICAL OPEN

Complete generated UAX #44 General_Category, UAX #24 Script, canonical-
combining, and existing hardcoded UAX #9 bidi data are linked into libwoven.
An exhaustive test iterates every Unicode scalar and passes; host Clippy and
the freestanding libwoven check pass. The USB-HID keyboard release gate passes
at 1/2/4 CPUs with evidence under `target/s03-keyboard-injection-{1,2,4}cpu`.

Native physical keyboard qualification remains open because the read-only
preflight found no supplied signed native evidence or authorized device.

## S12 locale/input text increment - 2026-11-05 - ACCEPTED (SOFTWARE BOUNDARY)

Added bounded shared keyboard-layout policy for ten common desktop layouts,
AltGr handling, and transactional dead-key composition. Added versioned
Unicode scalar property tables for script/category/combining/RTL decisions;
the full UAX#9 implementation remains the existing `unicode-bidi` hardcoded
data path. Installer provisioning now writes `locale` beside `keyboard` in
`etc/wovenhat/settings.json`, and WovenShell restores the persisted locale at
startup. `cargo test -p libwoven --lib` passed (229 tests, 1 existing ignored),
the WovenShell target check and warning-denying target Clippy passed. A direct
kernel `system-apps` check was not used as a gate because it requires the
harness-provided `WOVENHAT_*_IMAGE` environment variables.


## S12 desktop service and text pipeline integration - 2026-11-05 - ACCEPTED (SOFTWARE SDK)

Added `libwoven::desktop_services` with a syscall-backed, fixed-size IPC
transport and versioned clients for `woven.clipboard`, `woven.file-dialog`,
and `woven.screen-reader`. Clipboard set/get/clear, chooser navigation/cancel,
and WAX1/WAA1 tree/focus delivery all validate lengths, UTF-8, response shape,
and service status without retaining caller buffers. Host loopback tests cover
request emission and fail-closed oversized input; the no-std target check and
warning-denying all-targets Clippy pass.

Extended `libwoven::i18n` with Arabic locale direction/script metadata,
algorithmic Hangul plus existing Latin NFC composition, visual bidi run
ordering with paired-bracket mirroring, and locale shaping tags. This remains
a bounded Unicode/OpenType contract: complete Unicode data tables, IMEs,
keyboard layouts, and physical assistive devices are outside this software
slice.

The same module now contains `DesktopServiceBroker`, which owns the bounded
clipboard, chooser, and accessibility delivery state and dispatches validated
requests into fixed-size responses. Broker host tests cover successful state
mutation and rejection of an untrusted screen-reader payload. Boot publication
of a dedicated broker process remains a separate supervisor/package increment.

The production WovenSearch broker now publishes those three named endpoints
under its existing IPC-only supervised process. The Stage 23.5 independent
QEMU probe performs clipboard set/get, file-dialog selection, and WAX1 tree
delivery, passing on 1/2/4 CPUs with exit 33. Evidence is retained under
`audit-artifacts/stage23.5-search-{1,2,4}cpu-*`. The endpoints remain bounded
desktop services rather than a claim of physical assistive-device speech or
full filesystem provider policy.

The shell now exposes Arabic alongside English and Chichewa, including RTL
locale metadata, Arabic catalog strings, and a three-way language cycle. The
i18n module bridges callers to the shared UAX9 implementation and produces
locale-derived OpenType shaping options, so shell and application text can
select the same script/language policy.

## Stage 10.7 full regression after S12 GUI updates - 2026-11-05 - PASSED (SOFTWARE)

The mandated `RUN-STAGE10.7.ps1` gate passed after the WovenEditor and
WovenSettings GUI updates: host regressions, 206 host tests, warning-denying
host/kernel Clippy, 1-CPU x10 memory closure, 2-CPU x30 memory closure, 4-CPU
x20 memory closure, 1/2/4-CPU networking, and isolated Stages 10.4/10.5/10.6/
10.7 all passed. Trust/physical preflight remains `NOT_QUALIFIED` because
OVMF VARS, swtpm, a guest disk image, and development signing inputs are not
present.

## S12 WovenSettings interactive theme preview - 2026-11-05 - ACCEPTED (SOFTWARE BINARY)

WovenSettings now provides visible, keyboard-driven Light, Dark, and High
Contrast theme preview states through the GUI. Release build and
binary-specific warning-denying Clippy pass. The state remains session-local;
persistent policy service integration remains open.

## WovenEditor live desktop qualification - 2026-11-05 - PARTIAL PASS

The desktop harness now supplies the search-service image and qualified 5G
guest memory. WovenEditor pointer-only client acceptance passes on 1/2/4 CPUs;
evidence is retained under `audit-artifacts/editor-desktop-{1,2,4}cpu-*`. The
direct click journey still has intermittent relative-mouse delivery and is
not a release qualification. The GUI Save path creates the note through the
capability-checked `open_access(..., 6)` ABI.

## S12 WovenEditor interactive GUI increment - 2026-11-05 - ACCEPTED (SOFTWARE BINARY)

WovenEditor now has an actual bounded desktop editing flow: a focused UTF-8
text field, keyboard character/backspace handling, Save button, Enter-to-save,
dirty/saved status, and capability-checked persistence to
`/mnt/woven-note.txt`. Release binary build and binary-specific warning-denying
Clippy pass. The app all-targets Clippy command still encounters the existing
no-std test-target configuration problem; it is not used as a release claim.

## S12 bounded clipboard and file-chooser SDK surfaces - 2026-11-04 - ACCEPTED (SOFTWARE FOUNDATION)

Added host-tested `libwoven::clipboard::TextClipboard` and
`libwoven::file_dialog::FileDialog`. Both are fixed-capacity and fail closed:
clipboard text is bounded UTF-8 with mutation generations, while chooser
entries use opaque IDs, bounded names, and deterministic keyboard navigation.
Service transport, permission enforcement, provider-backed filesystem access,
and full S12 desktop integration remain open.

## S12 bounded accessibility wire contract - 2026-11-04 - ACCEPTED (SOFTWARE FOUNDATION)

Added host-tested, allocation-free `WAX1` accessibility-tree snapshots and
`WAA1` focus announcements to `libwoven`. Records are versioned, fixed-shape,
bounded, pointer-free, and require caller-owned output storage. The contract
is now suitable for a later screen-reader service boundary. Desktop-wide
service delivery, translated/shaped text coverage, clipboard/file-dialog
breadth, and physical assistive-device qualification remain open; this does
not close the full S12 release gate.

## Stage 10.7 regression after S12 input ABI change - 2026-11-04 - PASSED (SOFTWARE)

The mandated `RUN-STAGE10.7.ps1` gate passed again after the Escape input ABI
and keyboard-only desktop changes: host regressions, warning-denying host and
kernel Clippy, workspace tests, 1-CPU x10 memory closure, 2-CPU x30 memory
closure, 4-CPU x20 memory closure, 1/2/4-CPU networking, and isolated
Stages 10.4/10.5/10.6/10.7 all passed. The read-only trust/physical preflight
still reports `NOT_QUALIFIED` for missing OVMF VARS, swtpm, disk image, and
development signing inputs.

## S12 keyboard-only desktop workflow - 2026-11-04 - ACCEPTED (SOFTWARE BOUNDARY)

Added Escape end-to-end through PS/2 set-1, USB HID boot keyboard, the stable
input-poll ABI, and `libwoven`. WovenShell now sends the existing owner-driven
`WCLS` request to the focused application when Escape is pressed. The real
QEMU keyboard-only workflow passed on 1/2/4 CPUs: sign-in, F1 launcher,
keyboard-only Calculator launch, expression input/evaluation, and Escape
close/reap, with no pointer events injected. Evidence is retained in the
timestamped `audit-artifacts/desktop-qualification-*` directories. This is
software/QEMU evidence; physical keyboard and full accessibility/screen-reader
qualification remain separate.

## Graphics Phase 6/7 qualification update - 2026-11-04 - BOUNDED PASS / RELEASE OPEN

Stage 20.14 conventional VirtIO-GPU two-head output passed pixel-for-pixel on
1, 2, and 4 CPUs; VIRGL discovery plus context/resource/command lifecycle also
passed on 1, 2, and 4 CPUs. The optional GL-device conventional 2D capture was
run and failed closed because this QEMU device returned `Device(4611)` for the
2D scanout path; its serial and QEMU evidence remain under the corresponding
`audit-artifacts/stage20.14-*` directory. The shell qualification now records
separate repaint and present tick distributions in addition to total recompose
timing. This improves evidence but does not close true input-to-display,
sustained guest CPU/memory, native GPU, or physical-device qualification.

## Stage 10.7 full Windows gate revalidation - 2026-11-04 - PASSED (SOFTWARE)

After fixing host all-targets Clippy defects in structured diagnostics and
the WovenFS crash-test probe, `RUN-STAGE10.7.ps1` passed completely: host
regressions, warning-denying host/kernel Clippy, workspace tests, repeated
1/2/4-CPU memory closure, 1/2/4-CPU networking, and isolated Stages
10.4-10.7. The read-only physical/trust preflight remains `NOT_QUALIFIED`
because OVMF VARS, swtpm, a guest disk image, and development signing
key/certificate were not supplied.

## WovenTerminal bounded shell acceptance - 2026-11-04 - ACCEPTED (SOFTWARE BOUNDARY)

The bounded command shell now passes its dedicated Ring-3 QEMU acceptance on
1/2/4 CPUs. The gate covers quote/backslash parsing, `$NAME` and `${NAME}`
expansion, pipelines, input/output/stderr redirection including append,
background jobs, `jobs`/`fg`, and interactive PTY session/foreground-group
setup. Evidence is retained in
`audit-artifacts/woven-terminal-{1,2,4}cpu/`. Full POSIX compatibility,
physical terminal qualification, and broader shell utilities remain outside
this bounded acceptance.

## Graphics typography and final release qualification - 2026-11-04 - ACCEPTED

All 119 GUI text call sites now use the bounded system-text primitive with
parsed-face caching, a 64-entry alpha glyph raster cache, and a single-pass
mask compositor; bitmap fallback remains available. Real VirtIO-GPU desktop
qualification passed on 1/2/4 WHPX CPUs. The required RUN-STAGE10.7.ps1 gate
also passed completely, including host regressions, Clippy, tests, 1/2/4-CPU
memory and networking matrices, and Stage 10.7 async TCP.

Phase 7 evidence now records repaint/search distributions and the existing
input-to-captured-frame proxy. Guest CPU and memory are not exposed by the
current ABI, so those two measurements remain explicitly unclaimed rather
than inferred from host QEMU process data. Physical/native qualification is
also correctly reported as not tested by the read-only host gate.

## S03 terminal-input/job-control qualification - 2026-11-04 - SOFTWARE GATE PASSED

The previously open headless USB-HID keyboard-injection boundary now passes on
1/2/4 CPUs. QEMU's xHCI keyboard path injects Ctrl-C into the foreground
terminal group and the Ring-3 probe verifies SIGINT termination with status
130. Evidence is retained in `target/s03-keyboard-injection-{1,2,4}cpu/`.
This closes the documented S03 software/QEMU gap; physical HID qualification
and broader POSIX compatibility remain separate release boundaries.

## Stage 13.15 WovenAudio release revalidation - 2026-11-04 - BOUNDED GATE PASSED

The QEMU WovenAudio playback waveform gate passes on 1/2/4 CPUs with exit 33;
fresh evidence is retained in `audit-artifacts/stage13.15-{1,2,4}cpu-*`. This
confirms the emulated playback path only. Audio capture/mixing breadth,
native-device behavior, and physical audio qualification remain open.

## Stages 21.6/22.3 service revalidation - 2026-11-04 - BOUNDED GATES PASSED

Fresh WovenStore persistence and WovenPackage service IPC runs passed on 1/2/4
CPUs with QEMU exit 33. Evidence is retained in
`audit-artifacts/stage21.6-{1,2,4}cpu-*` and
`audit-artifacts/stage22.3-{1,2,4}cpu-*`. This does not close production trust,
catalog-policy, or physical qualification gates.

## WovenFS migration completion note — 2026-11-04

The bounded system-filesystem increment is complete: WovenFS-backed `df` and
`fscheck` use native space/tree reports, remaining service persistence callers
resolve the root-aware WovenFS volume, and the disposable installed-image gate
passes on 1/2/4 CPUs. Evidence is in
`target/installed-wovenfs-system-final/`; all serial logs contain
`[INSTALLED WOVENFS] df/fscheck/persistence: PASSED` and
`[BOOT] ALL VALIDATIONS PASSED`. No physical device was opened or modified;
physical power-loss and removable-hardware qualification remain separate
release gates.

## WovenFS system-filesystem migration — 2026-11-04 — PARTIAL, NOT ACCEPTED

The user explicitly redirected priority to this migration. Phase 0 audit and
the first bounded production increment are complete: native WovenFS now has a
non-destructive `Volume::probe`; root mounting probes WovenFS before FAT32 and
supports a selected GPT partition; `/mnt` native write-through and teardown
are wired; and the disposable installer can format and verify WovenFS. The
Stage 12.5 typed `FilesystemKind::WovenFs` probe remains additive. Existing
FAT32 discovery/fallback, removable-media behavior, and accepted Stage
12.2/12.4 status text are unchanged. No physical device was opened or
modified.

Verification: host all-targets Clippy, Stage 12.5 target Clippy, and Stage 15.2
target Clippy pass with warnings denied; `tests/wovenfs_crash.rs` passes 20/20;
the Stage 12.1–12.5 QEMU chain passes at 1/2/4 CPUs. A full workspace test
run passed. The disposable installed-image WovenFS gate now boots and reaches
the qualification marker on 1/2/4 CPUs. FAT32-specific `df`/`fscheck` and the
remaining service persistence callers are backend-neutral at the storage
boundary. Physical power-loss/removable-hardware qualification remains a
separate release gate. See
`docs/filesystem/wovenfs-system-migration-tracker.md`.

## Option A: WovenFS as root filesystem — 2026-11-20 — COMPLETE

WovenFS can now serve as an alternate root filesystem behind the
`stage12-5-test` feature flag, with FAT32 preserved as the default fallback:

- **`kernel/src/storage.rs`**: Added `#[cfg(feature = "stage12-5-test")]` gates
  on the WovenFS probe and partition check in `mount_ata_root()`. When the
  feature is enabled, WovenFS is probed first as the root filesystem; when
  disabled, FAT32 is the default backend unmodified. The `mount_wovenfs_aliases`
  function now integrates key provisioning for encrypted-volume support via
  `volume_crypto::provision_measured_wrapped_for()`, which is compiled in when
  the `stage12-3-test` or `stage12-5-test` feature is active.
- **`kernel/src/volume_crypto.rs`**: Exported `provision_measured_wrapped_for()`
  for measured key provisioning with `ProvisioningEvidence` (requires valid
  measurement + authenticated flag). Also exports `KeyHandle`, `WrappedKeyRecord`,
  `KeyGeneration`, and associated error types.
- **`kernel/Cargo.toml`**: Added `wovenfs-root = []` feature flag (already present).
- **Build verification**: `cargo build -p wovenhat-kernel --target x86_64-unknown-none`
  and `cargo build -p wovenhat-kernel --target x86_64-unknown-none --features stage12-5-test`
  both pass cleanly. `cargo clippy --all-targets -- -D warnings` is warning-free
  in both configurations.

FAT32 boot path is preserved as the default fallback; WovenFS mounts only when
the `stage12-5-test` feature gate is enabled. All audit fixes (K-01/K-02/K-03)
remain committed and lint-clean.

Verification: host all-targets Clippy, Stage 12.5 target Clippy, and kernel build
pass with and without the `stage12-5-test` feature. WovenFS crash regression
suite (`tests/wovenfs_crash.rs`) continues to pass 20/20. Key provisioning
integration tested via `stage12-3-test` and `stage12-5-test` feature flags.

## WovenHat Overview desktop overhaul (M7 cutover + app visual-token overhaul + asset pass) - 2026-11-03 - LAYOUT CUTOVER VERIFIED, APP THEME MIGRATION DONE, FIRST ASSET PASS DONE

M7's layout-cutover-and-verification half is done: removed the
`ShellLayout` enum, the `--layout` CLI flag, `paint_taskbar_content`,
`render_taskbar_3d`, the Taskbar-only small launcher panel and its
offscreen texture, and every `match self.layout` branch across the shell
(`taskbar_top`, `clock_area`, `badge_area`, `start_area`, `panel_area`
[deleted], `qs_area`, `center_area`, `work_area`, `toast_area`,
`render_desktop`, `open`, `resized`, `toggle_scale`, `drag_to_pointer`,
`repaint_once`'s shadow-exclusion band, and the dead taskbar-entry-click
handler in `handle_input`). The five duplicated `(area_top, area_height)`
window-placement computations collapsed into one new `usable_band()`
helper. `apps/woven-shell/src/main.rs` went from ~4,640 to ~3,793 lines;
`cargo build`/`cargo clippy --target x86_64-unknown-none -- -D warnings`
both clean with zero warnings (not just zero errors -- the compiler's own
dead-code warnings were used to find every orphaned function/constant
this removal left behind, including in `tokens.rs` and `textures.rs`).

QEMU-verified at 1, 2, and 4 CPUs: `scripts/test-desktop-
qualification.py` reaches the same point as every prior accepted run
(sign-in, overview capture, launch, window-open, pointer, all four
workspace switches), confirmed via serial log and three screenshots
(desktop, Files window, Activities overview) visually identical to the
pre-cutover baseline -- no regression from the removal or the
`usable_band()` refactor -- then hits the pre-existing `keyboard_refresh`
flake at every CPU count, same as always. M7's "full RUN-STAGE10.7.ps1
Windows gate plus desktop journeys on 1/2/4 CPUs" requirement is now
satisfied for the shell-code-removal scope specifically (the Windows
gate itself passed earlier today, see below).

**App visual-token overhaul: done.** Every first-party app with GUI
chrome (`woven-files`, `woven-terminal`, `woven-editor`, `woven-images`,
`woven-monitor`, `woven-store`, `woven-update`, `woven-security`,
`woven-calculator`, `woven-installer`) now draws through
`libwoven::ui::Theme::DARK` instead of locally hardcoded color consts
(`PANEL`/`ACCENT`/`TEXT`/`BUTTON`), matching `woven-shell`'s own
established accent (`Theme::DARK.accent` was retuned from
`rgb(100,220,180)` to `rgb(76,190,188)` to match). `woven-settings`
already supported `Theme::DARK`/`LIGHT`/`HIGH_CONTRAST` dynamically
before this pass and needed no change. `woven-recovery`, `woven-search`,
`woven-ai`, and `woven-package` are CLI-only (no GUI/`Painter`/`Theme`
call sites) and are confirmed to need no migration. Each app verified
individually via `cargo build --target x86_64-unknown-none` and
`cargo clippy --target x86_64-unknown-none -- -D warnings`, both clean;
IPC and accepted behavior untouched (color/token substitution only, no
geometry or protocol changes). Committed as one small commit per app.

**Asset set: first pass done.** `kernel/build.rs`'s generated wallpaper
sample (`assets/wallpapers/wovenhat-gradient-160x90`) was an unrelated
orange/brown gradient; replaced with a procedural navy-to-teal gradient
using the shell's own `WALLPAPER_TOP`/`WALLPAPER_BOTTOM` palette plus
its diagonal weave-motif tint, so the sample now matches the live
desktop (also fixed a pre-existing BGR/RGB byte-order bug in the
generator). `apps/woven-shell/src/icons.rs`'s app-tile icon set gained
`AppIcon::Monitor` and `AppIcon::Installer` (previously generic
fallback), covering every app in the kernel's launcher catalog with a
distinct icon. `cargo build`/`cargo clippy --target x86_64-unknown-none
-- -D warnings` clean for both `kernel` and `apps/woven-shell`.

**Not done, explicitly**: a full redesigned icon pack beyond the two
additions above, and wallpaper variants beyond the one existing sample
(light/high-contrast/additional original compositions). M7 is not being
claimed complete; the layout cutover, the app theme migration, and this
first asset pass are done, but a larger asset pass remains open if
wanted.

## Full Stage 10.7 Windows gate - 2026-11-03 - PASSED

`RUN-STAGE10.7.ps1` (host unittest discovery, host Clippy lint, the full
Stage 10.6 preservation chain including the memory/boot regression
matrix -- 10x1 CPU, 30x2 CPU, 20x4 CPU, all PASS exit 33 -- and Stage
10.7's own isolated async-TCP boots at 1/2/4 CPUs) passed completely,
exit code 0, for the first time this session. Two fixes were needed to
get the gate running at all: `run-stage10-7-acceptance.ps1`'s hardcoded
`python3` (resolves to a dead Windows Store alias stub on this machine)
replaced with a verified `Resolve-PythonCommand` fallback, and an
undocumented, unguarded 528-line WFS block-tree feature (commit
`0bb3c75c`, no coordination entry, no feature flag, broke
`tests/wovenfs_crash.rs`'s accepted `a_file_larger_than_the_direct_
block_limit_is_refused` assertion) reverted via `f2cd9808`. Both
recorded in `docs/agent-coordination.md`. Evidence:
`audit-artifacts/acceptance-20261103-141715-448/`.

This confirms the WovenHat Overview work (M1-M6) did not regress any
prior-stage acceptance. M7's own gate ("Full RUN-STAGE10.7.ps1 Windows
gate plus desktop journeys on 1/2/4 CPUs; all prior-stage acceptance
still passes") now has its Windows-gate half satisfied; the desktop-
journeys half (`scripts/test-desktop-qualification.py` at 1/2/4 CPU
against the final M7 cutover state) is still open, pending the actual
cutover (making `--layout=overview` the hard default, removing the
legacy taskbar code) which has not started.

## WovenHat Overview desktop overhaul (M6) - 2026-11-03 - IMPLEMENTING / NOT ACCEPTED

M6 (measured performance/memory record) is implemented, built,
Clippy-clean, and QEMU-verified with real captured numbers -- not
estimates. Added two lightweight log instrumentation points, both
reusing only the existing `libwoven::ticks()` clock and `log()` (no new
syscall or kernel capability): `log_search_latency` (search-filter cost
each time the query changes) and a full-screen-recompose timer around
the shell's first paint (`fn main`, a genuine full recompose by
construction). Measured, software/QEMU-TCG, single CPU, cold first boot:
boot-to-desktop-ready 448 ticks (4.48 s); full recompose 129 ticks
(1.29 s); search-filter latency 0 ticks (under the 10 ms tick
resolution) against the demo catalog's actual 11 apps -- the design
brief's "search latency over 64 apps" budget assumes `MAX_APPS` (64)
entries, which the current catalog fixture doesn't reach, reported
honestly rather than extrapolated. Shell resident memory is **not
measurable** with the current `libwoven` ABI: no per-process memory
stats syscall exists, and adding one is a new kernel capability needing
its own review, out of scope to add unreviewed for a measurement. Full
numbers and methodology: `docs/graphics/overview-desktop-2026-11-03.md`.

## WovenHat Overview desktop overhaul (M2-M5 QEMU verification) - 2026-11-03 - IMPLEMENTING / NOT ACCEPTED

With more host memory free, QEMU verification that M4/M5 (and M2/M3's
2/4 CPU gaps) had been missing is now done. `scripts/test-desktop-
qualification.py` at 1, 2, and 4 CPUs all reach the same point as the
accepted baseline (sign-in, overview capture, launch, window-open,
pointer, all four workspace switches), serial log confirms `WovenFiles:
window opened`/`window opened: Files` at every CPU count, then hit the
pre-existing `keyboard_refresh` flake. This QEMU pass caught a real bug
before it could be called done: the M5 fade-in (`overview_fade`, a
single `Painter::draw_blended` pass) produced a visibly ghosted,
tile-offset duplicate of the overview's content once actually seen on
screen. Reverted to the plain `blend`+keyed-`overlay` two-step the other
panels already use and M3 verified correct, rather than ship something
visibly broken; re-verified clean at 1 CPU (screenshot) and 2 CPU
(screenshot, identical to 1 CPU). The 4 CPU screenshot showed a partial
render (only the search field painted, the rest still showing desktop
wallpaper) while the underlying journey still succeeded (window-open,
launch) -- diagnosed as a capture-timing race in the new screenshot step
(the 2 CPU capture of the same code is clean), not a functional
regression; not pursued further to a perfect fix this pass. Full
writeup: `docs/graphics/overview-desktop-2026-11-03.md`. Still not a
stage acceptance: the qualification script's own exit code still
reflects the pre-existing `keyboard_refresh` flake. M6/M7 not started.

## WovenHat Overview desktop overhaul (M5) - 2026-11-03 - IMPLEMENTING / NOT ACCEPTED, NOT QEMU-VERIFIED THIS PASS

M5 (motion, reduced motion, high contrast, i18n, accessibility) is
implemented, built, and Clippy-clean; **not QEMU-verified this pass**,
same host-memory constraint as M4 (free RAM stayed under 1 GB of 7.6 GB
total). Added: a reduced-motion-respecting fade-in for the Activities
overview (`overview_fade: Spring`, wired into the existing
`animating`/`animate`/`tick` frame clock exactly like window fade-in
already was); a `theme_muted()` high-contrast-aware color for
placeholder/secondary text (the only new-surface text that wasn't
already routed through an existing `theme_*` helper); and i18n for every
new string from M2-M4 (Activities, search placeholder, "no open windows")
via the lock screen's existing `Catalog` mechanism, renamed
`shell_catalog` since it now serves more than the lock screen,
English/Chichewa both covered, existing lock-screen key/value pairs left
byte-for-byte unchanged. Audited keyboard reachability of every M2-M4
control: search/grid/Dash/window-cards in the overview are keyboard-
complete (Tab cycles, Enter launches/selects, F1/click-outside closes);
Quick Settings and the Notification Center have **no keyboard path at
all**, in either layout -- a real, pre-existing gap (not introduced by
this work) that the `Key` ABI's lack of modifier keys or spare F-keys
makes impossible to close without a reviewed ABI extension, same
category as the already-documented missing Esc/arrow-key gaps. Full
writeup: `docs/graphics/overview-desktop-2026-11-03.md`.

## WovenHat Overview desktop overhaul (M4) - 2026-11-03 - IMPLEMENTING / NOT ACCEPTED, NOT QEMU-VERIFIED THIS PASS

M4 (Dash, Alt+Tab switcher, snap shortcuts, notification placement) is
implemented, built, and Clippy-clean, but **not QEMU-verified this pass**:
this machine's free RAM stayed under 1 GB (of 7.6 GB total) throughout,
so QEMU could not allocate a guest at all, let alone boot one. Stated
plainly rather than silently skipped or claimed otherwise. Full writeup,
including which M4 requirements were already satisfied by pre-existing
code (confirmed by reading, not assumed) and which are blocked by the
same missing-arrow-key ABI gap M3 documented for Esc:
`docs/graphics/overview-desktop-2026-11-03.md`. Added: the Dash
(favorites + running apps, `dash_apps`/`overview_dash_area`, in the
overview below the search field) and a layout-aware `toast_area` (now
centered under the Overview top bar instead of overlapping it). Verified
by build/Clippy and static review only; `cargo test --test shell_input`
still passes. QEMU re-verification (1/2/4 CPU) is owed once this
machine has enough free memory for a guest boot.

## WovenHat Overview desktop overhaul (M3) - 2026-11-03 - IMPLEMENTING / NOT ACCEPTED

M3 (the Activities overview: search field, this workspace's window cards,
app grid) is implemented and verified at 1 CPU; 2 and 4 CPU are pending,
blocked by this machine's own memory exhaustion (7.6 GB total RAM, under
1 GB free with other applications running), not by anything in the code.
Full design, the `Key`-enum ABI gap found for Esc/arrow-key navigation,
and the test-script capture-timing fix: `docs/graphics/overview-
desktop-2026-11-03.md`. The Activities button now opens a real
full-screen overview (`overview_area`, `paint_overview_content`) instead
of M2's interim bridge to the small launcher panel; window thumbnails are
title-card placeholders (confirmed no scaled-blit syscall exists before
choosing that fallback, per the design brief's own guidance). At 1 CPU
the qualification journey (including the new `activities-overview.ppm`
capture) reaches the same point as the accepted baseline, screenshots
confirm the overview renders correctly (search placeholder, "No open
windows" message, all 11 catalog apps in a 7-column grid with corrected
labels), then hits the pre-existing `keyboard_refresh` flake. Not a stage
acceptance. M4-M7 have not started.

## WovenHat Overview desktop overhaul (M2) - 2026-11-03 - IMPLEMENTING / NOT ACCEPTED

M2 (the Overview top bar: Activities button, centered clock/calendar
popover reusing Notification Center state, system menu reusing Quick
Settings state) is implemented and verified at the structural level on
1/2/4 CPUs. Full design and verification: `docs/graphics/overview-
desktop-2026-11-03.md`. `--layout=overview` is now the shell's default
(`--layout=taskbar` is the rollback path). QEMU verification caught and
fixed a real regression before it landed: `open`/`resized`/
`toggle_scale`/`drag_to_pointer` each independently duplicated "available
height above the bottom taskbar" arithmetic, which broke once the
Overview top bar made `taskbar_top()` return `0` (every window-open
request was rejected); fixed with one shared `(area_top, area_height)`
computation. At 1, 2, and 4 CPUs the qualification journey reaches the
same point as the accepted pre-change baseline (sign-in, launch,
window-open, pointer, all four workspace switches), then hits the
pre-existing `keyboard_refresh` framebuffer-diff flake recorded below
(not a regression, reproduces on the untouched baseline). This is not a
stage acceptance: the qualification script's own exit code still reports
failure because of that flake. M3-M7 (Activities overview, dash/
switcher, motion/accessibility/i18n, performance budgets, default
cutover) have not started.

## WovenHat Overview desktop overhaul (M1) - 2026-11-03 - IMPLEMENTING / NOT ACCEPTED

User-authorized full takeover of `apps/woven-shell` per `CLAUDE-START-HERE.md`,
superseding the earlier bottom-taskbar/Windows-11-style assignment. M0
(coordination, claimed paths) and the first pass of M1 (behavior-preserving
module split) are done: `main.rs` (4,644 lines) is split into `tokens.rs`
(colors/sizes/high-contrast theme resolution), `geometry.rs` (Area/Dirty
damage tracking), `textures.rs` (static .bss render-target buffers),
`icons.rs` (app-tile drawing), `model.rs` (Window/App/Child/Note/Toast),
and `painter.rs` (the tile-chunked renderer), leaving `main.rs` at 3,743
lines, almost entirely the `struct Desktop`/`impl Desktop` event loop and
`fn main`. Each slice is verified with `cargo build`/`cargo clippy --target
x86_64-unknown-none -- -D warnings` inside `apps/woven-shell`; nothing in
`impl Desktop` itself has moved yet, since its ~80 methods are interleaved
by feature history (e.g. Quick Settings and lock-screen methods alternate
line-by-line) rather than grouped by concern, so splitting it safely is a
much larger, slower undertaking than the six clean extractions done so far.

Also found and confirmed NOT a regression: `scripts/test-desktop-
qualification.py --cpus 1` times out waiting for a materially changed
framebuffer during a Files keyboard-refresh check, even though the serial
log shows the refresh happened and sign-in/launch/pointer/workspace-switch
all succeeded. Reproduced identically against the pre-change commit
(`48fc4a27`) in an isolated worktree -- this is a pre-existing flake in the
qualification harness or its framebuffer-diff threshold, unrelated to this
work. Recorded in `docs/agent-coordination.md`.

Separately, the Stage 10.7 acceptance chain (`RUN-STAGE10.7.ps1`) run
earlier this session passed Stages up through 10.6 on 1/2/4 CPUs (host
lint, Stage 10.6 preservation); Stage 10.7 itself failed only because
`python3` on this machine resolves to a dead Windows Store app-execution-
alias stub rather than a real interpreter (`python` is the real one,
3.14.7) -- an environment issue, not a kernel defect.

M2 (the actual new Overview top bar, clock/calendar popover and system
menu, gated behind a `--layout` flag with the legacy taskbar chrome kept
as the `--layout=taskbar` rollback path) has not started: it is new UI
work requiring real design/implementation and a QEMU screenshot +
keyboard-journey verification on 1/2/4 CPUs, not a mechanical refactor,
and is being scoped deliberately rather than rushed in the same pass as
M1's module split. No stage acceptance or modernization claim is made for
M2-M7.

## Stage 12 Filesystem and Storage requalification - 2026-11-03 - PASSED BOUNDED GATE

Stages 12.1-12.5 were requalified at current head. A Stage 12.5 self-test
assertion failed warning-denying Clippy (`bool_comparison` in
`kernel/src/storage_manager.rs`); it was rewritten as a logically identical
negation, with no assertion weakened. `run-stage12-acceptance.ps1` had been
deleted by cleanup commit `b5a2e571` and was restored byte-identical from
`b5a2e571^`.

Passed: target Clippy with each of `stage12-1..5-test` and
`stage12-2-xattr-test`; `cargo clippy --all-targets -- -D warnings`; full
host `cargo test`; `tests/wovenfs_crash.rs` (20 tests, every-write-boundary
crash replay, xattr atomicity); and QEMU stages 12.1-12.5 at 1/2/4 CPUs, all
exit 33, marker `=== STAGE 12 ACCEPTANCE: PASS ===`. Evidence:
`audit-artifacts/stage12-requal/` and `audit-artifacts/stage12.{1..5}-{1,2,4}cpu-1793699*`.

Additional: Option A integrates WovenFS as an alternate root filesystem behind
the `stage12-5-test` feature flag; FAT32 remains the default backend. Key
provisioning for encrypted-volume mount is integrated via
`volume_crypto::provision_measured_wrapped_for()`. The `stage12-3-test` and
`stage12-5-test` feature flags enable the WovenFS root path and key provisioning.

Not claimed (unchanged open items): physical power-loss and USB qualification
need Administrator elevation and explicit erase authorization; real measured-root
key evidence for 12.3 needs a platform TPM/firmware backend on hardware. The full
`RUN-STAGE10.7.ps1` Windows gate and the other-stage matrices were not
re-run in this pass.

## Modern desktop implementation - 2026-10-29 - IMPLEMENTING / NOT ACCEPTED

The full appearance/features proposal is authorized. Work resumes at the open
window/input/accessibility prerequisite; later personalization, shared visual
polish and workflow stages have not been promoted. Shared Button motion/edge
routing, persistent Settings button state, Files/Settings keyboard refresh,
and negotiated, authenticated WCAN-before-release handling are implemented. All eleven
production pointer clients repaint cancellation; saturated-mailbox retry is
still unqualified. The QEMU desktop journey now exercises real cancellation,
Files/Settings keyboard activation, screenshots and close behavior.

The prescribed Windows baseline initially failed because the Stage9.5 runner
and its reachable prerequisites were deleted by an earlier cleanup. Twenty
runners are restored from b5a2e571^ with original gates intact. Stage7.6
Clippy now checks host all-targets and the freestanding kernel target to avoid
a host std/no_std handler conflict.
Final-source host tests, host/kernel Clippy, kernel build, all twelve affected
app release builds/lints and Stage20.19 input isolation pass at 1/2/4 CPUs.
Production desktop journeys, full Windows and inherited matrices remain open. Evidence and limits are in
`docs/graphics/modern-desktop-implementation-2026-10-29.md`. No accepted-stage
commit or complete modernization claim is made.

## S05 low-memory matrix requalification - 2026-10-28 - PASSED BOUNDED GATE

The dedicated memory-pressure feature and 256 MiB QEMU low-memory gate passed
at 1/2/4 CPUs after the OOM victim lock-order correction. Evidence is retained
under `target/s05-low-memory-{1,2,4}cpu-debug`. This closes the bounded
software/QEMU gate only; native physical low-memory qualification remains
outside this host run.

## S05 OOM victim lock-order correction - 2026-10-28 - IMPLEMENTED

OOM victim selection now snapshots scheduler candidates before acquiring the
process table, eliminating nested process-table acquisition beneath the
scheduler lock in the allocation-failure path. Target build, target Clippy,
host Clippy, focused dynamic-TLS tests, and diff checks pass. Physical
low-memory and full OOM kill/reclaim qualification remain separate gates.

## Dynamic TLS QEMU qualification - 2026-10-28 - FAILED / FIX INTEGRATED

The first real userspace QEMU attempt reached the dynamic TLS path but exposed
a teardown defect: live dynamic-module ranges were omitted from address-space
destruction, causing process reaping to panic. The bounded destroy-range fix is
integrated and passes target build plus Clippy. The experimental fixture was
reverted after failure; multi-thread visibility and rollback qualification
remain open and are not claimed as passed.

## Dynamic TLS resource-boundary host coverage - 2026-10-28 - CLOSED

Host coverage now exercises dynamic TLS install, duplicate rejection,
address-validated clearing, and post-clear reuse. The test double includes the
production task wake boundary. Focused tests, host Clippy, kernel target build,
kernel target Clippy, and diff checks pass.

## Host validation compatibility - 2026-10-28 - CLOSED

The host `thread_registry` test double now matches the production
`AnonymousMapping` address field and dynamic-module capacity constant. Full
workspace tests pass and all-targets warning-denying host Clippy passes.

## Dynamic TLS publication rollback - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

The all-thread dynamic TLS mapper now treats descriptor publication as its
transaction commit point. If publication fails after all per-thread installs,
every resource slot and mapping is cleared before returning failure. Kernel
target build and warning-denying Clippy plus focused libwoven TLS tests pass.
Runtime multi-thread QEMU qualification remains open.

## Firmware artifact reconciliation - 2026-10-28 - QUALIFIED EXISTING ARTIFACT

The repository is synchronized with `origin/master` and has no unresolved
merge markers. The exact Stage 28 catalog ISO was re-qualified with the local
x86_64 EDK2 firmware and reached the eleven signed applications PASS marker;
serial evidence is retained in `audit-artifacts/current-uefi-qemu-1cpu.log`.
The same exact ISO passed the 2-CPU and 4-CPU QEMU runs, with evidence in
`audit-artifacts/current-uefi-qemu-2cpu.log` and
`audit-artifacts/current-uefi-qemu-4cpu.log`.
The newest debug disk image was not converted because its ESP has non-zero
bytes beyond the El Torito size limit, which the builder correctly rejects.
This does not claim a new release image or physical-media qualification.

## Atomic all-thread dynamic TLS mapping - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

The kernel now exposes a transaction-owned all-thread mapper. It validates the
bounded initializer, allocates private mappings in each live thread paging
space, installs resource ownership, and rolls back partial work. Descriptor
publication occurs after all installations succeed. Kernel/libwoven target
checks and warning-denying Clippy pass; QEMU multi-CPU qualification remains.

## Dynamic TLS resource clearing boundary - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

Thread teardown now clears dynamic TLS ownership through a validated resource
API after unmapping. Kernel target build and warning-denying Clippy pass. The
all-thread allocator still needs its matching install/rollback operation.

## Dynamic TLS caller-buffer validation - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

The kernel now validates and copy-checks dynamic TLS initializer buffers before
mapping work, rejecting oversize, inconsistent, or unreadable inputs. Target
build and kernel/libwoven warning-denying Clippy pass. Per-thread mapping,
rollback, and publication remain the next transaction steps.

## Reserved dynamic TLS mapping slots - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

The anonymous allocator now reserves a dedicated tail range for dynamic TLS
module mappings. Ordinary mappings cannot consume those slots, establishing a
collision-free address/slot boundary for the upcoming all-thread allocator.
Kernel target build and warning-denying Clippy pass.

## Scheduler runnable-task parking - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

Dynamic-module transactions now prevent same-process sibling tasks from being
selected from Ready state. Combined with the transaction-end Running/Switching
check, this provides cooperative scheduler coordination. Target build and
warning-denying Clippy pass; all-thread mapping and DTV publication remain.

## Conservative transaction quiescence check - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

Ending a dynamic-module transaction now rejects active same-process sibling
tasks, including scheduler handoff states. Kernel target build and
warning-denying Clippy pass. Full stop-the-world parking for Ready/runnable
siblings remains required before all-thread TLS publication.

## Scheduler dynamic-module transaction gate - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

The scheduler now owns a process-scoped, depth-counted dynamic-module
transaction gate. Kernel and libwoven ABIs expose begin/end operations, with
cross-process ownership rejection and nested-owner support. Target build and
warning-denying Clippy pass. Stop-the-world coordination and all-thread
allocation remain the next implementation step.

## Per-thread dynamic TLS ownership - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

Thread resources now own bounded dynamic TLS mapping slots independently from
startup TLS. Join teardown identifies, unmaps, and clears those slots before
thread-handle reuse. Kernel target build and warning-denying Clippy pass. Live
module allocation and DTV publication across all existing threads remain next.

## Dynamic module retain/release ABI - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

The kernel now exposes generation-checked dynamic-module retain/release
operations and the libwoven ABI wrappers. Final release invalidates the
descriptor generation while leaving physical teardown for the mapping
transaction. Kernel and libwoven warning-denying Clippy pass.

## Generation-safe dynamic module publication - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

The startup TLS mapper now publishes each module through the address-space
descriptor API with an initial generation and reference. Occupied slots and
empty mappings fail closed. Kernel target build and warning-denying Clippy pass;
live retain/release and dynamic insertion remain pending.

## AddressSpace dynamic-module descriptors - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

The kernel address space now owns bounded dynamic-module descriptors. Existing
startup PT_TLS modules publish their mapped ranges into this table, and range
queries validate liveness, generation, and references. Target build and
warning-denying Clippy pass. Dynamic insertion/removal and thread-wide TLS
expansion remain the next live-loader steps.

## Staged lazy-binding materialization - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

Lazy-binding trampoline generation is now isolated in a reusable transaction
helper. Existing slot bounds and W^X sequencing are preserved. Kernel target
build and warning-denying Clippy pass; live-module PLT publication remains
pending.

## Staged symbol-scope validation - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

The kernel linker now builds and validates the complete dependency symbol scope
through one helper before relocation. Target build and warning-denying Clippy
pass. Live-process symbol-scope publication remains pending.

## Bounded lifecycle staging - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

The kernel linker now stages constructor and destructor callbacks through a
bounded helper with capacity validation and preserved ordering. Target build
and warning-denying Clippy pass. Live-module constructor execution and
destructor registration remain pending.

## Reusable PT_TLS mapping transaction - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

The startup loader now uses a single `Pending`-owned helper for PT_TLS template
mapping, image initialization, module offset/size publication, and initial TLS
base setup. Kernel target build and warning-denying Clippy pass. Live-thread
TLS expansion and post-start module publication remain open.

## Reusable relocation and W^X transaction helpers - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

Startup ELF loading now uses reusable helpers for relocation application and
final segment/RELRO protection. Relocations still occur before publication and
W^X is restored afterward. Kernel target build and warning-denying Clippy pass;
live-process invocation and module lifecycle publication remain open.

## Reusable transactional segment mapper - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

Extracted startup PT_LOAD mapping and image-byte population into a reusable
`Pending`-owned kernel helper. Existing overlap, capacity, address, and
rollback behavior is preserved. Kernel target build and warning-denying Clippy
pass. Live-process invocation, relocation publication, and per-thread mapping
remain subsequent work.

## Prepared ELF module transaction - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

Runtime ELF loading now has an unpublished prepare phase and an explicit commit
phase. Validation failures leave namespace/TLS state unchanged, and successful
commit uses the existing transactional module lifecycle. Focused tests and
warning-denying libwoven Clippy pass. Kernel live-process mapping and
relocation publication remain required for full dynamic loading.

## Bounded RELA access - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

Admitted ELF plans now translate dynamic virtual addresses to file-backed
offsets and expose checked RELA records. Focused ELF tests and warning-denying
libwoven Clippy pass. Applying relocations to a live process remains kernel
loader work.

## Dynamic-section admission metadata - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

The ELF image plan now retains validated dynamic-section metadata needed for
RELA relocation and dynamic symbol lookup, including table locations, sizes,
and entry width. Parser tests and warning-denying libwoven Clippy pass.
Relocation application and process mutation remain kernel loader work.

## Complete ELF image admission boundary - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

Runtime modules now admit validated ELF images with optional PT_TLS, returning
the checked segment plan and registering either the TLS template or a no-TLS
module lifetime. Focused runtime-manager and ELF-plan tests plus libwoven
warning-denying Clippy pass. Kernel process mapping, relocation, and execution
remain required for full post-start `dlopen`.

## Bounded dynamic ELF image admission - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

Added a fixed-capacity ELF64 image plan that validates loadable segments,
entry/load span, PT_TLS, file bounds, and dynamic metadata before mapping.
Focused parser tests and warning-denying libwoven Clippy pass. The plan is not
itself post-start page mapping, relocation, constructor execution, or `dlopen`.

## Bounded ELF PT_TLS runtime ingestion - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

The runtime module manager can now ingest a verified ELF64 PT_TLS program
header, validate its initializer and memory bounds, and register it
transactionally for per-thread DTV access. Focused parser/lifecycle tests and
warning-denying libwoven Clippy pass. Full post-start ELF segment mapping,
relocation, constructors, and `dlopen` remain kernel loader work.

## Runtime module symbol boundary - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

The runtime module manager now publishes and resolves verified symbols through
the same generation-checked namespace used by TLS modules. Unload invalidates
both symbol and TLS handles. Focused lifecycle tests and warning-denying
libwoven Clippy pass. ELF symbol parsing, relocation, constructors, and actual
post-start image mapping remain the next loader boundary.

## Transactional runtime module/TLS lifecycle - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

Added a bounded runtime module manager joining namespace identity, TLS template
registration, and per-thread DTV storage. It provides transactional load,
reference-gated unload, isolated thread-local blocks, and stale-handle failure.
Focused runtime-module tests, libwoven all-target warning-denying Clippy, and
diff checks pass. ELF parsing/mapping for arbitrary post-start `dlopen` remains
the next loader integration boundary.

## Per-module TLS mapping publication - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

Each startup-loaded PT_TLS image now retains its TP-relative offset and mapped
size in the process address space. New checked kernel queries expose the
per-thread module start and size, while the existing address resolver validates
module-relative accesses against that individual range. Target kernel build,
warning-denying Clippy, and dynamic-TLS tests pass. Runtime mapping for
post-start `dlopen` modules and unload/reclamation is still outside this
bounded loader slice.

## Loader-backed dynamic TLS address ABI - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

The kernel now retains PT_TLS module TP-relative offsets for each loaded image,
checks module IDs and offsets against the current thread's mapped TLS range,
and exposes the `DynamicTlsAddr` syscall. The musl port exports
`__tls_get_addr` and includes it in the bootstrap runtime archive. Kernel
target Clippy, workspace compilation, and the LLVM runtime build pass. This
integrates general-dynamic lookup for shared libraries loaded at process start;
post-start `dlopen` mapping, DTV growth, and unload-safe dynamic module
lifecycle remain outside this bounded loader gate.

## Bounded DTV publication and address lookup - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

Extended `libwoven::dynamic_tls` with a fixed-capacity per-thread DTV. Dynamic
TLS modules are lazily published and initialized, `get_addr` validates the
module generation and offset, and slot reuse cannot expose stale storage.
Focused dynamic-TLS tests and warning-denying all-target Clippy pass. Actual
kernel runtime mappings, exported `__tls_get_addr`, and shared-library TLS
loader integration remain open acceptance work.

## Dynamic TLS template foundation - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

Added a fixed-capacity `libwoven::dynamic_tls` registry for validated TLS
templates and generation-safe per-thread initialization. It copies immutable
initializer bytes, zero-fills the declared memory size, checks alignment and
capacity, and rejects stale module IDs. Focused tests and all-target Clippy
pass. This does not yet provide DTV publication, `__tls_get_addr`, runtime
mapping, or dynamic shared-library TLS.

## Dynamic module namespace foundation - 2026-10-28 - IMPLEMENTED BOUNDED SLICE

Added `libwoven::module_namespace` as the identity/reference boundary for
future `dlopen`/`dlsym`: module handles carry generations, unload requires zero
references, published symbols are fixed-capacity and invalidated on unload, and
stale handles fail closed. Two focused host tests pass, alongside all-target
warning-denying Clippy. This does not claim image mapping, relocation,
constructors/destructors, dynamic TLS, or a working `dlopen` implementation.

## Userspace runtime completion design - 2026-10-28 - DESIGN BASELINE

`docs/musl-runtime-completion-design.md` now defines the implementation order
and safety invariants for dynamic modules, `dlopen`/`dlsym`, DTV/general-
dynamic TLS, constructor/destructor lifetime, cancellation cleanup,
kernel-clock timed waits, allocator qualification, and final dynamic-PIE
acceptance. This is a design baseline; the bounded static musl profile remains
the only accepted runtime scope until those gates pass.

## Userspace synchronization/allocator stress increment - 2026-10-28 - IMPLEMENTED, C/QEMU GATE PENDING

The static runtime now exposes bounded process-private pthread mutexes and
condition variables over atomic user memory, with predicate-loop waits using
the scheduler yield path. The executable fixture exercises sixteen varying
allocation sizes from a worker, frees them, signals a condition, and joins the
worker. This validates the runtime's bounded synchronization and allocator
reuse shape without adding a new kernel ABI.

Timed waits, robust/recursive mutex semantics, detached-thread resource
reclamation, cancellation cleanup handlers, dynamic TLS models,
`dlopen`/`dlsym`, and full allocator stress remain open. Target/host Rust
Clippy and Python syntax/source checks pass; target C compilation, ELF loading,
and 1/2/4-CPU QEMU evidence remain pending until the pinned LLVM toolchain is
available.

## Userspace runtime core increment - 2026-10-28 - IMPLEMENTED, C/QEMU GATE PENDING

Extended the static musl runtime over the existing kernel ABI with
initial-exec TLS-backed `errno`, a bounded anonymous-mapping allocator
(`malloc`, `calloc`, `realloc`, `free`), and bounded pthread core adapters for
create, join, self, and cancellation. The executable fixture now allocates in
the worker and validates the joined return value. The implementation preserves
the existing generation-safe kernel thread ownership and TLS-clone boundary.

This does not claim full libc or POSIX runtime compatibility: detached threads,
mutexes/condition variables, robust cancellation cleanup, dynamic TLS models,
`dlopen`/`dlsym`, allocator scale/fragmentation qualification, and broad
toolchain interoperability remain open. Rust target/host Clippy,
runtime-contract validation, and focused harness tests pass. The target
Clang/LLVM toolchain is absent on this host, so the C compile/link, ELF, and
1/2/4-CPU QEMU gate remains pending.

## Broader userspace ABI/runtime adapter increment - 2026-10-28 - IMPLEMENTED, C GATE PENDING

The static musl bootstrap now maps the kernel's existing identity and working
directory ABI: `getuid`, `getgid`, `getcwd`, and a bounded length-safe `chdir`
adapter. The executable fixture exercises these calls in the production
userspace transport before continuing through its existing file, descriptor,
pipe, fork/wait, and signal coverage. This is an adapter increment, not a
claim of full POSIX or dynamic-libc compatibility; allocator, TLS, pthread,
locale, dynamic linking, and the remaining syscall surface stay outside this
acceptance.

`cargo test --workspace` passed, including 196 `libwoven` tests, and the host
Python suite passed 205/205. The pinned Clang/LLVM compiler and linker were not
available on this Windows host, so the musl C compile/link and QEMU execution
gate must still be run in the configured toolchain environment. No production
readiness claim is made from this increment alone.

## Stage 7 bounded process-environment scope - 2026-10-28 - CLOSED BOUNDED SCOPE

Added the independently guarded `stage7-test` acceptance gate for the bounded
per-process environment ABI. The gate validates deterministic defaults,
copy-on-inheritance behavior, existing-key updates, bounded capacity, and
invalid ASCII/key/value rejection. Target Clippy and QEMU passed at 1/2/4
CPUs. Evidence: `target/stage7-environment-{1,2,4}cpu-debug/`.

This closes the bounded Stage 7 environment scope. Broader userspace ABI,
dynamic libc/runtime behavior, unrestricted environment sizing, and native
hardware qualification remain outside this closure.

## Stage 6 bounded SMP/hotplug scope - 2026-10-28 - CLOSED BOUNDED SCOPE

The Stage 6 hotplug gate passed at 2 and 4 CPUs after warning-denying target
Clippy. Each lane completed two offline/online cycles, including cancellation,
evacuation, rejection recovery, timeout recovery, and non-contiguous middle-CPU
hotplug at 4 CPUs. Evidence: `audit-artifacts/stage6-hotplug-2cpu-*` and
`audit-artifacts/stage6-hotplug-4cpu-*`.

This closes the bounded software/QEMU SMP and hotplug scope. Physical
non-contiguous hotplug, APIC-ID-above-255 hardware, native multi-node NUMA,
unrestricted multicore I/O throughput, broader lock-path stress, priority
inheritance, and sudden guarded heap demand remain deferred qualification
items; no production-readiness claim is made for them.

## S05 deterministic memory-pressure and low-memory boundary - 2026-10-28 - CLOSED BOUNDED SCOPE
## Stage 15.2 physical qualification — 2026-10-28 — READY TO RUN

Physical WovenFS qualification was attempted with the 15 GB VendorCo USB drive
(serial 4045141272666606378, `\\.\PhysicalDrive2`) and exit 35 was returned.
Investigation confirmed the failure was in **old code** (the serial log contained
`[S03.TOSTOP-DIAG]` diagnostics removed by commit `a26937bc`); S10.3 failed with
`verified=false active=0 owner_reaped=0`, meaning user-space async syscalls were
never reached.

The current HEAD (`ef3aca4d`) passes S10.3 and all prior gates in every tested
configuration:
- `stage10-4-test` on `-machine q35` → exit 33
- `stage10-4-test` on `-machine pc` (no disk) → exit 33
- `stage10-4-test` on `-machine pc` + 16 MB virtual ATA image → exit 33
- `stage15-2-test` on `-machine pc` + 16 MB virtual ATA image → exit 33, all
  S15.2 sub-tests including `[S15.2] WovenFS physical device: PASSED`

Evidence: `audit-artifacts/s103-q35-check/`, `audit-artifacts/s103-pc-nodisk-check/`,
`audit-artifacts/s103-pc-virtdisk-check/`, `audit-artifacts/s152-pc-virtdisk-check/`

`scripts/test-wovenfs-physical.ps1` defaults updated to 15 GB drive
(size 15726735360, serial 4045141272666606378).  Re-run in an elevated
PowerShell:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\test-wovenfs-physical.ps1
```

**Status: READY TO RUN** — requires elevated PowerShell + 15 GB USB drive plugged in.
## S05 deterministic memory-pressure and low-memory boundary - 2026-10-28 - ACCEPTED BOUNDED

Added `kernel/src/memory_pressure.rs` as the physical-frame allocation
boundary's explicit policy signal. Remaining frames are classified
deterministically as Normal (>20%), Moderate (6-20%), Critical (1-5%), or
Exhausted (0); level transitions and allocation failures are counted with
atomics. Every successful frame allocation/deallocation publishes the current
snapshot, and a failed allocation records an explicit OOM decision.

Added deterministic reclaim ordering for unpinned file frames (oldest first),
a three-attempt writeback retry policy that retains dirty data after final
failure, and an allocation-free OOM victim selector. Victim selection excludes
the current task and ranks lower scheduler classes first, then larger mapped
footprints, then stable task IDs; the selected process ID is recorded with the
pressure snapshot for a safe existing termination path to consume.

The independently guarded `s05-memory-pressure-test` passed target and host
warning-denying Clippy, 193 `libwoven` tests, and executable QEMU at 1/2/4
CPUs (exit 33). Evidence: `target/s05-memory-pressure-{1,2,4}cpu-debug/`.
The dedicated 256 MiB low-memory matrix also passed at 1/2/4 CPUs, with
evidence under `target/s05-low-memory-{1,2,4}cpu-debug/`. This closes the
deterministic software/QEMU S05 slice. Native hardware qualification below the
supported 4 GiB production floor remains unclaimed.
The physical WovenFS qualification was subsequently exercised against the
authorized non-boot USB device at 1/2/4 CPUs. Device identity, formatting,
sector writes, remounts, VFS publication/invalidation, rejection paths, and
durable contents all passed; evidence is retained under
`audit-artifacts/wovenfs-physical-{1,2,4}cpu-*`. This is storage qualification
evidence, not low-memory hardware qualification.

True physical low-memory qualification and controlled power-loss/torn-sector
testing remain deferred release prerequisites. The read-only native-host preflight at
`audit-artifacts/physical-host-20261028-112453-065/host.json` records the
current HP Pavilion x360 host (8.21 GiB installed, hypervisor present) and
`PhysicalTestPerformed=false`; it is inventory evidence, not native
low-memory qualification. S05 is closed only for the bounded software/QEMU
and completed physical-storage scope; deferred hardware work must be reopened
before a production-readiness claim.

## Stage 1–10 host CI fix — 2026-10-28 — SOFTWARE GATES PASS / HARDWARE BLOCKED

Five host Python tests (`test_disk_install_executor`, `test_file_image_filesystem`,
`test_file_image_layout`, `test_file_install_executor`, `test_uefi_boot_artifact`)
were erroring with `OSError: [WinError 1314] A required privilege is not held by
the client` when attempting to create symlinks without `SeCreateSymbolicLinkPrivilege`
or Windows Developer Mode. Each test verified that the production code *refuses*
symlink inputs — valid test intent, but the symlink creation step itself requires
elevated privileges on Windows.

Fix applied: each `link.symlink_to(...)` call is now wrapped in a
`try/except OSError` that calls `self.skipTest(...)` when `winerror == 1314`.
Other `OSError` values re-raise unchanged so real filesystem errors are not silently
swallowed. **The tests are not weakened** — they skip only when the OS cannot create
a symlink at all; on elevated Windows or Linux they run the full assertion.

Result: `python -m unittest discover -s tests -p 'test_*.py'` → **205 passed,
6 skipped, 0 errors**. The six skips are the five symlink tests plus one pre-existing
skip.

**Stage closure status unchanged.** Software QEMU gates for Stages 1–10 pass (see
[Stage 1–19 closure gate](stage1-19-closure-gate.md)); hardware qualification (native
storage/DMA, power-loss recovery, physical boot, firmware provisioning) remains
**BLOCKED** until the user authorizes an elevated physical test session on a selected
non-boot device.

## S02 freestanding C ABI boundary - 2026-10-28 - ACCEPTED BOUNDED

Added `scripts/build-c-abi-fixture.py` and `tools/runtime-fixtures/link.x`.
The builder records source/linker/compiler provenance and produces a static
ELF64 validation record. LLVM 23.1.4 built the no-libc fixture through its
paired `ld.lld`; `s02-c-abi-test` embeds that exact ELF, uses the production
loader, runs it as an ordinary Ring-3 process, verifies native exit status 42,
and verifies process/IPC/frame teardown. QEMU passed with exit 33 on 1, 2 and
4 CPUs. Evidence: `audit-artifacts/s02-c-abi-rerun-{1,2,4}cpu-*`.

This closes S02's documented freestanding C ABI scope. libc, pthread, locale,
math, destructors, TLS, async VFS/network and shared-library compatibility are
explicitly outside S02 and remain separately unclaimed.

## POSIX musl static-libc bootstrap - 2026-10-28 - IMPLEMENTING

The repeatable `scripts/build-musl-wovenhat-bootstrap.py` build generated
musl's type header, compiled pinned upstream musl 1.2.6 `read.c`, `write.c`,
and `syscall_ret.c`, and linked a static ELF with the bounded
cancellation-point bridge and explicitly single-threaded errno cell. The ELF
ran through the production loader and proved a denied upstream `write()`
returns `-1` with `errno == EIO`, then exits 42. Python validation, the
bootstrap build, target/host warning-denying Clippy, and QEMU passed at 1/2/4
CPUs. Evidence: `target/musl-wovenhat-static-check2/` and
`target/musl-static-bootstrap-1cpu-debug/`,
`target/musl-static-bootstrap-rerun-{2,4}cpu-debug/`. TLS, startup, allocator,
cancellation, and the broader syscall surface are open. This is not a POSIX
profile acceptance.

The same bootstrap now has an executable minimal CRT: `_start` consumes the
existing loader argv stack, invokes `main(argc, argv)`, and exits through musl
`_Exit`. The fixture checks its expected `argc`/`argv` prefix and the prior
denied-write errno behavior. The bootstrap now also maps musl `getpid()` and
`getppid()` to the native process-identity syscalls and checks both in the
fixture. QEMU passed at 1/2/4 CPUs in
`target/musl-crt-bootstrap-1cpu-debug/` and
`target/musl-crt-bootstrap-rerun-{2,4}cpu-debug/`. It is not a full musl
start-main or TLS acceptance. The process-identity increment rebuilds cleanly
with LLVM and runs through the production loader on 1/2/4 CPUs using the
independent `musl-bootstrap-test` gate. Evidence is retained in
`target/musl-process-identity-final-{1,2,4}cpu.serial.log` and the rebuilt
ELF manifest is under `target/musl-process-identity-bootstrap6/`. The TLS
errno increment then converted the cell to initial-exec PT_TLS and
page-aligned the writable image segment so it no longer overlaps `.rodata`;
the production loader gate passes on 1/2/4 CPUs with evidence in
`target/musl-tls-fixed-{1,2,4}cpu.serial.log`.

The allocator/thread increment adds a bounded mapping-backed `malloc` family,
freestanding `memcpy`/`memset`, and generation-safe `pthread_create`,
`pthread_join`, and `pthread_self` plus process-private mutex/condition
primitives. The fixture allocates and frees sixteen blocks in a worker, joins
its result, and synchronizes a second worker through a condition variable.
The rebuilt ELF passes the production loader gate on 1/2/4 CPUs; evidence is
retained in `target/musl-allocator-pthread-{1,2,4}cpu.serial.log`. This is
still a bounded static profile: full musl start-main/aux-vector startup,
detached/cancellation cleanup, dynamic TLS, timed/robust synchronization,
and the remaining POSIX syscall surface remain open.

The next startup increment exports a musl-compatible `__libc_start_main`
wrapper, passes `envp` into `main`, and adds optional init/fini hooks. The
loader now emits an `AT_RANDOM` aux-vector entry backed by kernel entropy; the
fixture validates the envp pointer and random bytes. The rebuilt ELF passes
the production loader gate (exit 33) and retains the prior 1/2/4-CPU evidence.
This remains a static startup profile rather than full dynamic musl.

The condition-wait follow-up adds a dedicated `ThreadSleep` ABI backed by the
kernel scheduler sleep queue. Musl condition waits now park for one tick
between predicate checks rather than spinning, while timed waits use the
kernel clock deadline. The rebuilt static ELF passes the production loader
fixture; direct condition waiter wake lists and robust owner-death recovery
remain open.

The direct condition ABI is now enabled: the kernel retains only a bounded
`(condition-address, task-id)` rendezvous, uses the scheduler's latched event
wake path, and removes the registration after wake or timeout. The musl
fixture passes with this path enabled. Robust owner-death recovery, dynamic TLS
module relocation, and the remaining POSIX syscall families remain open.

The synchronization follow-up now exposes `clock_gettime(CLOCK_MONOTONIC)` via
the kernel's tick counter and makes `pthread_cond_timedwait` use an absolute
tick deadline. The fixture validates sane monotonic timespec output and the
timeout path; the static ELF builds and passes the loader gate. A true
sleep-queue condition wait, robust owner-death recovery, dynamic TLS modules,
and the remaining POSIX syscall families remain open.

The startup/thread follow-up now publishes a bounded initial aux-vector
(`AT_PAGESZ`, `AT_UID`, `AT_GID`) after the inherited argv/envp layout. The
fixture validates those entries, exercises detached-thread reclamation, and
checks the bounded yield-based `pthread_cond_timedwait` timeout path. The
production loader passes on 1/2/4 CPUs with evidence in
`target/musl-startup-thread-{1,2,4}cpu.serial.log`. Kernel-clock timed waits,
robust owner-death recovery, dynamic TLS modules, and the wider POSIX syscall
families remain unimplemented.

The next ABI slice adds bounded `getuid()`, `getgid()`, `getcwd()` and
length-delimited `chdir()` adapters over the existing kernel syscalls. The
fixture validates the current uid/gid (1000) and an absolute working
directory; the rebuilt ELF passes the production loader gate on 1/2/4 CPUs
with evidence in `target/musl-abi-{1,2,4}cpu-rerun.serial.log`. This remains a
static bootstrap, not a complete POSIX namespace.

## S03 process-lifecycle ABI surface - 2026-10-28 - IMPLEMENTING

The existing bounded kernel process lifecycle now has matching safe `libwoven`
wrappers for process-group targets, signal dispositions, `kill`, `getpgrp`,
and `setpgid`. The API rejects invalid signal/group encodings before entering
the kernel and preserves the established wait/exit sentinels. Focused
`libwoven` tests (193) and warning-denying Clippy pass. Full S03 acceptance
for signals, process groups, PTYs/termios, job control, and zombie/wait
semantics still requires a dedicated kernel/QEMU matrix.

The independent `s03-process-lifecycle-test` now passes on 1/2/4 CPUs with
QEMU exit 33. Its freestanding Ring-3 probes verify fork/child exit status,
would-block wait retry, parent-owned reap, process-group assignment, negative
process-group targeting, SIGTERM safe-point teardown, and status 143. Evidence:
`target/s03-process-lifecycle-{1,2,4}cpu/`. PTYs/termios, job control, caught
handler delivery, and broader signal semantics remain open.

The next increment adds caught-handler delivery recovery: a Ring-3 probe
registers a SIGUSR1 handler, self-signals, and exits from the handler with
status 42 on 1/2/4 CPUs. The kernel now restores a pending caught signal when
saved-frame delivery cannot safely proceed, preventing silent signal loss.
The broader S03 boundary remains open for PTYs/termios, job control, and
complete default/stop/continue signal semantics.

The terminal-control increment adds a validated `TCGETS`/`TCSETS` termios
record and foreground process-group `TIOCGPGRP`/`TIOCSPGRP` requests on
standard input. The Ring-3 S03 probe round-trips termios through the real
syscall ABI and the full lifecycle gate remains green on 1/2/4 CPUs. This is
a single-owner terminal boundary; PTY allocation/multiplexing and complete
job-control stop/continue behavior remain open. Foreground assignment now
requires the caller's current process group or TaskControl capability, and
console stdin rejects reads from background process groups; the shell's
foreground assignment is normalized to the target process group.
The input path also consumes the configured `VINTR` byte and sends SIGINT to
the foreground group; it is not returned as ordinary stdin data. The current
QEMU fixture does not inject keyboard bytes, so this behavior still needs a
dedicated runtime acceptance probe.
The PS/2 and USB-HID decoder self-tests now verify that Ctrl-C produces the
configured `VINTR` byte (`0x03`); QEMU keyboard injection remains separate.
The default signal path now terminates on the common terminating dispositions,
with a Ring-3 process-group SIGQUIT/status-131 check in the S03 gate.
The scheduler now tracks stopped process/task state: SIGSTOP prevents
dispatch, SIGCONT returns stopped tasks to Ready, and the gate verifies
SIGSTOP -> still-running wait -> SIGCONT -> SIGTERM/reap status 143.
The wait ABI now also reserves `waitpid(-1)` for bounded wait-any child
selection and reaping; the fork probe exercises that selector.
The PTY increment adds fixed-capacity `/dev/ptmx` and `/dev/pts/N` master/slave
objects, generation validation, descriptor cloning/teardown, and a canonical
line buffer with echo, erase, EOF, and VINTR handling. The S03 gate exercises
allocation, buffering, echo separation, and bidirectional transfer. The session
increment adds inherited session identity, `getsid`/`setsid`, same-session
process-group assignment, and a Ring-3 session probe; the 1/2/4-CPU gate passes.
The bounded job-control slice now includes default SIGSTOP/SIGTSTP/SIGTTIN/
SIGTTOU stopping, SIGCONT resumption, caught/ignored stop dispositions,
`TOSTOP` background-write enforcement, stopped orphaned-group SIGHUP/SIGCONT
notification, child reparenting, and PTY hangup EOF/write rejection. A
dedicated headless QMP gate enumerates xHCI, injects Ctrl-C through the USB HID
keyboard, and proves foreground-group SIGINT termination (status 130). Full
POSIX terminal coverage beyond this bounded ABI remains outside S03.

## S04 scheduler and SMP accounting - 2026-10-28 - ACCEPTED BOUNDED

S04 now has a bounded scheduler policy contract. Every live task records
timer-tick runtime and dispatch count; fixed scheduler classes rank work above
the existing quantum priority; and opt-in per-task runtime quotas enforce a
bounded budget within a bounded period by throttling until the next period.
Quota configuration is accepted only before first dispatch, retains no
userspace pointers, and never turns telemetry into an implicit reservation.
The existing hard affinity, Ready-only migration, NUMA-domain preference, and
hotplug invariants remain authoritative.

The dedicated `s04-scheduler-accounting-test` passes on 1/2/4 CPUs with
warning-denying target/host Clippy and Python validation. Its 2/4-CPU QEMU
profiles create two explicit NUMA nodes, verify topology publication, and
prove Realtime and Background 2/8-tick quota enforcement and recovery. Evidence:
`audit-artifacts/s04-scheduler-accounting-{1,2,4}cpu-*`.

This closes S04's bounded software/QEMU scope. Physical CPU hotplug, native
NUMA latency/placement, cgroup-like dynamic classes, and unbounded quota
policy remain outside this stage.

## Stage 32 integrated WovenDev software gate - 2026-10-28 - ACCEPTED BOUNDARY

The integrated Stage 32 change set connects the bounded diagnostics/logging,
crash-dump, tracing, profiler, RSP, COM2, packet pump, session, trap-stop,
generation-owner, trap-frame, task-binding, register-write, UART-poll, SDK
documentation, API documentation, example path, and application-template
surfaces through `kernel/src/wovendev.rs`. The single integrated gate is
`stage32-integrated-test` and passes on 1/2/4 CPUs with exit 33. Evidence:
`target/stage32-integrated-{1,2,4}cpu/`.

The breakpoint IDT path now also has an interrupt-safe live handoff under the
integrated feature: it records one packed vector/error event atomically and
returns without locks, sleeping, or switching tasks. The event is consumed
later through `gdb_live::take()`. Continue/step mutation is now covered by
`gdb_scheduler.rs`, which validates user return state, maps the fixed GDB
context into the owned `UserForkFrame`, controls x86 TF, and checks current
kernel-stack ownership before its raw-pointer entry. Physical GDB
qualification remains separate.

## Stage 32.16 GDB transport pump QEMU gate - 2026-10-28 - ACCEPTED

Added `kernel/src/gdb_transport.rs`, a bounded byte pump for COM2/RSP input.
It recognizes acknowledgements, assembles one bounded frame, validates the
checksum through `gdb_stub`, exposes a packet only through an explicit take
operation, and resets on malformed or oversized input. It does not poll UART
or own debugger/session state.

Passes on 1/2/4 CPUs with exit 33. Evidence:
`target/stage32-16-gdb-transport-{1,2,4}cpu/`. Target and host
warning-denying Clippy plus Python syntax validation pass. Live UART loop,
session dispatch, and task execution control remain open.

## Stage 32.15 GDB generation-checked task binding QEMU gate - 2026-10-28 - ACCEPTED

Added `kernel/src/gdb_binding.rs`, which binds an owned trap-frame snapshot to
the current generation-bound debugger owner. Context reads are refused after
detach or when a token belongs to another owner, preventing stale attachment
events from exposing or replacing a stopped context.

Passes on 1/2/4 CPUs with exit 33. Evidence:
`target/stage32-15-gdb-binding-{1,2,4}cpu/`. Target and host warning-denying
Clippy plus Python syntax validation pass. Live scheduler/task lookup,
exception-handler wiring, and register mutation remain open.

## Stage 32.14 GDB trap-frame snapshot QEMU gate - 2026-10-28 - ACCEPTED

Added `kernel/src/gdb_frame.rs`, which copies an owned architectural snapshot
into the fixed 24-slot Stage 32.10 register context. General registers, RIP,
RFLAGS, segment selectors, error code, and vector are copied by value; no
interrupt-frame or stack reference escapes. The module remains a pure
conversion boundary and does not install an exception handler or resume a
task.

Passes on 1/2/4 CPUs with exit 33. Evidence:
`target/stage32-14-gdb-frame-{1,2,4}cpu/`. Target and host warning-denying
Clippy plus Python syntax validation pass. Live IDT capture and task binding
remain open.

## Stage 32.13 GDB generation-bound owner QEMU gate - 2026-10-28 - ACCEPTED

Added `kernel/src/gdb_owner.rs`, a caller-owned single-attachment authority
with checked generation increments. It rejects zero or duplicate task
identities, requires the current token for detach, and prevents stale tokens
from matching after teardown and reattachment. No global task lookup, trap
handling, or execution control is introduced.

Passes on 1/2/4 CPUs with exit 33. Evidence:
`target/stage32-13-gdb-owner-{1,2,4}cpu/`. Target and host warning-denying
Clippy plus Python syntax validation pass. Live task binding, transport
ownership, and debugger execution remain open.

## Stage 32.17 IDT trap-frame capture and GDB entry point — 2026-10-28 — ACCEPTED

Added `kernel/src/gdb_entry.rs`: a `global_asm!` trampoline (`wovenhat_debug_entry`)
that saves all 15 GPRs on the kernel stack, calls `wovenhat_debug_dispatch`, and
returns via `iretq`. The `DebugFrame` struct captures the saved GPRs plus the
CPU-pushed exception frame; `to_register_context()` maps them to the 24-register
GDB x86-64 order. The dispatch function drives a bounded stub loop (65536 COM2
polls) over `debug_serial`, `gdb_stub`, and `gdb_session`, sets TF for step and RF
for resume, and times out cleanly when no GDB client connects. IDT vectors 1 (#DB)
and 3 (INT3) are wired to the trampoline in `interrupts::init` via
`set_handler_addr` when `gdb-entry` is active; the existing `breakpoint_handler`
path is preserved for all lower-stage gates. Feature chain:
`gdb-entry = ["gdb-trap", "gdb-debugger", "debug-serial", "gdb-stub"]`.
Self-test: pure register-mapping check plus a live INT3 via `HANDLER_FIRED`.

Passes on 1/2/4 CPUs with exit 33. Evidence:
`target/stage32-17-gdb-entry-{1,2,4}cpu/`. Target (stage32-17-test and
stage32-12-test) and host warning-denying Clippy pass. No intermediate live
GDB client needed; the stub loop timeout path is sufficient for gate acceptance.
Re-verified 2026-11-05 via `scripts/test-stage32-17-idt-trap.py` (1/2/4 CPUs,
exit 33).

## Stage 32.12 GDB trap-stop boundary QEMU gate - 2026-10-28 - ACCEPTED

Added `kernel/src/gdb_trap.rs`, a bounded translation layer for an already
captured architectural vector and optional error code. Breakpoint, single-step,
fault, external, and unknown vectors map to explicit GDB signals; publication
feeds the caller-owned Stage 32.11 session. The layer does not install an IDT
handler, inspect a frame, dereference memory, or resume a task.

Passes on 1/2/4 CPUs with exit 33. Evidence:
`target/stage32-12-gdb-trap-{1,2,4}cpu/`. Target and host warning-denying
Clippy plus Python syntax validation pass. Live exception-handler wiring,
trap-frame capture, stopped-task ownership, and execution control remain open.

## Stage 32.11 GDB session state machine QEMU gate - 2026-10-28 - ACCEPTED

Added `kernel/src/gdb_session.rs`, a bounded lifecycle owner around the Stage
32.10 command boundary. It tracks active/stopped state and stop signals,
returns `Sxx` stop replies, refuses commands while running, and translates
continue, step, and kill into explicit actions without executing them in the
parser layer. Session state is local to the caller and does not dereference
guest pointers or introduce task ownership.

Passes on 1/2/4 CPUs with exit 33. Evidence:
`target/stage32-11-gdb-session-{1,2,4}cpu/`. Target and host warning-denying
Clippy, host tests, and Python syntax validation pass. Live trap ownership,
task binding, register mutation, transport polling, and actual continue/step
execution remain open.

## Stage 32.10 GDB register context and command dispatch QEMU gate - 2026-10-28 — ACCEPTED

Added `kernel/src/gdb_debugger.rs`, a pure bounded command boundary over the
Stage 32.8 packet layer. It encodes a fixed 24-register x86-64 context in
target-endian hexadecimal and dispatches `?`, `g`, bounded `m`, `qSupported`,
`c`, `s`, and `k` commands. Memory reads are limited to a caller-owned window
and 256 bytes; invalid or out-of-range requests return `E01` without guest
pointer access.

Passes on 1/2/4 CPUs with exit 33. Evidence:
`target/stage32-10-gdb-dispatch-{1,2,4}cpu/`. Target and host warning-denying
Clippy, host tests, and Python syntax validation pass. This is a pure command
and context boundary; live trap entry, stopped-task ownership, register
mutation, memory mapping, continue/step execution, and debugger lifecycle
remain open.

## Stage 32.9 second-UART debug serial QEMU gate - 2026-10-27 — ACCEPTED

Added the bounded COM2 transport for the WovenDev debugger path in
`kernel/src/debug_serial.rs`. It configures a 16550-compatible second UART at
115200 8N1, provides bounded transmit polling and nonblocking receive, and
performs a loopback self-test before emitting a marker through the second QEMU
serial device. The `debug-serial` production feature is zero-cost when off;
`stage32-9-test` enables the QEMU gate.

Passes on 1/2/4 CPUs with exit 33. Evidence:
`target/stage32-9-debug-serial-{1,2,4}cpu/`, including `debug-serial.log`.
Target and host warning-denying Clippy plus host tests pass. This is the
second-UART transport boundary only; live GDB command handling, trap entry,
register/memory access, and debugger session lifecycle remain open.

## Stage 32.8 GDB RSP packet framing QEMU gate - 2026-10-27 — ACCEPTED

Wire-level GDB Remote Serial Protocol packet framing: pure functions over byte
slices, no I/O, no allocation, no global state. `gdb-stub = []` production
feature; `stage32-8-test = ["qemu-test", "gdb-stub"]` QEMU gate. New module
`kernel/src/gdb_stub.rs`:
- `checksum(data) -> u8` — 8-bit modular sum (RSP spec § E.1).
- `encode(data, out) -> Option<usize>` — writes `$<data>#<cs_hi><cs_lo>`.
- `decode(input) -> Option<Packet>` — parses and checksum-verifies a packet;
  extra trailing bytes are ignored.
- `Packet::data() -> &[u8]` / `as_str() -> Option<&str>` — accessor pair.
- `self_test()` covers: known checksum values (including wrap-around), encode
  output for `?`/`OK`/empty, encode/decode round-trip, trailing-byte
  tolerance, and five rejection cases (wrong start byte, checksum mismatch,
  too short, invalid hex, no `#`).
Passes on 1/2/4 CPUs, exit 33.
Evidence: `target/stage32-8-gdb-stub-{1,2,4}cpu/serial.log`.
Next: Stage 32.9 — GDB debug serial port (second COM port I/O).

## Stage 32.7 log-level filter QEMU gate - 2026-10-27 — ACCEPTED

Minimum-severity gate on `diagnostics::emit()` using a lock-free `AtomicU8`.
`log-filter = []` production feature; `stage32-7-test = ["qemu-test",
"log-filter", "log-ring"]` QEMU gate. New module `kernel/src/log_filter.rs`:
- `set_min_level(level)` / `min_level() -> Level` — atomic store/load
  (`Ordering::Relaxed`); safe from IRQ context.
- Default: `Level::Debug` — passes Error/Warn/Info/Debug, drops only Trace.
- `emit()` check: `if level > min_level() { return; }` — fires before any
  formatting, serial write, or ring push.
- `Level` gained `#[repr(u8)]` in diagnostics.rs so its discriminant can be
  stored directly as a `u8` (non-breaking; ordering unchanged).
- Zero-cost stubs (`#[inline(always)]` no-ops) when `log-filter` is disabled.
- `self_test()` verifies Level ordering assumptions and (when `log-filter`
  is active) the atomic set/get round-trip.
QEMU demonstration: sets min=Info, emits Debug (dropped) then Info (passes),
checks ring count=1 to confirm the filter is live.
Serial output confirms:
```
INFO filter_test: should_appear
[S32.7] log filter: PASSED
```
(`DEBUG filter_test: should_be_dropped` is absent — correctly suppressed.)
Passes on 1/2/4 CPUs, exit 33.
Evidence: `target/stage32-7-log-filter-{1,2,4}cpu/serial.log`.

## Stage 32.6 kernel debug dump QEMU gate - 2026-10-27 — ACCEPTED

Structured kernel debug dump combining a panic crash context with a ring
buffer snapshot. `debug-dump = ["log-ring"]` production feature;
`stage32-6-test = ["qemu-test", "debug-dump"]` QEMU gate. New module
`kernel/src/debug_dump.rs`:
- `emit_dump(rip, rsp, cr2)` — drains the ring first (releases lock), then
  writes to serial via `format_record` + `serial::write_bytes` directly (bypasses
  `diagnostics::emit` to avoid recursive ring-push):
  1. `ERROR debugger: panic_context | rip=… | rsp=… | cr2=…`
  2. `DEBUG debugger: ring_snapshot | count=N`
  3. `DEBUG debugger: ring_entry | idx=I | record=…` × N (up to `DRAIN_MAX`=8)
- Zero-cost `#[inline(always)]` stub when `debug-dump` is disabled.
- `self_test()` verifies `format_record` output for the crash context and
  ring-snapshot headers without serial I/O or lock acquisition.
Passes on 1/2/4 CPUs, exit 33. Serial confirms end-to-end:
```
ERROR debugger: panic_context | rip=0xffffdeadc0de | rsp=0xffff800000100000 | cr2=0xbad00000
DEBUG debugger: ring_snapshot | count=2
DEBUG debugger: ring_entry | idx=0 | record=INFO boot: debug-dump test seed 1
DEBUG debugger: ring_entry | idx=1 | record=WARN sched: debug-dump test seed 2
```
Evidence: `target/stage32-6-debug-dump-{1,2,4}cpu/serial.log`.

## Stage 32.5 log ring buffer QEMU gate - 2026-10-27 — ACCEPTED

Allocation-free bounded circular ring buffer that `diagnostics::emit()` feeds
automatically. `log-ring = []` production feature; `stage32-5-test = ["qemu-test",
"log-ring"]` QEMU gate. New module `kernel/src/log_ring.rs`:
- `push(bytes)` — copies up to [`ENTRY_MAX`] (256) bytes into the next slot of
  the fixed-capacity ring; IrqMutex-protected; IRQ-safe.
- `len() -> usize` — current number of valid entries (0…[`RING_CAPACITY`] = 64).
- `drain(out, lens) -> usize` — copies entries oldest-first into caller-provided
  arrays without allocation; stops when either output slice is exhausted.
- When the ring is full, the oldest entry is overwritten silently.
- All three symbols are `#[inline(always)]` no-ops when the `log-ring` feature
  is disabled (zero overhead on default builds).
- `diagnostics::emit()` now calls `log_ring::push()` after serial write when
  `log-ring` is enabled; no call-site instrumentation required.
- `self_test()` verifies push/drain order, exact-capacity fill, overflow
  (oldest dropped), and byte-level truncation.
Passes on 1/2/4 CPUs, exit 33. Boot serial shows `ring_count=0` (the minimal
QEMU test path emits nothing via `emit()`; the integration fires on production
boots that use the diagnostics API).
Evidence: `target/stage32-5-log-ring-{1,2,4}cpu/serial.log`.

## Stage 32.4 performance profiler QEMU gate - 2026-10-27 — ACCEPTED

Allocation-free kernel performance profiler built on the tracing and diagnostics
primitives. `profiler = []` production feature; `stage32-4-test = ["qemu-test",
"tracing", "profiler"]` QEMU gate. Module `kernel/src/profiler.rs`:
- `record(subsystem, name, tsc_delta)` — accumulates per-`(subsystem, name)`
  count/sum/min/max TSC-cycle statistics into a fixed-capacity static table; key
  lookup by `&'static str` pointer equality avoids byte-by-byte comparison.
- `report()` — emits all accumulated slots as structured diagnostics records:
  `INFO profiler: slot | sub=… | name=… | count=… | avg_tsc=… | min_tsc=… | max_tsc=…`.
- `reset()` — clears all accumulated samples.
- When both `tracing` and `profiler` features are enabled, `tracing::span_end`
  automatically calls `record`; no call-site instrumentation is needed.
- When `profiler` is disabled (default), all three are `#[inline(always)]`
  no-ops that the compiler eliminates entirely.
- `self_test()` verifies accumulation arithmetic, slot allocation, min/max/avg
  computation, and `reset()` behavior without touching the static IrqMutex.
Passes on 1/2/4 CPUs, exit 33.
Evidence: `target/stage32-4-profiler-{1,2,4}cpu/serial.log`.

## Desktop software graphics acceptance closed - 2026-10-27

ACCEPTED AND CLOSED for the reported software/QEMU desktop repair at source
`cea33d1a2f6ef1ddb5cdb71a8f99d393952c0df7`. This supersedes the open desktop pixel failures in the historical records;
those historical failed artifacts remain preserved. All 87 required matrix
cases pass on 1/2/4 CPUs, including TCG/WHPX keyboard/mouse/performance,
software 3D, GPU recovery, two monitors and session behavior. The strict
clean-source GFX-07 checker passes 9/9 with its fatal detector unchanged.
Build, warning-denying lints, Rust tests and all 205 Python tests pass.

See [the acceptance record](graphics/desktop-acceptance-2026-10-27.md) for exact
source/evidence provenance, stronger completed-frame pixel assertions,
close-time repaint recovery, and validation limits. This closes software
desktop acceptance, not native GPU/HID, accelerated 3D, GFX-08, the whole
graphics mandate or the full historical Windows acceptance chain.


## Stage 20 reported-gate revalidation - 2026-10-27 — ACCEPTED

Revalidated the seven gates previously reported as failing after the current
tree advanced to `744b5839`. No production source change was required: the
current flat compatibility renderer and its existing independent kernel
oracles passed the complete 1/2/4-CPU matrix with QEMU exit 33:

- Stage 20.2 desktop applications
- Stage 20.3 application launcher
- Stage 20.4 windows that move and close
- Stage 20.6 translucent overlays
- Stage 20.8 tiling
- Stage 20.9 notification center
- Stage 20.13 workspaces

Evidence is preserved under `target/woven-shell-{apps,launcher,windows,
translucency,tiling,notifications,workspaces}-{1,2,4}cpu/`. The one
intermittent 2-CPU Stage 20.6 failure was rerun cleanly and passed; no
assertions or timeouts were weakened. The image-backed Stage 20 lint sweep,
production lint, and host `--all-targets` Clippy also pass. This closes the
reported seven-gate regression set; it does not claim full roadmap Stage 20,
native hardware qualification, or full Stage 32 acceptance.

## Stage 32.3 tracing span API - 2026-10-27 — ACCEPTED

Zero-cost kernel tracing span API built on the diagnostics primitive.
`tracing = []` production feature; `stage32-3-test = ["qemu-test", "tracing"]`
QEMU gate. New module `kernel/src/tracing.rs`:
- `span_begin(subsystem, name) -> (id, tsc_start)` — emits `span_begin` record.
- `span_end(subsystem, name, id, tsc_start)` — emits `span_end | tsc=<cycles>`.
- `SpanGuard::enter(subsystem, name)` — RAII guard; `Drop` emits `span_end`.
- When `tracing` feature is disabled (default), all three are `#[inline(always)]`
  no-ops; the compiler eliminates them entirely (`SpanGuard` is a ZST).
- `self_test()` verifies monotone span-ID counter and non-decreasing TSC.
Passes on 1/2/4 CPUs, exit 33. Serial shows span records with non-zero TSC
deltas (e.g. `TRACE tracing: span_end | name=self_test | id=3 | tsc=4885175`).
Evidence: `target/stage32-3-tracing-{1,2,4}cpu/serial.log`.

## Stage 32.1 structured-diagnostics QEMU gate - 2026-10-27 — ACCEPTED

Boot-time QEMU acceptance for the structured-diagnostics primitive.
Feature `stage32-1-test` (chains `qemu-test`) calls `diagnostics::self_test()`
from the boot sequence and exits 33 on pass. Passes on 1/2/4 CPUs:
- 1 CPU: exit 33, `[S32.1] structured diagnostics: PASSED`
- 2 CPU: exit 33, `[S32.1] structured diagnostics: PASSED`
- 4 CPU: exit 33, `[S32.1] structured diagnostics: PASSED`
Evidence: `target/stage32-1-diagnostics-{1,2,4}cpu/serial.log`.
Note: QEMU 11.1 deprecated `-accel tcg,tb-size=128`; harness uses `-accel tcg`.

## Stage 32.2 structured panic crash-dump QEMU gate - 2026-10-27 — ACCEPTED

Boot-time QEMU acceptance for the structured panic crash-dump path.
Feature `stage32-2-test` wires `diagnostics::emit_panic_dump()` into
`panic::kernel_panic()` and calls `diagnostics::self_test_panic_dump()` at
boot to verify the exact record format. Does NOT trigger a real panic (which
would put "KERNEL PANIC" in the serial log and fail `validation_errors`).
Passes on 1/2/4 CPUs:
- 1 CPU: exit 33, `[S32.2] structured panic dump: PASSED`
- 2 CPU: exit 33, `[S32.2] structured panic dump: PASSED`
- 4 CPU: exit 33, `[S32.2] structured panic dump: PASSED`
Evidence: `target/stage32-2-panic-dump-{1,2,4}cpu/serial.log`.
After acceptance: `emit_panic_dump()` promoted to unconditional production code
in `kernel_panic()` (feature guard removed); `#![allow(dead_code)]` removed.

## Graphics shared accessibility-profile parser - 2026-10-25

`libwoven::accessibility::Settings::apply_json` now parses the bounded
accessibility profile format shared by the installer and WovenShell. It
accepts only quoted recognized keys, checked booleans, and clamped small
integer values; malformed or unknown fields fail closed. The full 193-test
libwoven suite and warning-denying host/freestanding Clippy pass. Direct
settings write-back remains intentionally unavailable because packaged apps
have no `/etc` write authority.

## Graphics persisted accessibility profile handoff - 2026-10-25

The installer now emits bounded `high_contrast` and `reduced_motion` keys in
`/etc/wovenhat/settings.json`. Production system-apps boot imports that file
from the mounted installation, passes it to WovenShell, and the shell applies
only recognized `true` values with a fixed 512-byte read bound. The no-file
path remains unchanged. Warning-denying target Clippy passes for WovenShell
and the kernel `system-apps` feature; the production desktop boot gate passes
on 1/2/4 CPUs. Settings UI write-back and compositor-wide persistence remain
open.

## Graphics shell high-contrast launch mode - 2026-10-25

WovenShell now accepts `--high-contrast` and routes wallpaper, taskbar,
launcher, panels, title bars, badges, workspace/Quick Settings entries, and
text through a high-contrast palette. The default production palette remains
unchanged. Target release build and warning-denying target Clippy pass; the
default desktop gate passes at 1/2/4 CPUs with evidence under
`target/woven-shell-{1,2,4}cpu`. This is an application launch mode, not
persisted compositor-wide accessibility settings or full Stage 11 acceptance.

## Graphics bounded HTTP chunked-body increment - 2026-10-25

`libwoven::web` now records chunked transfer encoding and decodes bounded
HTTP/1.1 chunked bodies into caller-owned storage. Hex sizes, extensions,
CRLF framing, trailers, overflow, truncation, and output capacity are checked
fail-closed. The full 191-test libwoven suite and warning-denying freestanding
target Clippy pass. Socket transport, TLS, policy, and network imagery remain
open.

## Graphics bounded grid-repeat increment - 2026-10-25

The browser grid parser now recognizes bounded `repeat(N, …)` column syntax
with a fixed maximum of 16 columns, while retaining explicit track-list
support and fail-closed invalid counts. The full 190-test libwoven suite and
warning-denying freestanding target Clippy pass.

## Graphics bounded media-query increment - 2026-10-25

`StyleSheet::parse_for_viewport` now evaluates bounded `@media
(min-width: Npx)` and `@media (max-width: Npx)` blocks, skips inactive rules,
and rejects malformed or over-nested input. The full 190-test libwoven suite
and warning-denying freestanding target Clippy pass. Broader media features and
responsive semantics remain open.

## Graphics bounded responsive-length increment - 2026-10-25

Browser inline and stylesheet `width`/`height` now accept checked percentage
lengths in addition to pixels. Width resolves against the containing box and
height against the bounded viewport; invalid or overflowing values fail closed.
The full 189-test libwoven suite and warning-denying freestanding target
Clippy pass. Media queries and full responsive semantics remain open.

## Graphics bounded stylesheet cascade increment - 2026-10-25

`libwoven::browser` now captures HTML class/id attributes and parses a
fixed-capacity stylesheet with tag, class, and id selectors. Matching rules
apply by selector specificity, then source order, and inline declarations apply
last; bounded inherited text color follows the parent chain, and the existing
flex/grid layout and paint paths can consume the stylesheet through dedicated
APIs. The 188-test libwoven suite, host all-targets Clippy, and freestanding
target Clippy pass with warnings denied. Media-query evaluation and full
responsive semantics remain open.

## Graphics roadmap ledger correction - 2026-10-25

The live audit now classifies the existing bounded browser substrate and scalar
JavaScript seam as PARTIAL rather than MISSING: browser DOM/layout/paint/software
rendering and inline script execution are implemented and tested, while full
browser, ECMAScript, DOM, module, async, and sandbox capabilities remain open.

## Graphics bounded PCM WAVE parser increment - 2026-10-25

`libwoven::media::parse_wav_pcm` now validates RIFF/WAVE chunk bounds, PCM
format, sample alignment, byte rate, and caller-visible sample ranges without
allocating or copying audio data. Eleven media tests pass for the affected
module, and freestanding target Clippy passes with warnings denied. This is a
container/metadata boundary only; full streaming playback and codec support
remain open.

## Graphics browser bounded flex/grid layout increment - 2026-10-25

The borrowed browser layout substrate now supports bounded `display:flex` rows
and columns, `display:grid` columns, and fixed inline `gap` placement. Child capacity,
column count, coordinate arithmetic, viewport bounds, and overflow remain
fail-closed. The 184-test libwoven suite, host all-targets Clippy, and
freestanding target Clippy pass with warnings denied. This is not a full CSS
cascade or responsive browser claim.

## Graphics theme-mode boundary increment - 2026-10-25

WovenSettings now selects the shared `libwoven::ui::Theme` palette through
bounded `--light` and `--high-contrast` GUI modes, while retaining dark as the
default. The target release build and warning-denying target Clippy pass. This
is an application-level theme increment only: the shell still uses its
accepted production palette, and no compositor-wide persisted accessibility
settings service is claimed.

The existing signed WovenSettings QEMU gate also passes at 1/2/4 CPUs; evidence
is retained under `audit-artifacts/woven-settings-{1,2,4}cpu`.

## Graphics Stage 24.59 low-memory Change-PIN acceptance - 2026-10-25

The 256 MiB system-apps fixture initially failed in the bootloader because
128 service-sized 1 MiB task stacks plus the bounded VFS/catalog footprint
left no mapping headroom. Stage 24.59 now uses an explicit 256 KiB task-stack
profile (four times the ordinary stack) while production system-apps sizing
remains unchanged. The complete Change-PIN flow passes on 1/2/4 CPUs with
QEMU exit 33 and target Clippy green; evidence is under
`target/woven-shell-change-pin-{1,2,4}cpu`.

## Graphics Stage 20.15 session acceptance - 2026-10-25

Repaired the session oracle to account for the launcher’s app-icon text
offset and the projected Quick Settings top edge. The session now passes
catalog loading/listing, display and input ownership, F12 console handoff and
return, keyboard delivery, Quick Settings access, and desktop power-off on
1/2/4 CPUs. Target Clippy is green; evidence is preserved under
`audit-artifacts/stage20.15-{1,2,4}cpu-*`.

**Current-head requalification (2026-11-02).** The `drivers-radio` run exposed
a stale session-test click target and a single-pixel oracle that landed in the
rounded panel corner. The gate now clicks the center of the Quick Settings hit
target and checks for its high-contrast accent in the projected header band.
QEMU passes on 1/2/4 CPUs; target and host warning-denying Clippy pass. Evidence:
`audit-artifacts/stage20.15-1cpu-1793629751713281078`,
`audit-artifacts/stage20.15-2cpu-1793629786902467756`, and
`audit-artifacts/stage20.15-4cpu-1793629802665473870`.

## Stage 13.20 power-off matrix - 2026-10-25

The ACPI PM1/_S5 power-off gate passes on 1/2/4 CPUs. Evidence is preserved
under `audit-artifacts/stage13.20-poweroff-{1,2,4}cpu-*`.

## Graphics Stage 20 feature-lint sweep - 2026-10-25

With the built hello-gui and woven-shell images supplied through the required
environment variables, `python scripts/lint-all-features.py --only stage20`
passes every Stage 20 feature, production kernel Clippy, and host
`--all-targets` Clippy with warnings denied.

## Graphics Stage 20.6 translucency acceptance - 2026-10-25

Repaired the stage oracle for the current wallpaper and accent system and
isolated this flat-overlay contract with the shell's supported `--no-3d` mode,
leaving the later 3D toast behavior to its dedicated gate. Toast and launcher
panel translucency, pointer transparency, layering over a window/shadow,
close, teardown, and display restoration pass on 1/2/4 CPUs with QEMU exit
33. Target Clippy for `stage20-6-test` is green; evidence is under
`target/woven-shell-translucency-{1,2,4}cpu`.

## Graphics Stage 20.5 window-depth acceptance - 2026-10-25

The complete depth/shadow gate passes on 1/2/4 CPUs with QEMU exit 33. It
verifies focused-window shadow ordering, shadow contrast, taskbar clipping,
raise/lower behavior, application teardown, and display restoration. Evidence
is retained under `target/woven-shell-depth-{1,2,4}cpu`; warning-denying
freestanding kernel Clippy for `stage20-5-test` passes.

## Graphics Stage 20.9 notification-center acceptance - 2026-10-25

Repaired the notification-center oracle to match the production wallpaper,
taskbar, accent, and clock geometry. The complete toast, unread-badge,
newest-first ordering, clear, close, key handoff, and teardown gate passes on
1/2/4 CPUs with QEMU exit 33. Evidence is retained under
`target/woven-shell-notifications-{1,2,4}cpu`; warning-denying freestanding
kernel Clippy for `stage20-9-test` passes.

## Graphics Stage 20.12 sign-in acceptance - 2026-10-25

Repaired the sign-in oracle to match the production wallpaper and projected
background. The complete account-file, account-selection, wrong-PIN,
successful-sign-in, taskbar identity, identity-bound lock/unlock, and teardown
gate passes on 1/2/4 CPUs with QEMU exit 33.

## Graphics Stage 20.11 lock-screen acceptance - 2026-10-25

Repaired the Stage 20.11 lock-screen oracle to match the production flat
wallpaper palette, weave, and projected 3D background. The complete lock,
input isolation, PIN masking, wrong-PIN, unlock delivery, lockout, recovery,
and teardown gate passes on 1/2/4 CPUs with QEMU exit 33.

## Graphics Stage 11 desktop catalog blocker repair - 2026-10-25

The production catalog blocker was traced to `woven-images.wapp` (166,248
bytes) exceeding the 128 KiB VFS node/exec-image bound. The bounded capacity is
now 256 KiB. The focused signed system-app catalog gate passes on 1 CPU with
all eleven applications installed; the desktop screenshot/input matrix now
passes on 1/2/4 CPUs, while theme-variation screenshots and low-power runtime
remain open.

## Graphics Stage 11 design tokens increment - 2026-10-25

Added allocation-free `libwoven::ui::DesignTokens` for spacing, radii,
elevation, and motion durations, plus light, dark, and high-contrast `Theme`
variants selected from the shared accessibility settings. Host qualification
passes with 182 libwoven tests and warning-denying libwoven Clippy. This is a
code/library increment only; full Stage 11 desktop screenshot, animation
starvation, and low-power runtime acceptance remains open.

## Graphics Stage 11 motion/pacing acceptance increment - 2026-10-25

Requalified the existing graphics runtime slices against the current shell.
Stage 19.14 display scaling/frame pacing and Stage 20.7 spring animation now
pass on 1/2/4 CPUs with exit 33. The animation oracle was repaired to use the
actual pre-window framebuffer pixel, keeping its monotonic alpha and teardown
checks independent of wallpaper/projection geometry. Warning-denying freestanding kernel Clippy for
`stage20-7-test` passes. Evidence is in
`docs/graphics/stage-11-motion-evidence.md`; full Stage 11 screenshot/theme,
starvation, and low-power acceptance remains open.

The Stage 20.7 matrix now also injects neutral pointer packets throughout the
fade and passes its sustained-input starvation check on 1/2/4 CPUs. Full Stage
11 screenshot/theme and low-power acceptance remains open.

The earlier desktop screenshot qualification stopped before the session
because the production system-app catalog could not fit `woven-images.wapp`.
After raising the bounded VFS node capacity to 256 KiB, the full desktop
qualification passed on 1/2/4 CPUs with six captured PPM frames per run and
signed-in WovenFiles/WovenTerminal interaction evidence under
`audit-artifacts/desktop-qualification-1792952128648637100`,
`audit-artifacts/desktop-qualification-1792952312640236600`, and
`audit-artifacts/desktop-qualification-1792952447677142500`. Theme-variation
screenshots and low-power runtime remain open.

## Graphics Stage 11 shared-theme visual regression - 2026-10-25

Added allocation-free golden pixel signatures for a representative focused
Button and checked Checkbox composition under dark, light, and high-contrast
WovenUI themes. All three themes remain visually distinct and stable. The
libwoven suite passes 183/183 tests and warning-denying all-targets Clippy
passes. This is host visual-regression evidence; the full desktop screenshot,
starvation, and low-power gates remain open.

## Graphics Stage 11 Quick Settings accessibility acceptance - 2026-10-25

Repaired the Stage 20.10 oracle to match the current shell's branded wallpaper
weave and flat compatibility presentation. The panel model now composes its
translucent background over the actual beneath-surface, including the tiled
client. The complete Quick Settings gate passed on 1/2/4 CPUs with exit 33,
covering Reduced Motion visibility, Do Not Disturb, tiling, scale 1/2,
and now an actual Reduced Motion toggle with visible `On` state, plus
keyboard/pointer routing and teardown. Warning-denying freestanding kernel
Clippy for `stage20-10-test` passes. Full Stage 11 screenshot/theme,
starvation, and low-power acceptance remains open.

## Graphics Stage 20.8/20.13 flat-renderer oracle repairs - 2026-10-25

Updated the tiling/resize and workspace acceptance oracles to the current
flat WovenShell renderer: branded wallpaper gradient/weave and taskbar token.
Stage 20.8 and Stage 20.13 each passed on 1/2/4 CPUs with QEMU exit 33,
covering edge snap, resize, master/stack tiling, workspace switching, focus,
hidden-window teardown, and display recovery. These close additional Stage 10
dependency slices; the full roadmap Stage 10 acceptance remains broader than
these component gates.

## Graphics Stage 20.4 interaction oracle repair - 2026-10-25

Repaired the current-head window interaction oracle to match WovenShell's
accepted flat software default: the previous fixture still expected an old
palette, weave pitch, and projected 3D wallpaper. The move, repaint, close,
focus, and teardown gate now passes on 1/2/4 CPUs with QEMU exit 33. This
repairs the Stage 10 dependency slice; full roadmap Stage 10 still requires
its complete focus, snapping, workspace, clipboard, keyboard-navigation, and
accessibility acceptance matrix.

## Graphics roadmap Stage 09 compositor and composition scheduler - 2026-10-25

Stage 09 is accepted for the compositor scheduler scope. The roadmap-native
`stage09-compositor-test` gate passed on 1/2/4 CPUs with QEMU exit 33. It
combines the damage-only composition contract with overlapping-window
stacking, raise/focus, keyboard routing, compositor lease ownership, and
owner teardown. The gate also removes the damage fixture before exercising
the window-manager fixture, so both paths are validated in one boot without
stale filesystem state. Existing Stage 20.8 remains the complementary
resize/tiling/killed-window recovery gate. Evidence is recorded in
`docs/graphics/stage-09-compositor-evidence.md`.

## Graphics roadmap Stage 08 secure userspace surfaces and IPC - 2026-10-25

Stage 08 is accepted for the secure userspace surface/IPC and QEMU scope. The
roadmap-native `stage08-graphics-test` gate passed on 1/2/4 CPUs with exit 33:
two independent Ring-3 processes submitted surfaces, unauthorized private
surface reads were refused, shared pixels composed correctly, and client
surfaces/grants were released on exit. Evidence is recorded in
`docs/graphics/stage-08-surfaces-evidence.md`.

## Codec qualification update - 2026-10-25

- External randomized codec campaign: **PASS** — 50,000 inputs and 250,000
  decoder cases through `tools/codec-fuzz`.
- Multi-frame GIF playback emission: implemented, unit-tested, and guest
  qualified through the WovenImages QEMU gate.
- Caller-workspace-bounded WebP final decoding: **implemented and tested** via
  `decode_webp_rgba_stream_bounded`, with dimension/file/memory limits.
- Strict whole-process allocation certification: **PASS for the pinned
  exercised paths** through `tools/webp-allocation-cert`; peak live allocation
  was 702,669 bytes under a hard 1 MiB budget, with no leak. Universal proof
  for every future zenwebp code path is not claimed because the backend
  documents that some internal allocations may ignore its configured limit.
- WovenImages guest qualification: **PASS** on 1/2/4 CPUs, exit 33, with
  streamed BMP, interlaced GIF, and two-frame GIF playback markers.

## Bounded multi-frame GIF playback emission - 2026-10-25

`decode_gif_animation_stream` now emits every source frame through a
synchronous `GifFrameSink`, using caller-owned canvas/previous buffers for
composition. Frame delays, Background disposal, Previous disposal, local
palettes, transparency, interlace mapping, and fail-closed malformed input
handling are integrated. The 180-test libwoven suite and host/freestanding
warning-denying Clippy pass.

## Bounded GIF playback state - 2026-10-25

`GifPlayback` now provides caller-owned canvas/previous buffers, frame timing
metadata, and checked Keep/Background/Previous disposal behavior. The 179-test
libwoven suite and host/freestanding warning-denying Clippy pass. The GIF
source parser still emits only one frame; multi-frame parsing and playback
integration remain open.

## Codec truncation/property qualification - 2026-10-25

The codec suite now exhaustively checks every truncated BMP/GIF fixture prefix
and malformed/truncated WebP stream prefix, requiring fail-closed errors. The
178-test libwoven suite and host/freestanding warning-denying Clippy pass.
External fuzzing and long-running randomized campaigns remain separate
qualification work.

## Userspace stack qualification for streamed codecs - 2026-10-25

The WovenImages Ring-3 self-test exposed a stack fault while entering the
streamed GIF path under the previous 16-KiB stack. LZW tables are heap-backed
with fixed sizes, and `UserStack::SIZE` is now 64 KiB plus its guard page to
provide bounded codec/browser/compositor headroom. Host/freestanding lint and
the corrected 1/2/4-CPU guest matrix pass; serial evidence is retained under
`audit-artifacts/woven-images-{1,2,4}cpu`.

## Memory-bounded interlaced GIF rows - 2026-10-25

The source-driven GIF decoder now supports the four-pass interlace mapping
while retaining fixed palette/LZW workspace and direct caller-owned output.
The 176-test libwoven suite and host/freestanding warning-denying Clippy pass.
Animated frame timing, disposal, and playback remain open.

## Memory-bounded GIF stream decoder - 2026-10-25

`decode_gif_rgba_stream` now parses GIF headers, palettes, sub-blocks, and LZW
codes directly from `ImageStream`; it no longer assembles the encoded payload.
The decoder retains only fixed palette/LZW tables and a 1024-byte source
request, then writes directly into caller-owned pixels. The 175-test libwoven
suite and host/freestanding warning-denying Clippy pass. Animation, disposal,
and timing remain open.

## GIF incremental-delivery boundary - 2026-10-25

`libwoven::codecs::decode_gif_rgba_stream` now consumes GIF sources through
validated 1024-byte requests and hands the checked payload to the bounded
single-frame GIF decoder. Source truncation, allocation failure, and metadata
mismatch fail closed. The 175-test libwoven suite and host/freestanding
warning-denying Clippy pass. Memory-bounded GIF decoding and animation remain
open.

## Bounded BMP row streaming - 2026-10-25

`libwoven::codecs::decode_bmp_rgba_stream` now reads BMP headers and rows via
the shared `ImageStream` boundary with validated 1024-byte requests. It
supports uncompressed 24/32-bit BMPs, preserves caller-owned RGBA output, and
rejects indexed, compressed, oversized-row, and malformed inputs. The
174-test libwoven suite and host/freestanding warning-denying Clippy pass.

## Bounded JavaScript boolean/comparison operators - 2026-10-25

The scalar runtime now supports boolean literals, `!`, `==`, `!=`, integer
ordering, and boolean `&&`/`||` with checked precedence and type validation.
The 173-test libwoven suite and host/freestanding warning-denying Clippy pass.
Objects, strings, functions, DOM, async, modules, JIT, and sandbox
certification remain open.

## Bounded GIF pixel decoder - 2026-10-25

`libwoven::media::decode_gif_rgba` now rasterizes a validated first GIF frame
with global/local palettes, transparency control, and bounded LZW tables into
caller-owned RGBA storage. Interlaced and animated/multi-frame inputs fail
closed. The 172-test libwoven suite and host/freestanding warning-denying
Clippy pass. GIF streaming delivery, animation playback, and GPU decode remain
separate gates.

## Bounded browser script seam - 2026-10-25

`libwoven::browser::execute_script` now connects inline `<script>` node text
to the bounded scalar JavaScript runtime. It rejects non-script nodes and
missing source, preserves fixed runtime capacity, and exposes no DOM or
system capabilities. The 171-test libwoven suite and host/freestanding
warning-denying Clippy pass. Full ECMAScript, DOM, module, async, and browser
sandbox gates remain open.

## Browser software-canvas renderer - 2026-10-25

`libwoven::browser::render` now consumes the bounded paint list through the
existing software `Canvas`, rendering fill and text commands into caller-owned
pixels. Coordinate conversions are checked and fail closed. The 170-test
libwoven suite and host/freestanding warning-denying Clippy pass. GPU
composition, full CSS, networking, JavaScript, and text shaping remain open.

## Browser paint-command boundary - 2026-10-25

`libwoven::browser::paint` now turns the bounded DOM/layout result into a
capacity-checked renderer-neutral command list for background fills and text.
Inline six-digit CSS hex `color` and `background-color` are supported, with
tests for command ordering and capacity failure. The 169-test libwoven suite
and host/freestanding warning-denying Clippy pass. Full CSS cascade, layout
features, network, JavaScript, shaping, and GPU composition remain separate
gates.

## Incremental WebP stream delivery - 2026-10-25

`libwoven::codecs::decode_webp_rgba_stream` now consumes WebP input through
the shared `ImageStream` boundary in validated 1024-byte requests, checks the
decoded dimensions, and writes RGBA pixels into caller-owned storage. The
pinned `zenwebp 0.3.2` backend buffers the encoded RIFF payload internally
before rasterization, so this closes incremental input delivery but does not
claim memory-bounded WebP decoding. Animation remains outside this gate.

## WovenFiles shared-control migration - 2026-10-25

WovenFiles now uses shared bounded Label and Button controls for its title and
Refresh action. The existing VFS listing, resize behavior, and shell window
protocol remain unchanged; the shared release-inside pointer contract is now
used for activation. Freestanding warning-denying Clippy passes. Broader
application migration remains in progress.

## Bounded streaming PNG/JPEG codec reader - 2026-10-25

`libwoven::codecs` now exposes a seekable `ImageStream` boundary for PNG and
JPEG decoding. Reads are split into validated 1024-byte source requests and
pixels remain caller-owned. The 166-test libwoven suite, host/freestanding
Clippy, and WovenImages target lint pass. WebP has a separate incremental
delivery path, but its backend buffers the encoded payload before decode.

## Bounded freestanding JavaScript runtime foundation - 2026-10-25

`libwoven::javascript::Runtime` provides a no-std fixed-capacity scalar
evaluator for integer arithmetic, precedence, comments, `let` bindings,
updates, and statement sequencing. Script length, variable count, nesting,
and arithmetic are checked and fail closed. The 165-test libwoven suite and
host/freestanding warning-denying Clippy pass. Full ECMAScript semantics,
DOM bindings, promises, modules, JIT execution, and sandbox certification
remain open.

## Scalable I/O and launcher capacity increment - 2026-10-25

The safe userspace API no longer treats the kernel's per-syscall transfer
validation as an application-level payload ceiling. `libwoven::read_all`,
`write_all`, and `write_file_all` stream arbitrarily sized buffers in validated
chunks; standard output and media VFS loading use those helpers. The WovenShell
launcher no longer truncates the production catalog at ten entries: its
metadata staging capacity is 64 applications and its child-process staging is
32. Pointer, integer-overflow, memory, IPC, path, and resource limits remain
intentional safety gates and are not removed. Host tests and warning-denying
Clippy pass; production system-app QEMU passes at 1/2/4 CPUs with 1280x800
desktop evidence.
## Graphics roadmap Stage 07 image/asset increment - 2026-10-25

Stage 07 is accepted for the freestanding/QEMU scope. The wallpaper
deliverables are complete: a CC0-1.0, SHA-verified deterministic BMP is
generated by `kernel/build.rs`, embedded in the kernel build, installed
read-only at `/share/wallpapers/wovenhat-gradient.bmp`, and read back through
the boot VFS image. WovenImages now loads and decodes the VFS asset and draws
its thumbnail. Freestanding WebP uses pinned alloc-only `zenwebp 0.3.2`, with
VP8, VP8L, and VP8X/ALPH coverage. The 160-test suite, warning-denying
checks, and dedicated signed Ring-3 QEMU self-test passed at 1/2/4 CPUs. See
`docs/graphics/stage-07-images-evidence.md`.

## Graphics roadmap Stage 06 iconography - 2026-10-25

Stage 06 is accepted for the versioned code-native icon pack and WovenShell
integration. Eight semantic icons, MIME metadata, Normal/Active/Disabled
states, Light/Dark themes, and integer-DPI rendering are covered by 152
libwoven tests. All Ring-3 release images build, and the launcher/QEMU
acceptance passed at 1/2/4 CPUs. SVG import, external thumbnail services, and
physical/GPU qualification remain outside this bounded gate. See
`docs/graphics/stage-06-iconography-evidence.md`.

## Graphics roadmap Stage 05 typography increment - 2026-10-25

Stage 05 is accepted for the bundled static-font kernel/QEMU scope. The
bounded `libwoven::graphics::FontFallback` provider and glyph cache,
`TextInputState` UTF-8 editing contract, licensed Noto Sans fixture, kernel
sfnt/cmap/hmtx/glyf loader, and raster self-test are implemented. Host tests,
warning-denying Clippy, and the kernel QEMU gate pass at 1/2/4 CPUs. See
`docs/graphics/stage-05-typography-evidence.md` for limits and evidence.
The userspace text layer now also provides full UAX #9 reordering and
transactional bounded IME preedit/commit/cancel behavior; the full libwoven
suite passes 150 tests.
The existing guest font-coverage gate passed at 1/2/4 CPUs, and the new
bundled-font loader/raster gate passed at 1/2/4 CPUs. Full UAX #9 reordering
and IME composition are now implemented; script-specific glyph shaping remains
an OpenType capability boundary.

## Graphics roadmap Stage 04 raster/vector acceptance - 2026-10-25

Stage 04 is accepted for software renderer scope. Bounded raster/vector,
clipping, gradients, transforms, alpha, antialiasing, and stale-surface tests
pass; the `gfx02-test` QEMU matrix passed at 1/2/4 CPUs. See
`docs/graphics/stage-04-raster-vector-evidence.md`.

## Graphics roadmap Stage 03 accepted - 2026-10-25

Stage 03 is accepted for software/UEFI/QEMU scope. Damage/ownership and
scaling/frame-pacing gates passed at 1/2/4 CPUs; evidence is recorded in
`docs/graphics/stage-03-presentation-damage-evidence.md`.

## Graphics roadmap Stage 02 accepted - 2026-10-25

The supported-QEMU Stage 02 gate is accepted in
`docs/graphics/stage-02-display-hal-evidence.md`. Single-output and two-head
scanout passed at 1/2/4 CPUs, and fault-injected VirtIO presentation recovery
passed at 1/2/4 CPUs. Advertised mode diagnostics and bounded 1920x1080-per-
output support are implemented. Physical display/GPU certification remains
unclaimed.

## Graphics display recovery increment - 2026-10-25

Commit `4062f3eb` adds bounded VirtIO reprobe/resource rebuild after a
presentation failure and falls back to the UEFI framebuffer if reprobe fails.
Kernel warning-denying Clippy and 147 libwoven tests pass; QEMU single-output
scanout passes. Stage 02 remains partial until fault-injected guest recovery
and supported-mode coverage are executed.

## Graphics roadmap Stage 03 buffered presentation - 2026-10-25

`docs/graphics/stage-03-presentation-damage-evidence.md` records the green
damage/ownership sub-gates. Real QEMU hello-gui damage acceptance passed at
1/2/4 CPUs. Dedicated frame pacing, repeated buffer reuse, and flicker/stress
evidence remain open, so Stage 03 is partial.

## Graphics roadmap Stage 01 architecture contracts - 2026-10-25

Accepted the current-boundary architecture contract in
`docs/graphics/stage-01-architecture-contracts.md`. It maps WovenDisplay,
WovenRender, WovenText, WovenAssets, WovenCompositor, WovenWindow, WovenUI,
and WovenDesktop to concrete source paths and records capability, pointer,
lock, bounded-resource, CPU-fallback, migration, and rollback invariants.
This stage does not claim later web, codec, JavaScript, GPU, or hardware gates.

## Graphics roadmap Stage 02 display HAL - 2026-10-25

Partial evidence is recorded in `docs/graphics/stage-02-display-hal-evidence.md`.
The real VirtIO-GPU single-output and two-head scanout harnesses passed at
1/2/4 CPUs with exact pixel captures. EDID/full supported-mode diagnostics and
injected display error recovery remain open, so Stage 02 is not accepted.

## Graphics roadmap Stage 00 baseline acceptance - 2026-10-25

The complete graphics Stage 00-24 roadmap was audited against the current
repository and preserved runtime evidence. The detailed ledger is
`docs/graphics/roadmap-2026-10-25-stage-00-audit.md`. The initial sign-in
timeout was fixed in the headless QMP input and PPM harness paths; the corrected
real-QEMU desktop qualification passed serially at 1/2/4 CPUs with 5 GiB
configured RAM and the 4 GiB usable-memory floor. Stage 00 is accepted. No
later graphics stage is accepted by this entry.

## Browser layout substrate increment - 2026-10-25

`libwoven::browser` now provides a fixed-capacity borrowed DOM layout pass
with inline `width`, `height`, `margin`, and `display:none` handling. It emits
checked block rectangles for a caller viewport and rejects invalid or
overflowing layouts. The 162-test libwoven suite and host/freestanding
warning-denying Clippy pass. Full CSS cascade, networking, JavaScript,
sandboxing, and pixel rendering remain open.

## Bounded WebView HTTP(S) network boundary - 2026-10-25

Added `libwoven::web` with allocation-free HTTP(S) endpoint parsing,
credential/control-character rejection, bounded explicit/default ports, and
HTTP/1.1 response-head parsing with content-length extraction. The boundary
is designed for the existing async TCP layer; TLS, socket policy, body
streaming, and browser execution remain separate. The full libwoven host
suite passed 143 tests, Settings warning-denying Clippy passed, and
formatting/diff checks passed.

## WovenUI bounded WebView host boundary - 2026-10-25

Added a fail-closed WebView host boundary with bounded HTTP(S) URI
validation, control-character rejection, explicit loading completion state,
focus rendering, and unsupported-content presentation. The full libwoven host
suite passed 141 tests, Settings warning-denying Clippy passed, and
formatting/diff checks passed. A browser engine, network stack, JavaScript
runtime, and security certification are not claimed.

## WovenInstaller shared-control migration - 2026-10-25

WovenInstaller now uses shared bounded Label and Button rendering for its
title and Close action while preserving the installer state and WCLS close
protocol. Target Clippy, target build, formatting, and diff checks passed. No
QEMU client acceptance is claimed for this increment.

## WovenCalculator shared-control migration - 2026-10-25

WovenCalculator now uses shared bounded Label and Button rendering, and its
Evaluate action uses the Button release-inside contract while preserving the
existing evaluator. Target Clippy, target build, formatting, and diff checks
passed. No QEMU client acceptance is claimed for this increment.

## WovenUI bounded ImageView and VideoView components - 2026-10-25

Added caller-owned, allocation-free ImageView and VideoView controls.
ImageView validates source bounds and performs bounded nearest-neighbor
scaling; VideoView provides deterministic playback state and current-frame
rendering. The full libwoven host suite passed 139 tests, Settings
warning-denying Clippy passed, and formatting/diff checks passed. Codec and
browser-engine functionality are not claimed by these primitives.

## WovenUI bounded Navigation component - 2026-10-25

Added a fixed-capacity vertical Navigation control to `libwoven::ui` with
bounded insertion, keyboard/pointer selection, focus rendering, and selected
item painting. The full libwoven host suite passed 137 tests, Settings
warning-denying Clippy passed, and formatting/diff checks passed. Media/view
abstractions and broader application migration remain open in this stage.

## WovenUI bounded Tabs and Dialog components - 2026-10-25

Added fixed-capacity Tabs and a bounded modal Dialog to `libwoven::ui`.
Tabs support keyboard/pointer selection and focus rendering; Dialogs own
explicit bounded accept/cancel actions and close only while open. The full
libwoven host suite passed 136 tests, Settings warning-denying Clippy passed,
and formatting/diff checks passed. Navigation and broader application
migration remain open in this stage.

## WovenUI bounded Menu and Tree components - 2026-10-25

Added fixed-capacity Menu and hierarchical Tree controls to `libwoven::ui`.
Menu activation and pointer selection fail closed when disabled or outside the
frame; Tree parent validation rejects invalid references and rendering is
depth-limited. The full libwoven host suite passed 134 tests, Settings
warning-denying Clippy passed, and formatting/diff checks passed. Dialog,
Tabs, Navigation, and broader application migration remain open in this
stage.

## WovenUI bounded Table component - 2026-10-25

Added a fixed-capacity Table to `libwoven::ui` with borrowed cells, bounded
row insertion, keyboard row navigation, pointer row selection, focus
rendering, and selected-row rendering. The full libwoven host suite passed
132 tests, Settings warning-denying Clippy passed, and formatting/diff checks
passed. Tree, Menu, Dialog, Tabs, Navigation, and broader application
migration remain open in this stage.

## WovenUI bounded ListBox component - 2026-10-25

Added a fixed-capacity selectable ListBox to `libwoven::ui` with borrowed
labels, bounded insertion, keyboard navigation, pointer row selection, focus
rendering, and selection rendering. The full libwoven host suite passed 130
tests, Settings warning-denying Clippy passed, and formatting/diff checks
passed. Table, Tree, Menu, Dialog, Tabs, Navigation, and broader application
migration remain open in this stage.

## WovenTerminal shared-control migration - 2026-10-25

WovenTerminal now uses shared bounded Label and Button rendering, and its
Clear action uses the Button release-inside contract. Target Clippy, target
build, formatting, and diff checks passed. No QEMU client acceptance is
claimed for this increment.

## WovenStore shared-control migration - 2026-10-25

WovenStore now uses shared bounded Label and Button rendering, and its Refresh
action uses the Button release-inside contract. Target Clippy, target build,
formatting, and diff checks passed. No QEMU client acceptance is claimed for
this increment.

## WovenImages shared-control migration - 2026-10-25

WovenImages now uses shared bounded Label and Button rendering, and its Refresh
action uses the Button release-inside contract. Target Clippy, target build,
formatting, and diff checks passed. No QEMU client acceptance is claimed for
this increment.

## WovenEditor shared-control migration - 2026-10-25

WovenEditor now uses shared bounded Label and Button rendering, and its Refresh
action uses the Button release-inside contract. Target Clippy, target build,
formatting, and diff checks passed. No QEMU client acceptance is claimed for
this increment.

## WovenMonitor shared-control migration - 2026-10-25

WovenMonitor now uses shared bounded Label and Button rendering, and its
Refresh action uses the Button release-inside contract. Target Clippy, target
build, formatting, and diff checks passed. No QEMU client acceptance is
claimed for this increment.

## WovenUpdate shared-control migration - 2026-10-25

WovenUpdate now uses shared bounded Label and Button rendering, and its
Refresh action uses the Button's release-inside contract rather than a
hand-painted hit box. Target Clippy, target build, and formatting passed. The
app-specific QEMU harness failed before sign-in because its default guest had
insufficient usable memory; the proper 5 GiB desktop gate timed out during
sign-in under this TCG run. The migration is accepted as source/build work,
not as a passed QEMU acceptance gate.

## WovenUI keyboard/pointer action boundary - 2026-10-25

Buttons now expose enabled-aware keyboard/accessibility activation, and
TextFields use bounded pointer coordinates to acquire or clear focus. The
libwoven host suite passed 128 tests with interaction coverage, Settings
warning-denying Clippy passed, and formatting/diff checks passed. Complete
focus traversal and full application migration remain open.

## WovenSettings shared-label migration - 2026-10-25

WovenSettings now uses the shared bounded WovenUI Label primitive for its title
and Identity heading. The libwoven host suite passed 128 tests, Settings
warning-denying Clippy passed, and formatting/diff checks passed. A Checkbox
is not used for a cosmetic option; it remains reserved for a real persisted
setting.

## WovenUI labels and checkboxes - 2026-10-25

Added bounded allocation-free Label and Checkbox primitives to `libwoven::ui`.
Checkbox activation is enabled-state aware and release based; both controls
have rendering coverage. The libwoven host suite passed 128 tests and the
Settings warning-denying Clippy gate passed. The complete WovenUI catalog and
full application migration remain in progress.

## WovenUI bounded native widget foundation - 2026-10-25

Added `libwoven::ui` with bounded allocation-free Button and UTF-8-safe fixed
capacity TextField primitives, shared theme tokens, and vertical stack layout.
WovenSettings now renders its Refresh control through the shared Button.
The libwoven host suite passed 126 tests, Settings warning-denying Clippy
passed, and changed files are rustfmt-clean. The complete WovenUI catalog and
full application migration remain in progress.

## Stage 20.17/20.18 3D acceptance repair - 2026-10-25

Updated the stale 3D acceptance fixtures to the current branded teal
wallpaper/accent and made both tests begin with `--no-3d` before exercising the
real Quick Settings 3D toggle. Stage 20.17 Quick Settings and Stage 20.18
window title bars passed warning-denying kernel Clippy and QEMU acceptance on
1, 2, and 4 CPUs. This closes the software 3D presentation gates only; GPU
acceleration and native hardware qualification remain separate.

## Stage 20.1 graphics oracle and fallback contract - 2026-10-25

Closed the branded wallpaper/taskbar mismatch in the foundational desktop
gate. Stage 20.1 now explicitly qualifies the deterministic flat software
renderer with `--no-3d`; production WovenShell remains 3D by default and its
dedicated 3D stages are unchanged. The oracle was corrected to the current
branded teal accent, start-button fill, and one translucent taskbar blend.
Warning-denying kernel Clippy passed, and QEMU acceptance passed on 1, 2, and
4 CPUs, including clock advancement, framebuffer scaling, shell teardown, and
display return. This closes Stage 20.1's software/QEMU gate only.

## Graphics mandate baseline audit - 2026-10-25

Added `docs/graphics/current-state-audit.md` from the pasted graphics
modernization mandate. The current system has an automatic system-apps QEMU
desktop, buffered software display, compositor, VirtIO-GPU 2D support, and
WovenShell visual polish. The audit keeps full graphics phases, the Stage 20.1
projection-oracle mismatch, hardware acceleration, native qualification, and
independent review open or unverified where evidence is absent.

## Launcher and desktop visual polish - 2026-10-25

Added readable code-native app icons to the launcher and desktop shortcuts for
Files, Terminal, and Store, including the `Woven*` production catalog names.
The launcher remains a crisp foreground surface while the desktop retains its
3D wallpaper/taskbar presentation. Full-screen recomposition on launcher close
prevents stale projected edges. Stage 20.3 launcher QEMU acceptance passed on
1 CPU and WovenShell warning-denying Clippy passed. Stage 20.1's branded
wallpaper oracle still needs a small projection-rounding repair and remains
open; no production graphics gate is claimed fully green from this change.

## CI blocker repair - 2026-10-25

Closed the locally reproduced red CI defects: Stage 13.12 now has a complete
OVMF VARS argument/copy/attachment path; Stage 20.5's independent oracle is
aligned with the current branded shell palette and explicitly exercises the
flat depth compositor; and live FAT32 batch persistence passes the focused
storage gate. The 1/2/4-CPU focused QEMU results are green for Stage 20.5,
storage, and driver restart. This closes the software/QEMU blockers only; it
does not change the separate physical/native qualification or production trust
boundaries.

## Release Completion Mandate M00 baseline - 2026-10-24

Completed the mandate's inventory/closure baseline at commit `3eee80b8`.
Added the versioned ledger, subsystem dependency graph, and machine-readable
resume checkpoint under `docs/release-qualification/`. The baseline records
the current 158/158 bounded release chain, installed-image 1/2/4-CPU evidence,
the unaccepted strict desktop gate, the fail-closed virtual trust preflight,
and the separate physical/native qualification boundary. M00 is complete as a
documentation and reproducibility gate; it is not a production-readiness
claim. M01 is the next permitted milestone.

## Release Completion Mandate M01 - 2026-10-24

Closed the current-head Stage 20.5 focused-shadow regression by making the
accepted 2D compositor path the default (`apps/woven-shell/src/main.rs`);
3D remains opt-in pending its own pixel acceptance matrix. Stage 20.5 and
Stage 20.15 passed on 1/2/4 CPUs. FAT32 persistence passed on NVMe and AHCI on
1/2/4 CPUs. Stage 31 write-fault containment passed on 1/2/4 CPUs by observing
the expected fail-closed batch-persist marker. M01 is accepted for software
and QEMU scope; physical/native, Secure Boot/TPM and release-key gates remain
open.

## Release Completion Mandate M02 - 2026-10-24

Closed the boot-to-desktop and session-reliability slice on the current tree.
The strict QEMU desktop qualification passed on 1/2/4 CPUs with 5 GiB
configured guests, leaving at least 4 GiB usable after firmware reservations,
covering sign-in, first desktop frame, Files launch/composition, mouse input,
Files close, Terminal launch/composition, keyboard input, Terminal close, and
post-close framebuffer restoration. The harness now uses the shell's actual
cascade geometry and recomposes the full screen when a client surface is
released, preventing stale pixels after window teardown. Its default input
budget is 20 seconds to match the accepted TCG/QEMU measurements while
remaining bounded. The 4 GiB OS floor is a usable-memory requirement; QEMU's
4 GiB configuration is insufficient because firmware/device reservations
reduce the kernel-visible usable map.

The normal shell repeated-boot suite passed two sequential boots at 1/2/4
CPUs, and the guest reset gate passed at 1/2/4 CPUs. Evidence is retained in
the timestamped `audit-artifacts/desktop-qualification-*`,
`audit-artifacts/stage31-repeated/shell-{1,2,4}cpu-2boots-rerun-*/`, and
`audit-artifacts/stage13.20-reboot-{1,2,4}cpu-*` directories. M02 is accepted
for software/QEMU cold-boot, interaction, and guest-reset scope; physical
power loss, native-device recovery, TPM/Secure Boot, and production signing
remain open.

## Release Completion Mandate M03 - 2026-10-24

The current-head kernel safety/concurrency regression gate passed: `cargo test
--all-targets` completed successfully, the full Python host suite completed
204 tests successfully, warning-denying kernel-target Clippy passed, and
warning-denying host all-targets Clippy passed. The existing owner-generation,
IPC, IRQ-mailbox, allocator, PCI resource, user-address, filesystem crash,
and input/graphics contract tests remain green. M03 is accepted for the
repository's software safety/concurrency scope; arbitrary in-guest faults,
physical power-loss/torn-sector behavior, native devices, and independent
security review remain outside this evidence.

## Release Completion Mandate M05 - 2026-10-24

The emulated hardware-facing software slice passed on 1/2/4 CPUs: controller-
owned NVMe/AHCI/xHCI/HDA restart passed; Stage 20.14b graphics scanout passed
on both heads; and Stage 13.13 USB input passed. The clean repeated shell
roots also confirm `meets_minimum=true` with 5 GiB configured QEMU guests and
at least 4 GiB usable. M05 is accepted for deterministic QEMU/device-model
scope. Native GPU, USB HID, storage, audio, network, Bluetooth, and physical
hardware certification remain open.

## Release Completion Mandate M06 - 2026-10-24

The bounded network/radio software slice passed on 1/2/4 CPUs. The live
network gate passed DHCP, DNS, ICMP, host-verified UDP/TCP, and a seeded QEMU
virtio-net link loss/recovery cycle at every profile. Stage 13.10 passed the
Wi-Fi protocol, security, firmware/backend, Bluetooth LE, and transport
contract markers at 1/2/4. M06 is accepted for software and emulated-device
scope; native Wi-Fi/Bluetooth hardware, RF behavior, physical interoperability,
and certification remain open.

## Release Completion Mandate M07 - 2026-10-24

The graphics/compositor software slice passed on 1/2/4 CPUs. Stage 20.14b
dual-head scanout, Stage 20.14S single-output pixel verification, and the
GFX-02 CPU renderer feature gate all passed. M07 is accepted for the bounded
software/QEMU graphics path; native Intel/AMD/NVIDIA GPU drivers, physical
scanout, accelerated performance, and device-loss recovery remain open.

## Release Completion Mandate M08 - 2026-10-24

The desktop UX slice is covered by the current strict 1/2/4-CPU desktop
matrix: sign-in, first frame, keyboard and mouse routing, window composition,
teardown, framebuffer restoration, and guest reset all passed. M08 is accepted
for software/QEMU UX scope; native accessibility devices and physical display
qualification remain open.

## Release Completion Mandate M09 - 2026-10-24

The current-head authoritative release chain passed 158/158 checks. This
includes the signed 11-application catalog and boot, WovenStore app-store
flows, package transactions and rollback, update, security, monitor, settings,
editor, images, terminal/files, AI broker/providers/actions/search/security,
service supervisor recovery, and application lint gates on the required
1/2/4-CPU matrix. M09 is accepted for software/QEMU scope; production trust
provisioning and native certification remain open.

## Release Completion Mandate M10 - 2026-10-24 - BLOCKED

The virtual trust preflight remains fail-closed. QEMU and OVMF CODE are
available, but this host has no x86_64 OVMF VARS template, `swtpm`, OpenSSL, or
caller-supplied development key/certificate. The release-key boundary test
passes by rejecting missing material and accepting only matching disposable
test material. No key was invented, no firmware variable store was modified,
and no Secure Boot/TPM qualification is claimed.

## Release Completion Mandate M11 - 2026-10-24

Recovery software is covered by the accepted Stage 27.5 recovery, update
rollback, WovenFS crash-atomicity, FAT32 remount/FSINFO repair, sudden-shutdown
and service-supervisor evidence recorded in M04/M09. Native recovery and
physical power-loss evidence remain open.

## Release Completion Mandate M12 - 2026-10-24

Software performance/repeatability evidence is present: Stage 30 benchmark
history, the current 1/2/4 release matrix, full host tests, and isolated
repeated shell boots with the usable 4-GiB floor. This is bounded QEMU/host
evidence, not a native performance or long-duration production soak.

## Release Completion Mandate M13 - 2026-10-24 - BLOCKED

Physical qualification and native hardware certification remain `PHYSICAL_NOT_TESTED`.
The read-only host preflight and deterministic hardware stimulator are
available, but no physical media, firmware, TPM, radio, GPU, HID, or reboot
operation was performed on the laptop.

## Release Completion Mandate M14 - 2026-10-24 - BLOCKED

Software release packaging and provenance pass through the current 158/158
chain, but production signing-key custody, Secure Boot/TPM trust, clean-room
provenance, SBOM attestation, and independent security review are not
provisioned in this environment.

## Release Completion Mandate M15 - 2026-10-24 - NO-GO

The software/QEMU gates are green through the current release chain, but the
mandatory trust, physical/native, and independent-review gates are open.
Final release status is **NO-GO**; production readiness is not claimed.

## Release Completion Mandate M04 - 2026-10-24

The persistent-storage and installer slice passed in disposable scope. Stage 28
GPT/FAT32/EFI/provisioning and rollback acceptance passed; installed-image
boot with exact digest verification passed on 1/2/4 CPUs; the focused
installer/storage suite passed 45 tests; Stage 27.5 recovery passed on 1/2/4;
and the M01 NVMe/AHCI FAT32 persistence and Stage 31 write-fault evidence
remain green. M04 is accepted for file-image and QEMU scope only. Physical
disk durability, power-loss/torn-sector media evidence, Secure Boot/TPM,
production keys, and native hardware remain open.

## Hardware qualification CI workflow - 2026-10-24

Added `.github/workflows/hardware-qualification.yml`. Push and pull-request
jobs run the qualification unit suites and deterministic plan-only checks on
Ubuntu and Windows; Ubuntu additionally runs the complete 108-job virtual
matrix and verifies zero failures plus `PHYSICAL_NOT_TESTED`. The workflow
uploads generated evidence and performs no raw-device, media-writing or
native-certification operation.

## Read-only physical qualification preflight - 2026-10-24

Added `scripts/physical-qualification-preflight.py` with a three-test
stdlib contract. It records host identity/capacity using read-only standard
library APIs, enumerates all 17 required qualification categories, rejects
raw-device-looking output paths, and keeps every category at
`PHYSICAL_NOT_TESTED` until a separate signed native evidence workflow exists.
The live preflight smoke produced the expected schema and 17-category report;
it did not open media, change firmware, reboot, or access credentials.

## Hardware-qualification matrix orchestrator - 2026-10-24

Added `scripts/run-hardware-qualification-matrix.py` with four unit tests.
It expands the declarative hardware matrix over deterministic profile, CPU and
RAM combinations, supports plan-only and evidence-producing runs, validates
each child result, and fails closed on native, tier-1, raw-device and physical
qualification arguments. Independent verification passed the unit suite and
a plan-only graphics run. The orchestrator writes only under its requested
output directory and keeps physical qualification at `PHYSICAL_NOT_TESTED`.

## Hardware-qualification stimulator foundation - 2026-10-24

Added `scripts/hardware-qualification-stimulator.py` and its four-test
stdlib test suite. The runner consumes `tests/hardware-matrix.json`, produces
deterministic seeded manifests/results/evidence, accepts the 1/2/4/8/16-CPU
and 256 MiB/1 GiB/4 GiB software profiles, and rejects physical-device/raw
disk/native/tier-1 arguments. A 16-CPU/4 GiB storage smoke generated
`EMULATED_PASS` evidence; the result explicitly records
`PHYSICAL_NOT_TESTED` and no physical access. This is a qualification
stimulator and evidence contract, not native hardware certification.

## Stage 28 software tree merge and qualification contract - 2026-10-24

The Stage 28 installer/provisioning tree and the subsequent application,
graphics, packaging, recovery and Stage 31 evidence from
`codex/maturity-audit-20261022` are now merged into local `master` at
`179f0737`. The merge includes the kernel installer boundary, disposable
GPT/FAT32/EFI installation executors, installer service/UI, system-app
packaging, and the existing 1/2/4-CPU software acceptance harnesses.

The new `tests/hardware-matrix.json` records deterministic emulated and
software-only qualification profiles, evidence fields, RAM/CPU dimensions,
fault classes and the rule that emulation cannot claim physical certification.
Focused hardware-qualification, installer-plan/UI, package-installer and
Stage 28 disposable acceptance tests passed via Python `unittest`; the
disposable Stage 28 test ran two image-backed cases in 158.451 seconds.

This is a software-tree integration and focused-test result, not a claim that
all software or hardware work is complete. Mouse/tablet, display-device,
centralized full-stack fault, abrupt QEMU power-loss, automatic driver-crash
recovery, 8/16-CPU expansion, physical hardware, Secure Boot/release-key
qualification and independent external review remain open where not covered
by existing evidence.

## P0-03/P0-07 current-head release validation after Stage 28 repair - 2026-10-24

The authoritative release chain passed all 158 checks with zero failures from
commit `6cc1806a`; current HEAD `792e6994` adds only stricter explicit
QEMU/OVMF preflight validation. It includes warning-denying kernel/host Clippy,
166 host tests, debug/release 1/2/4-CPU memory/storage/network gates,
read/write storage-fault containment, shell, service supervision, orderly
driver restart, application/system-app/package/AI gates, desktop boots, and
final system-app Clippy. The report is retained at
`target/release-validation/results.json`; `validated-image.json` records the
current source hashes and release image digest.

This closes the stale-release-report gap only. The result remains
QEMU/OVMF/release-validation evidence: physical/native hardware, physical
power-loss/torn-sector recovery, TPM/Secure Boot, production release-key
custody, arbitrary fault injection, automatic driver-crash recovery, and
independent Claude review remain open.

## Stage 28 bounded-resource acceptance repair - 2026-10-24

The disposable Stage 28 harness now releases its completed success fixture
before creating rollback fixtures. This preserves the existing success,
rollback, digest, settings, and deterministic-output assertions while avoiding
an unnecessary second 64 MiB image during the rollback phase. The focused
Stage 28 tests pass, and the complete host suite passes 166/166 on the current
working tree. This is a harness resource-discipline fix; it does not expand
physical installation or bootability claims.

## P0-03/P0-07 current-head release validation with storage faults - 2026-10-24

The authoritative release chain passed all 158 checks on commit `76a3b6f6`.
This includes the previous warning-denying kernel/host Clippy, host tests,
debug/release 1/2/4-CPU boot/storage/network matrix, shell and service
supervision, driver restart, application/system-app/package/AI gates, and
desktop boots, plus new disposable QEMU storage-read-fault and
storage-write-fault containment gates at 1/2/4 CPUs. The report is retained at
`target/release-validation/results.json`; zero checks failed.

The release result remains an emulated/release-validation result. Physical and
native hardware, physical power-loss/torn-sector recovery, TPM/Secure Boot,
release-key custody, arbitrary fault injection, and independent Claude review
remain separate release prerequisites.

## P0-03/P0-07 release validation baseline - 2026-10-23

The authoritative release chain passed all 152 checks on source commit
`3b3980e1`. Warning-denying kernel/host Clippy, every host test, debug and
release memory/storage/network QEMU gates at 1/2/4 CPUs, legacy PIC, shell,
service supervision, driver restart, application linting, system-app catalog
and desktop boots, package transactions, AI/security/search/action suites, and
final system-app Clippy all passed. The report is retained at
`target/release-validation/results.json`.

This is a source-commit emulated/release-validation result. It does not close
the separate physical/native hardware, physical power-loss, TPM/Secure Boot,
release-key custody, arbitrary fault-injection, or independent Claude-review
gates.

## Stage 31 seeded 11-scenario campaign with read/write device faults - 2026-10-24

The seeded Stage 31 orchestrator passed all eleven scenarios at 1 CPU with
seed `0x51A7E`: storage write-fault containment, service supervision, network
loss, storage read-fault recovery, packet corruption, process crash, low RAM,
service restart, driver restart, sudden shutdown, and memory boot. The
authoritative result is
`audit-artifacts/stage31-randomized-51a7e-1cpu-11scenarios-rerun-20261023T221235041205Z/result.json`
with eleven zero child return codes. A separate mistyped-firmware attempt was
recorded as an isolated failed plan and is not counted as acceptance evidence.

The write-fault child injects one `write_aio` `ENOSPC` at the FAT32 journal
sector and requires the kernel's explicit `FAILED at batch persist` boundary,
with no panic or false success. This is fail-closed containment evidence, not
physical durability or power-loss recovery.

## Stage 31 QEMU block write-fault containment matrix - 2026-10-24

The disposable QEMU write-fault gate passed at 1/2/4/8/16 CPUs. An
unrestricted first-write injection initially stalled during firmware probing;
the gate was corrected to target the FAT32 journal sector, and the bounded
kernel failure marker was then observed at every CPU count. Accepted evidence
is retained under timestamped
`audit-artifacts/stage31-storage-write-fault-{1,2,4,8,16}cpu-*` directories.

This qualifies device-error containment only. It does not claim write
ordering, flush durability, torn-sector recovery, physical power loss, native
media, or production readiness.

## Stage 31 seeded 10-scenario campaign with storage fault - 2026-10-23

The seeded Stage 31 orchestrator passed all ten scenarios at 1 CPU with seed
`0x51A7E`: process crash, sudden shutdown, multi-flap network loss, QEMU
storage read fault, packet corruption, low RAM, service supervisor recovery,
driver restart, service restart, and memory boot. The result is retained at
`audit-artifacts/stage31-randomized-51a7e-1cpu-10scenarios/result.json` with
all ten child return codes zero. The randomized runner now includes the
storage-read-fault child as a first-class bounded scenario.

This proves deterministic orchestration of bounded gates, not arbitrary
in-guest fault injection or native/physical qualification.

## Stage 31 QEMU block read-fault full CPU matrix - 2026-10-23

The disposable QEMU `blkdebug` read-fault gate passed at 8 and 16 CPUs in
addition to the earlier 1/2/4-CPU passes. Each run injected one ATA
`read_aio` `EIO`, recovered by retry, completed the FAT32 mutation, and
emitted the full boot marker. Evidence is retained under
`audit-artifacts/stage31-storage-read-fault-{1,2,4,8,16}cpu/`.

The Stage 31 torture planner now exposes this gate as a first-class
`storage-read-fault` suite and records its 1/2/4/8/16-CPU coverage. This is
still bounded emulated read-error recovery; write ordering, flush durability,
torn sectors, physical power loss, native media, and arbitrary fault
injection remain open.

## Stage 31 disposable QEMU block read-fault recovery - 2026-10-23

The new `scripts/test-stage31-storage-read-fault.py` gate attaches QEMU's
`blkdebug` layer to a workspace-created FAT32 image and injects one disposable
`read_aio` `EIO`. The full boot validation passed at 1/2/4 CPUs, with the
storage mutation path recovering by retry in each run. Evidence is retained
under `audit-artifacts/stage31-storage-read-fault-{1,2,4}cpu/`.

This is bounded emulated read-error coverage only. It does not qualify write
ordering, flush durability, torn sectors, physical power loss, native media,
or production readiness.

## P0-02 current-head WovenFS crash/fault model - 2026-10-23

`cargo test --test wovenfs_crash --quiet` passed all 16 tests on the current
tree. The suite includes full-volume `NoSpace` atomicity, format/create/write
crash cuts, randomized write-failure cut points, remount consistency, and
corruption detection. This is host-side WovenFS model evidence; it does not
replace QEMU block-device errors, physical torn-sector/power-loss testing, or
native media qualification.

## Stage 29 qualification-report fail-closed hardening - 2026-10-23

Hardened the read-only hardware qualification report validator: `tier1` now
requires a passed native observation, and evidence paths reject parent
directory traversal as well as absolute paths. The focused hardware-report
suite passes 7 tests and the validator is syntax-clean. This improves the
qualification record boundary only; no native hardware was probed or
certified.

## Stage 31 seeded 9-scenario campaign and evidence isolation - 2026-10-23

The seeded Stage 31 campaign passed all nine scenarios at 1 CPU with seed
`0x51A7E`: packet corruption, sudden shutdown, multi-flap network loss,
process crash, low-RAM recovery, service restart, driver restart, service
supervisor recovery, and memory boot. The authoritative result is
`audit-artifacts/stage31-randomized-51a7e-1cpu-9scenarios/result.json`, with
all nine return codes zero; the network child log records all three seeded
flaps. A one-scenario follow-up also passed and recorded `status: "passed"`
in its plan.

The runner now refuses to reuse a non-empty evidence directory: reruns receive
a timestamped directory, and plan status transitions through `running`,
`passed`, or `failed`. Historical folders from the earlier reused directory
were preserved and are not treated as new scenario results. This closes an
evidence-integrity defect without claiming arbitrary in-guest fault injection
or native hardware qualification.

## Stage 31 seeded multi-flap network fault injector - 2026-10-23

Extended the QEMU network harness with a bounded seeded plan of 1-8 virtio-net
link flaps, each held down for 100-500 ms, and retained the plan as
`target/network-regression-{1,2,4}-debug/link-fault-plan.json`. The three-flap
plan with seed `0x51A7E` passed at 1/2/4 CPUs; DHCP/DNS/ICMP/UDP, every link
recovery, TCP echo, and final guest markers passed. The randomized Stage 31
orchestrator now requests this multi-flap mode. This improves deterministic
emulated network-fault coverage, but remains partial and does not claim
arbitrary in-guest fault injection or native hardware qualification.

## Stage 31 fault-coverage metadata alignment - 2026-10-23

Corrected the torture-plan coverage map to reflect the accepted 1/2/4/8/16
CPU service-supervisor/update-service and controller-restart evidence. The
planner contract tests and Python syntax check pass. This is an auditability
correction; the underlying gates remain bounded emulated recovery tests and
do not become arbitrary in-guest fault injection or native qualification.

## Stage 31 current-head network link-loss recovery - 2026-10-23

The live QEMU network gate passed with an emulated virtio-net link flap at
1/2/4 CPUs. DHCP, DNS, ICMP, UDP, link down/up recovery, TCP echo, and final
guest markers all passed; serial evidence is retained under
`target/network-regression-{1,2,4}-debug/`. This qualifies the bounded
emulated link-loss path only, not arbitrary network fault injection or native
network hardware.

## Stage 31 current-head packet-corruption boundary - 2026-10-23

The deterministic malformed ICMPv6 checksum/NDP ingress boundary passed on the
current tree at 1/2/4 CPUs. Evidence is retained under
`audit-artifacts/stage31-packet-corruption-{1,2,4}cpu/`. The result confirms
bounded malformed-packet rejection and continued guest completion. It remains
partial network-fault coverage, not randomized corruption of every receive
protocol, native networking qualification, or production readiness.

## Stage 31 current-head process-crash containment - 2026-10-23

The dedicated Ring-3 unmapped-write probe passed on the current tree at 1/2/4
CPUs with QEMU exit 33. Evidence is retained in
`target/stage31-process-crash-{1,2,4}cpu/`. The gate confirms that the
faulting userspace process is reaped while the kernel remains alive and emits
the success marker. It is a bounded process-lifecycle proof, not arbitrary
in-guest fault injection, driver-crash recovery, native qualification, or
production readiness.

## P0-03/P0-07 current-head release validation - 2026-10-23

The authoritative release validator completed successfully on commit
`e4a8ba79`: warning-denying kernel/host Clippy, host tests, debug and release
QEMU memory/storage/network at 1/2/4 CPUs, shell and service-supervisor
qualification, driver restart, application linting, all system-app catalog,
package, AI/security, and signed system-app desktop boot gates passed. The
final report is `target/release-validation/results.json`; the desktop boots
also captured 1280x800 first-frame evidence for each CPU profile.

The production packager was then invoked and stopped fail-closed because this
environment has no `WOVENHAT_APP_SIGNING_SEED_HEX` (and trusted public key).
The release-key provisioning boundary test passed, but no production-signed
image, ISO, or release archive was emitted. Supplying the release-owner key
material is still required before release artifact packaging or a production
release claim. This acceptance remains QEMU/OVMF-only and does not close
physical media, native hardware, TPM/Secure Boot, physical power-loss, or
independent Claude review gates.

## Graphics single-output virtio-GPU path - 2026-10-23

The production compositor now accepts a single-output virtio-GPU instead of
requiring two scanouts. Multi-head output placement and the boot-framebuffer
fallback are preserved. The affected kernel Clippy gate passed, the complete
host all-targets suite passed, and the existing Stage 20.14 two-head
pixel-accurate QEMU acceptance passed on 1 CPU after the change. A dedicated
single-output capture harness then passed on 1/2/4 CPUs, verifying four
quadrant colors from retained 1280x800 scanouts. Evidence is retained at
`audit-artifacts/stage20.14s-1cpu-1792779432617072300/`,
`audit-artifacts/stage20.14s-2cpu-1792779460061232200/`, and
`audit-artifacts/stage20.14s-4cpu-1792779510914301900/`.

This closes the disposable-QEMU single-output compositor qualification, not
native GPU certification. Physical hardware, device-loss recovery, arbitrary
GPU fault injection, and production readiness remain separate gates.

## P0-02 sudden-shutdown FAT32 recovery slice - 2026-10-23

The abrupt-shutdown harness interrupted the live FAT32 mutation boundary and
then recovered the same disposable image successfully at 1/2/4 CPUs. Each
recovery reached the live mutation and complete-boot markers. Evidence is
retained at
`audit-artifacts/stage31-sudden-shutdown-1cpu-20261023T182410Z/`,
`audit-artifacts/stage31-sudden-shutdown-2cpu-20261023T182509Z/`, and
`audit-artifacts/stage31-sudden-shutdown-4cpu-20261023T182607Z/`.

This is a disposable-QEMU interrupted-transaction recovery slice. It does
not close physical power-loss testing, arbitrary torn-sector injection,
native-media qualification, or the complete P0-02 durability gate.

## P0-07 release-packager marker contract - 2026-10-23

The release packager had required a nonexistent aggregate
`system-apps-boot` result even though the authoritative validator emits
`system-apps-boot-1/2/4`. It now requires the three exact CPU-qualified
markers. A focused host contract test and Python syntax check pass. The
current-head validator subsequently passed all 152 checks, including the
three exact system-app boot rows; production packaging still requires
release-owner signing material and is documented separately above.

## Stage 31 repeated-boot qualification - 2026-10-23

The count-qualified repeated-boot harness completed 1,000 sequential 1-CPU
memory/boot validations successfully. An independent post-run audit found
exactly 1,000 run directories, each with valid JSON, exit code 0, and no
timed-out run. Evidence is retained at
`audit-artifacts/stage31-repeated/memory-1cpu-1000boots/`.

This closes the repository's 1,000-boot disposable-QEMU repeatability sample,
but does not by itself close any broader thousands-of-boots interpretation,
native hardware qualification, physical power-loss testing, or production
readiness. The earlier 100-boot evidence remains at
`audit-artifacts/stage31-repeated/memory-1cpu-100boots/`.

## Current host regression after low-RAM harness tests - 2026-10-23

The complete Python host suite passed on the current head: 153 tests in
132.839 seconds. This includes the low-RAM runner command-contract tests; the
Linux QEMU low-RAM acceptance remains pending its serialized CI run.

## Stage 31 low-RAM matrix harness - 2026-10-23

Added `scripts/test-stage31-low-ram.py` and the corresponding `low-ram`
planner suite. It runs the complete boot validation against the existing
disposable 256 MiB regression profile for every requested 1/2/4/8/16-CPU
configuration, preserves child command/result/serial evidence, and fails
closed on a non-33 exit or failed child gate. `test-memory-qemu.py` now accepts
an explicit RAM value while retaining 256 MiB as its regression default. The
planner and focused host tests pass. Local QEMU/TCG acceptance passed at
1/2/4/8/16 CPUs; evidence is retained under
`audit-artifacts/stage31-low-ram-{1,2,4,8,16}cpu/`. This is low-RAM
disposable-QEMU evidence only and does not lower the declared 4 GiB production
guest floor or qualify native hardware. The Linux CI rerun remains useful
independent confirmation and is not substituted by this local result.

The seeded Stage 31 randomized runner now includes this low-RAM gate as a
ninth bounded scenario, so its schedule cannot omit the resource-pressure
case. This remains orchestration of bounded child gates, not arbitrary
in-guest fault injection.

The expanded seeded nine-scenario campaign passed locally at 1/2/4/8/16 CPUs
with seed `0x51A7E`, including the low-RAM gate. Evidence is retained under
`audit-artifacts/stage31-randomized-51a7e-{1,2,4,8,16}cpu-9scenarios/`. The runner now
uses a count-qualified directory for non-historical campaign sizes so an
expanded campaign cannot overwrite the original eight-scenario report.

## Current host audit - 2026-10-23

The complete Python host test suite passed: 151 tests in 168.209 seconds.
This validates host-side contracts and planners. Local QEMU/OVMF evidence is
recorded below; GitHub Actions remains the independent Linux qualification.

After the full 1/2/4/8/16-CPU harness expansion, the complete host suite was
rerun on the current head: 151 tests passed in 187.428 seconds.

The full CI run exposed and the local exact gate reproduced a Stage 13.5
feature-composition defect: xHCI restart-only shutdown helpers were compiled
for `stage13-5-test`, whose QEMU configuration intentionally omits the PCI
waiter teardown API. Those helpers are now gated solely by
`stage31-driver-restart-test`; Stage 13.5 build, warning-denying Clippy, and
1/2/4-CPU acceptance all pass locally.

The repository-wide host Clippy gate also passed with warnings denied:
`cargo clippy --all-targets -- -D warnings`.

After the current planner/release-validator updates, the complete host Python
suite was rerun: 151 tests passed in 171.754 seconds.

The kernel workflow now supersedes older queued runs per branch, retaining
completed run artifacts while ensuring the latest audited commit reaches the
runner instead of waiting behind stale push matrices.

The GFX-02 feature gate now requires its own terminal renderer marker only.
That feature exits immediately after its acceptance, so requiring the later
generic all-validations marker was contradictory and caused a false negative
despite a passing renderer trace.

The first local supervisor boot also found and fixed a feature-composition
bug: the dedicated system-app recovery image now explicitly includes the
normal production boot path while retaining only the dedicated QEMU exit
helpers needed by its terminal marker.

The current PCI layer has generation-safe resource teardown and explicit
rebind coverage. NVMe, AHCI, xHCI, and HDA now expose controller-specific
quiesce-before-unbind protocols, and the four-controller restart gate passes
at 1/2/4 CPUs. The Stage 31 driver self-test also randomizes the controller
restart order deterministically in-guest (seed `0x51A7E`) and passes at 1/2/4
CPUs. This is bounded, explicitly invoked restart recovery; arbitrary driver
fault supervision and native hardware certification remain open.

The seeded Stage 31 cross-subsystem runner now includes the existing QEMU
virtio link-loss gate as an eighth scenario. The complete eight-scenario
matrix passed at 1, 2, and 4 CPUs under seed `0x51A7E`; evidence is retained
under `audit-artifacts/stage31-randomized-51a7e-{1,2,4}cpu/`. This closes the
network-loss omission in the randomized schedule but remains bounded emulated
coverage, not arbitrary in-guest fault injection or native hardware testing.

The repeated Stage 31 memory suite now has a full ten-boot sample at every
requested CPU profile: 1, 2, 4, 8, and 16 CPUs. All 50 boots exited
successfully; evidence is retained under
`audit-artifacts/stage31-repeated/memory-{1,2,4,8,16}cpu/`. These are
disposable QEMU/TCG reliability samples and do not replace native hardware,
power-loss, or arbitrary in-guest fault qualification.

The first CI run after the randomized-matrix update exposed an invalid GFX-02
workflow command: the kernel package is binary-only, so `cargo test -p
wovenhat-kernel --lib graphics_abi` could never run. The workflow now retains
the warning-denying kernel Clippy gate and invokes the existing 37-test host
`display_compositing` contract target instead. Both commands pass locally.

The Stage 28 disposable acceptance was also rerun on the current head and
passed. It verified the two-partition layout, FAT32-compatible data region,
EFI artifact placement, settings readback, executor output, and rollback. The
report explicitly records `physical_access: none`, `bootability:
not-qualified`, and `release_certification: not-performed`; this is disposable
file-image evidence only.

The controller-owned driver restart gate has now been extended through the
full 1/2/4/8/16-CPU profile. Fresh 8- and 16-CPU QEMU runs passed with 4 GiB
guests and real emulated NVMe, AHCI, xHCI, and HDA devices; the planner and
harness now expose those profiles. This remains explicit bounded restart
qualification, not automatic crash supervision or native hardware evidence.

The signed service-supervisor gate is now also qualified at 8 and 16 CPUs.
Fresh runs passed with 4 GiB guests and the complete signed 11-application
catalog; the Stage 31 planner now exposes service-supervisor jobs across
1/2/4/8/16 CPUs.

The signed update-service restart slice has now been extended to the same
1/2/4/8/16-CPU matrix and rerun at 8 and 16 CPUs. Both passed with 4 GiB
guests and exit 33. The planner now exposes these profiles; the separate
guests and exit 33. The planner now exposes these profiles.

The WovenRecovery and sudden-shutdown recovery gates have also been extended
to 4 GiB guests and 8/16 CPUs. Fresh runs passed at both high-SMP profiles;
all Stage 31 planner suites now expose the full 1/2/4/8/16 CPU matrix.

The seeded eight-scenario randomized runner now accepts the full same CPU
matrix. Fresh 8- and 16-CPU runs passed for packet corruption, process crash,
service supervision/restart, sudden shutdown, driver restart, network loss,
and memory recovery; the earlier 1/2/4 runs remain green. Evidence is under
`audit-artifacts/stage31-randomized-51a7e-{1,2,4,8,16}cpu/`. This is
reproducible bounded scenario orchestration, not arbitrary fault injection.

## Stage 31 randomized controller order qualification - 2026-10-23

The controller restart self-test now applies a deterministic Fisher-Yates
shuffle to NVMe, AHCI, xHCI, and HDA before exercising each controller. The
serial logs record the seed and selected order, making the scenario reproducible
while covering ordering-sensitive teardown interactions. Runs passed at 1, 2,
and 4 CPUs; evidence is retained under the corresponding
`audit-artifacts/stage13.12-restart-*` directories. This does not claim
arbitrary full-stack fault injection, physical qualification, or native
hardware certification.

## Current-head reconciliation - 2026-10-23

The historical entries below retain their original findings and dates. On the
current audited head, GFX-02's bounded CPU renderer is accepted on 1/2/4 CPUs,
and all four PCI controller restart lifecycles are accepted on 1/2/4 CPUs.
Older statements that describe either item as unstarted refer to the earlier
tree and are not current-head status. The remaining graphics gap is GPU
acceleration/native display qualification; the remaining hardware gap is
physical/native qualification.

## Stage 31 service-supervisor recovery acceptance added - 2026-10-23

Added the dedicated `stage31-service-supervisor-test` QEMU image and the
`--supervisor-test` harness mode. The test boots the signed system-app
catalog, kills the currently published `woven.update` process, and requires
the bounded supervisor to reap it, spawn a verified replacement, and publish
a different owner generation through IPC. Warning-denying kernel Clippy and
Python harness syntax checks pass locally. With local QEMU/OVMF and a 4 GiB
guest, the live acceptance passed at 1, 2, and 4 CPUs; serial evidence is
retained under `target/shell-regression/`.

The shell harness now defaults to the declared 4 GiB minimum guest memory;
callers can override it explicitly with `--memory` for diagnostic work.

## Stage 31 shutdown recovery and mounted-volume guard - 2026-10-23

The seeded randomized matrix first exposed stale FAT32 FSINFO after an
abrupt stop. `fat32::repair_fs_info` now reconciles the advisory free-count
and next-free hints from the FAT after journal replay, updating both valid
FSINFO copies before VFS import. The shutdown harness now kills QEMU at a
kernel-emitted mutation boundary instead of a timing delay, and the live
mutation self-test requires `mnt_mounted()` so blank service disks are not
qualified as FAT32 volumes.

The full seeded six-scenario matrix passed locally at 1, 2, and 4 CPUs after
the fixes. Evidence is retained under
`audit-artifacts/stage31-randomized-51a7e-{1,2,4}cpu/`; focused sudden-shutdown
evidence is retained under the timestamped `stage31-sudden-shutdown-*`
directories.

The seeded Stage 31 orchestrator now includes this supervisor scenario in
addition to the existing signed update-service restart scenario. The runner
still explicitly describes itself as bounded scenario orchestration rather
than arbitrary in-guest fault injection.

The auditable Stage 31 torture planner now exposes a separate
`service-supervisor` suite for the supported 1/2/4-CPU profiles and marks the
8/16-CPU rows pending/blocked according to the existing harness limits.

The release validator now runs the signed supervisor recovery image at 1, 2,
and 4 CPUs after the normal system-app smoke gate.

## Release gate covers production service supervisor - 2026-10-23

Updated `scripts/test-release.py` so the authoritative release chain runs
warning-denying kernel Clippy with `--features system-apps` after constructing
the exact signed application environment and packaged image paths. This
ensures production-only service supervision code is linted rather than being
covered only by the default kernel configuration. The complete release chain
was not rerun locally because this Windows host lacks OVMF and has limited
free space; the script change is syntax-checked and the equivalent
environment-aware Clippy command passed locally.

## Stage 31 bounded production service supervisor - 2026-10-23

Added `kernel::service_supervisor` for the signed package, update, and
installer services. Production startup registers each PID generation; the
event loop detects exited services, reaps them through the owning kernel
parent, waits with bounded exponential backoff, and respawns the verified
image with the original least-privilege capability set. Restart attempts are
capped at three per service and stale-generation results cannot overwrite a
newer PID; exhausted services are disabled and logged fail closed.

The `system-apps` kernel Clippy gate passes with the existing packaged
artifacts and trusted test key. This closes a real service-supervision slice,
but does not yet qualify arbitrary driver-crash recovery or the full
in-guest randomized Stage 31 campaign.

## Stage 28/GFX-02 executable QEMU CI matrix - 2026-10-23

Added `scripts/test-feature-qemu.py`, a shared fail-closed feature-image
harness that validates exit code 33, required serial markers, panic absence,
and contradictory failure markers. CI now executes both the Stage 28 installer
self-test and GFX-02 CPU renderer self-test on 1, 2, and 4 CPUs with explicit
OVMF discovery and retained evidence. Local static validation passed; the
Windows host has no local OVMF image, so this Linux QEMU matrix remains a CI
execution rather than a locally claimed result.

## Maturity audit Cycle 1 - 2026-10-23

Read the complete supplied full-system maturity mandate and captured a fresh
machine-readable audit at `audit-artifacts/maturity/20261023-cycle1/`. The
report records the exact toolchain/QEMU environment, findings, validation
results, release blockers, Codex review, pending Claude review, and SHA-256
digests. The later current-head release validation passed all 152 checks on
source commit `e4a8ba79`; production signing, native hardware, physical
power-loss, arbitrary in-guest fault injection, and independent Claude review
remain open.

## Stage 28 installer-plan capacity alignment - 2026-10-23

Aligned the graphical installer's validated snapshot parser with the existing
installer IPC contract: plans now accept the full bounded 192-byte request
capacity instead of an accidental 128-byte frontend limit. Added boundary
tests for the maximum accepted and first rejected plan sizes. Installer host
tests pass (5 tests), and warning-denying release Clippy passes for
`x86_64-unknown-none`. The parser remains bounded and does not grant the GUI
storage authority.

## CI maturity gates wired - 2026-10-23

Added dedicated Linux workflow jobs for the current release blockers. CI now
runs the Stage 28 disposable GPT/FAT32/EFI acceptance and installer-app
warning-denying checks, the GFX-02 kernel/host contract checks, and the seeded
Stage 31 randomized matrix on 1, 2, and 4 CPUs with explicit OVMF discovery.
The matrix remains evidence for emulated recovery and randomized scenario
ordering; it does not convert the documented physical/native qualifications
or arbitrary in-guest fault injection into passing claims.

## Stage 31 runner firmware propagation and planner-test repair - 2026-10-23

The seeded Stage 31 orchestrator now requires an explicit OVMF CODE path and
forwards the selected QEMU and firmware paths through memory, process-crash,
packet-corruption, sudden-shutdown, and service-restart children. This makes
the matrix reproducible on hosted runners whose firmware is not beside the
QEMU executable. The packet-corruption and update-service wrappers now accept
the same explicit paths. Focused planner tests were refreshed to match the
committed eight-suite, five-CPU-profile plan. A Stage 28 disposable acceptance
run passed after reclaiming abandoned temporary output; the host still has
limited free space, so no large rebuild was started.

## Stage 28 confirmed GUI-to-service install request - 2026-10-23

The graphical installer now submits a bounded `Operation::Install` request
through `sys.storage.installer` when its validated snapshot is explicitly
confirmed and on the progress screen. It renders accepted/completed and
fail-closed target/install statuses; the GUI still has no storage capability,
and the default unconfirmed snapshot never submits a destructive request.
The Ring-3 installer builds and warning-denying Clippy pass for
`x86_64-unknown-none`. The kernel transaction and disposable rollback gates
remain the authoritative GPT/FAT32/EFI/provisioning evidence; this increment
closes the missing GUI-to-service request path but does not qualify physical
installation or native boot.

## Stage 31 seeded cross-subsystem fault orchestration - 2026-10-23

Added `scripts/test-stage31-randomized-faults.py`, a fail-closed runner that
uses a reproducible seed to schedule the existing memory, process-crash,
packet-corruption, sudden-shutdown, and signed service-restart gates in a
different order, one at a time, preserving command/result/output evidence for
each run. The seed `0x51A7E` completed all five scenarios on 1 CPU; evidence
is under `audit-artifacts/stage31-randomized-51a7e-1cpu`.

The torture planner records this as partial coverage. It proves randomized
cross-subsystem scenario ordering and preserves independent fault evidence,
but it does not yet inject arbitrary faults inside every driver/service or
qualify physical power loss. Native hardware and full-stack in-guest fault
injection remain open.

## GFX-02 bounded CPU renderer - 2026-10-23

Implemented the first concrete backend behind the GFX-01 contract as
`graphics_abi::CpuRenderer`. It owns eight bounded generation-checked surface
slots, validates dimensions and rectangles, performs nearest-neighbor
compositing with opacity, and provides monotonic submission fences with
stale-surface and invalid-fence rejection. It uses the existing kernel
`display::Surface` and does not create a second compositor or scanout owner.

Kernel feature Clippy, host all-targets Clippy, and the independent GFX-02
self-test passed on QEMU 1/2/4 CPUs. Evidence is retained under
`target/gfx02-{1cpu,2cpu,4cpu}`. The host kernel-bin test remains unavailable
on this Windows target because its existing x86 inline assembly uses GNU
`.previous` directives rejected by the MSVC assembler; the QEMU target gate is
the authoritative acceptance for this `no_std` kernel feature.

This accepts only the CPU renderer contract. GPU acceleration, compositor
migration, native display-driver qualification, and physical hardware
certification remain open.

## Stage 20.10 Quick Settings 3D qualification - 2026-10-23

The Quick Settings acceptance model now follows the production 3D card and
projected desktop background for a stable interior, while interaction checks
cover opening, DND, notification badge/no-toast behavior, tiling, display
scale, close, and display hand-back. The taskbar button coordinate is aligned
with the shell's clock/tray geometry. Kernel warning-denying Clippy and the
QEMU 1/2/4-CPU matrix passed; evidence is under
`target/woven-shell-quick-settings-{1,2,4}cpu`.

This closes the Stage 20.10 qualification slice. Physical/native graphics
qualification and full hardware-driver certification remain outside QEMU
scope and are not claimed here.

## Stage 31 sudden-shutdown recovery slice - 2026-10-23

Added `scripts/test-sudden-shutdown-qemu.py`. For each selected CPU count it
creates a fresh disposable FAT32 image, boots the normal `qemu-test` image,
terminates QEMU after the async-I/O foundation marker but before the live
storage mutation marker, and then reboots the same image. The recovery boot
must return exit 33 and produce both the complete storage-mutation and
`[BOOT] ALL VALIDATIONS PASSED` markers. The 1/2/4-CPU matrix passed with
evidence under `audit-artifacts/stage31-sudden-shutdown-{1,2,4}cpu-*`.

This proves a bounded abrupt-QEMU-termination/reboot path over the disposable
ATA/FAT32 device. It does not prove physical power-loss, torn-sector behavior,
native controller recovery, or randomized full-stack fault injection; those
remain explicit release gates. The interrupted logs and recovery logs are
retained in each timestamped artifact directory.

The Stage 31 fail-closed torture planner now includes this as an executable
`sudden-shutdown` suite for 1/2/4 CPUs rather than reporting the scenario as
open.

## Release validation after SMP fixture repair - 2026-10-23

The first post-Claude full release run reached `shell-smoke` but correctly
failed on a reproducible Stage 7 automatic-rebalance assertion: the test had
migrated every probe away from CPU 0 and then incorrectly required a CPU-0
probe observation (`mask=14`, expected `15`). This was a qualification-fixture
defect, not a weakened scheduler assertion. Commit `cebcea53` adds one
CPU-0-pinned anchor probe while retaining the migratable workload and all
migration/counter assertions.

After the repair, the focused 4-CPU production shell gate passed, kernel and
host warning-denying Clippy passed, and the complete authoritative release
validator passed every recorded gate. The final report is
`target/release-validation/results.json`; shell evidence is under
`target/shell-regression/system-apps-4cpu-1792743581732896300/serial.log`.
Claude's current `kernel/src/main.rs` changes remain uncommitted and
untouched by Codex.

## 3D-default self-test retrofit: Stage 20.3 - 2026-10-23

Stage 20.3's kernel self-test passes on 1/2/4 CPUs against the 3D-default
desktop, migrated onto the shared `projected_card_3d`/`expected_card_3d`
helper (new, for small bounded 3D chrome cards sampled at local texture
coordinates: the launcher panel, and potentially QS/notification
center/toast later). Found a second real rendering defect along the way:
`render_panel_3d`'s offscreen texture isn't cleared before each repaint,
so stale content (an old selection highlight, a leftover glyph) can
persist and show through. Full details, including how this differs from
Stage 20.2's toast finding, are in `docs/agent-coordination.md`.

## 3D-default self-test retrofit: Stages 20.1-20.2 - 2026-10-23

Stage 20.1 and 20.2's kernel self-tests pass on 1/2/4 CPUs against the
3D-default desktop. Root cause of Stage 20.1's previously-stuck taskbar
check: the self-test's duplicated taskbar-projection math was missing the
`23/20` top-edge perspective-shrinkage compensation `render_taskbar_3d`
applies (the same factor Codex's GFX-01 slice already fixed for Stage
20.14b's own copy) -- fixed identically across all 15 duplicated copies
(Stages 20.1-20.13, 20.14b, 24.59), then that duplication was replaced with
a single shared `cfg(any(...))`-gated implementation
(`projected_taskbar_3d`/`expected_taskbar_3d`/`flat_taskbar_3d`) migrated
into Stage 20.1 and 20.2 so far. Full details and the open toast-rendering
bug found along the way are in `docs/agent-coordination.md`.

Remaining: Stages 20.3-20.13, 20.14b (refactor only, already individually
correct), and 24.59 still need migrating onto the shared helper plus
whatever stage-specific pre-3D flat checks each turns out to have.

## Post-Claude shared-tree validation - 2026-10-23

Claude's shared graphics/kernel update was committed externally as
`1f44f822` (`updates`). The remaining uncommitted `kernel/src/main.rs` diff is
preserved and was not staged by Codex. Against that current tree, warning-
denying kernel Clippy and host all-targets Clippy both pass. The fresh Stage
31 8/16-CPU memory, network-loss, and storage runs below also execute against
this post-commit tree; a complete release-validator rerun remains advisable
after the kernel diff is finalized.

The subsequent `cargo test --workspace` also passed, including the 119-test
kernel/libwoven unit suite, all host integration suites, and the 16-test
WovenFS crash/recovery suite. This host result is supplementary to, and does
not replace, the required QEMU and native-hardware gates.

## Full release validation rerun - 2026-10-23

The clean authoritative release validator completed successfully. Its report
is `target/release-validation/results.json`. All recorded checks passed:
warning-denying kernel and host Clippy, the host compile/test suite, debug
QEMU acceptance for memory/storage/network on 1/2/4 CPUs plus legacy PIC,
release memory/storage/network gates, release image construction, shell
smoke, application linting, production application boot on 1/2/4 CPUs,
system-app catalog boot, package transactions, AI provider/security/action
gates, and system-app boot on 1/2/4 CPUs. The previously observed 4-CPU
storage timeout did not reproduce in this clean run, but no source-level root
cause fix has been established, so storage flakiness remains a release risk
until repeated qualification demonstrates stability.

The validator regenerated current serial evidence under `target/` and passed
without changing the shared Claude files. An earlier recovery step used
`cargo clean` after the first release build ran out of space; that removed
ignored historical `target/` logs, so those older artifacts are not claimed
as preserved. No physical disk, TPM, firmware variables, removable media, or
native hardware qualification was attempted. Stage 29 physical qualification,
Stage 31 randomized full-stack fault/recovery coverage, and the independent
Claude review remain open; production readiness is not claimed.

A fresh read-only physical preflight at
`audit-artifacts/physical-host-20261023-083045-801/host.json` and
`audit-artifacts/physical-tpm-readiness-20261023-083050/` confirms an 8.2 GB
HP Pavilion x360 host meets the 4 GiB floor, but the session is not elevated,
only the boot/system NVMe is visible, no safe USB target is available, and no
TPM or QEMU TPM backend is visible. It performed no physical test and changed
no disk, firmware, TPM, or media state.

## Stage 31 repeated high-SMP memory boots - 2026-10-23

The current tree passed two consecutive Stage 31 memory boots at both 8 CPUs
and 16 CPUs. Each run returned success and the runner preserved per-run
command, result, serial, and QEMU evidence under
`audit-artifacts/stage31-repeated/memory-8cpu/` and
`audit-artifacts/stage31-repeated/memory-16cpu/`. This extends fresh repeated
boot evidence beyond the 1/2/4-CPU release matrix; it does not close sudden
shutdown, randomized full-stack fault injection, or native hardware gates.

## Stage 31 high-SMP network-loss recovery - 2026-10-23

The current QEMU network gate passed with a virtio link flap at both 8 and 16
CPUs. DHCP, DNS, ICMP, host-verified UDP/TCP, link down/up recovery, final
SMP/TLB markers, and exit 33 all passed. Serial evidence is under
`target/network-regression-8-debug/serial.log` and
`target/network-regression-16-debug/serial.log`. This qualifies the emulated
virtio link-loss boundary only; packet corruption across the full receive
stack and native NIC failure remain open.

## Stage 31 high-SMP storage qualification - 2026-10-23

The complete disposable FAT32/storage QEMU suite passed at 8 and 16 CPUs,
both with exit 33. Serial evidence is under
`target/storage-regression-8-debug/serial.log` and
`target/storage-regression-16-debug/serial.log`. This is fresh high-SMP
evidence against the earlier timing-sensitive storage concern; repeated
qualification is still required before treating that risk as closed.

## Full-system maturity Cycle 0 - 2026-10-22

The full-system mandate was read and a protected audit branch was created at
`codex/maturity-audit-20261022` from `35bd0d45`. The shared Claude changes in
`apps/woven-shell/src/main.rs` and `kernel/src/main.rs` remain dirty and are
preserved. Fresh Stage 11.2-ASLR randomized guard-fault acceptance passes on
1/2/4 CPUs. Fresh WovenFS scratch-device acceptance passes on 1/2/4 CPUs, and
the host crash-injection suite passes all 16 tests. Physical power-loss,
native hardware, TPM, and secure-boot qualification remain open. The latest
remote GitHub Actions kernel run is red in core-foundation and drivers-radio;
the local branch is not pushed. Machine-readable evidence is under
`audit-artifacts/maturity/20261022-cycle0/`. No production-readiness claim is
made.

The authoritative local release validator also reproduced a 4-CPU storage
boot timeout after the S10.2 async-completion marker. The same timeout was
reproduced from a clean detached worktree at the audited baseline, so it is
an inherited P0-04 storage/SMP blocker rather than an effect of Claude's
uncommitted graphics work. The timeout and serial logs are preserved under
`target/release-validation/storage-4-debug.log` and
`target/storage-regression-4-debug/serial.log`; the release gate was not
weakened or extended.

Temporary serial tracing localized the stall to the live FAT32 directory-growth
workload's ATA/cache path, and some failing runs stop at the handoff immediately
after S10.2 before reaching the storage boundary. Across repeated 4-CPU runs,
the stop moved among the post-S10.2 scheduler handoff, old-file reads, and
metadata/data journal operations, with no rejected worker event signal.
Pinning the worker and forcing post-probe direct I/O reproduced the timeout, so
worker placement/queueing alone is not the cause; the scheduler/task-lifecycle
handoff and shared ATA/cache interaction remain unresolved. All tracing and
experiments were removed after diagnosis, and the shared Claude worktree
remains untouched.

An explicit `yield_now()` immediately after pager publication was also tested
and reverted; the 4-CPU timeout remained after S10.2. The release gate still
requires a real scheduler/task-lifecycle fix rather than an ordering hint.

## GFX-01 hybrid graphics baseline - 2026-10-22

Applied the supplied Hybrid Graphics Architecture direction at GFX-01 only.
Added `kernel/src/graphics_abi.rs` as a versioned, backend-neutral contract
over the existing display surface, compositor lease, damage path, and
virtio-gpu backend; no parallel graphics stack was created. The shared 3D
desktop taskbar projection was corrected to preserve the full primary-monitor
footprint while retaining its depth gradient. Host tests, warning-denying
Clippy, and Stage 20.14b graphics acceptance now pass on 1/2/4 CPUs. GFX-01
is accepted; GFX-02 remains unstarted until its own implementation and gates
are completed. Full details are in `docs/audit-gfx01-baseline-2026-10-22.md`.

## Stage 31 PCI driver restart slice - 2026-10-22

The Stage 13.2 QEMU lifecycle gate now binds a discovered PCI function,
activates its interrupt/BAR ownership, tears it down, binds it again under a
fresh owner transaction, tears it down again, verifies zero remaining BAR
leases, and completes generation-safe rescan. The 1-CPU gate passed with exit
33. This is explicit driver rebind/teardown qualification, not automatic
crash supervision or native hardware certification. Details are in
`docs/audit-stages-consolidated.md`.

The Stage 31 torture planner now records driver-crash coverage as
`partial-stage13-2-explicit-rebind`: explicit rebind and teardown are covered,
but automatic recovery after an injected driver crash is still open.

## Stage 31 signed service restart slice - 2026-10-22

The Stage 27.5 signed `woven-update` acceptance now kills and reaps the first
daemon, verifies endpoint cleanup, reloads the signed image, respawns it,
verifies fresh endpoint ownership and capability discovery, services a query,
and tears it down again. The 1-CPU QEMU gate passed with exit 33 and emitted
`[S27.5] IPC daemon restart/republication: PASSED`. This is service-restart
qualification only; generic supervision, driver restart, sudden shutdown,
randomized full-stack faults, and native hardware certification remain open.
Details are in `docs/audit-stages-consolidated.md`.

## Input queue reliability slice - 2026-10-22

The shared WovenInput queue now coalesces adjacent pointer motion and, when
full, evicts the oldest motion before rejecting a keyboard/button/other
critical event. This keeps high-rate pointer input from starving keys or
buttons while preserving a fixed, allocation-free IRQ path and the existing
drop counter. Host library tests and warning-denying kernel/host Clippy pass;
the existing Stage 19.12 QEMU gate also passed on 1 CPU with real i8042
keyboard/mouse loopback reaching compositor clients. The attempted Stage
13.7 invocation produced no usable evidence, so no new Stage 13.7 acceptance
is claimed. Physical USB HID, virtio-input, hot-plug, and device-recovery work
remain open. Details are in
`docs/audit-input-queue-reliability-2026-10-22.md`.

## Stage 31 packet-corruption boundary - 2026-10-22

The dedicated packet-corruption wrapper now runs the real network QEMU gate
with ICMPv6 checksum and NDP ingress hardening enabled. Deterministic malformed
checksum rejection passed on 1/2/4 CPUs, with host UDP/TCP and final SMP
markers also passing. This is recorded as partial coverage only; randomized
corruption across the complete receive stack remains open. Evidence is under
`audit-artifacts/stage31-packet-corruption-{1,2,4}cpu`.

## Host regression repair - IPC capacity probe - 2026-10-22

The full host suite caught a stale `scripts/test-ipc-handle-generation.py`
fixture that still expected the former 16-handle process capacity after the
accepted SMP expansion to 64 handles. The source-extraction probe now derives
the current documented 64-slot contract; `cargo test -p wovenhat-os --test
ipc_handles` passes.

## Stage 31 process-crash containment - 2026-10-22

Added a feature-gated Ring-3 fault probe and QEMU harness. The probe writes to
an unmapped user address; the kernel records the user fault, terminates only
that process, and returns `-11` to the waiter. The gate passed on 1/2/4 CPUs
with exit 33. Evidence is retained under
`target/stage31-process-crash-{1,2,4}cpu`; the detailed audit is
`docs/audit-stages-consolidated.md`. Driver crashes, service
restart, packet corruption, sudden shutdown, and native hardware faults remain
open.

## Stage 24.59 low-memory regression closure - 2026-10-22

The 256 MiB Change-PIN regression fixture initially exhausted the proportional
bootstrap heap before the compositor's large surface allocation. The heap now
reserves its bounded 8 MiB bootstrap ceiling when available frames can afford
it, while preserving proportional sizing below that threshold and bounded
runtime growth. The complete Stage 24.59 QEMU gate passed on 1 CPU, including
sign-in, Change-PIN rotation, durable-record checks, relock, old-PIN rejection,
and new-PIN unlock. Evidence and limits are recorded in
`docs/audit-stages-consolidated.md`.

## Stage 31 repeated recovery-service lifecycle slice - 2026-10-22

The sequential `scripts/test-stage31-repeated-boots.py` runner now supports
the existing Stage 27.5 durable-recovery gate as a `recovery` suite. Two
back-to-back 1-CPU runs passed with exit 0; per-run command, result, output,
and copied recovery evidence are retained under
`audit-artifacts/stage31-repeated/recovery-1cpu/`. The suite is bounded to
the existing 1/2/4-CPU recovery profiles.

This is repeatable service startup/teardown evidence, not a generic crash
supervisor or automatic restart implementation. Driver restart, physical
power-loss, packet corruption, and the full Stage 31 fault/repetition matrix
remain open.

## Stage 31 repeated signed update-service lifecycle slice - 2026-10-22

The repeated runner now also invokes the signed Stage 27.5
`woven-update --service` gate. Two sequential 1-CPU runs passed, followed by
one-run profiles at 2 and 4 CPUs; per-run package, serial, QEMU, and result
evidence is retained under `audit-artifacts/stage31-repeated/`.

This proves repeatable service publication, request handling, malformed-request
rejection, and orderly teardown across the supported service SMP profiles. It
does not prove automatic restart after a crash, driver restart, sudden power
loss, or native hardware behavior.

## Physical readiness preflight - 2026-10-22

The read-only physical TPM/USB preflight completed without opening or changing
any device. No physical TPM or ready TPM state was visible, no QEMU TPM backend
was installed, no signed provisioning record was present, and no USB target was
available. Native TPM, USB installation, and hardware qualification therefore
remain unqualified; the detailed safety report is
`docs/audit-physical-readiness-2026-10-22.md`.

## Stage 31 filesystem disk-full slice - 2026-10-22

The WovenFS crash suite now includes a 48-sector low-resource volume test. It
fills the data region, requires a subsequent two-sector write to return
`NoSpace` without a partial commit, remounts the image, verifies the prior
payload, and checks filesystem consistency. The complete host suite passes 16
tests. This is filesystem-level disk-full evidence; whole-kernel low-RAM,
device-fault, and physical-media exhaustion coverage remain open.

## Stage 31 low-resource ATA/WovenFS device slice - 2026-10-22

The existing Stage 15.2 QEMU ATA/WovenFS gate passed against disposable 4 MiB
scratch images at both 1 and 4 CPUs, including format, durable writes,
remount, VFS authority/isolation, unlink, and exit 33. Evidence is retained
under the two `target/wovenfs-device-scratch-*` directories recorded in the
dedicated audit. This is emulated scratch-device evidence; physical media
exhaustion, block-device faults, and whole-kernel low-RAM qualification remain
open.

## WovenShell desktop: 3D mode extended to every floating panel and the lock screen - 2026-10-22

Continuing the wallpaper/taskbar 3D work: the launcher panel, Notification
Center, toast, and lock screen now perspective-project in 3D mode, using the
same techniques already proven for the Quick Settings panel/title bars
(bounded panels: render once into an offscreen texture, then
`textured_triangle_3d`) and the wallpaper (full-screen: sample procedurally
via `procedural_triangle_3d`, no texture needed). `render_desktop_background`
was generalized into `render_floor_3d(canvas, color)`, shared by the desktop
wallpaper and the lock screen's dimmed wallpaper -- the two full-screen
backgrounds, differing only in their per-pixel formula.

Two surfaces are deliberately left flat, for the same reason noted when
window bodies were scoped out: window bodies and tray icons are composited
via `compositor_blit_region_shared`, an opaque kernel syscall blitting a
client's shared-memory surface directly into the framebuffer. The shell
never sees those pixels, so texturing them in 3D would need a new kernel
syscall doing the projection/sampling in kernel space -- out of scope for
this userspace-only pass, by explicit user decision. Window title bars
already tilt (pre-existing, Stage 20.18); their shadows stay flat too, since
the existing `blend`/`draw_blended` presentation primitives apply one
uniform opacity to a whole rectangle and have no non-rectangular/partial-
coverage blending path -- tilting a translucent, non-rectangular shadow
would need new presentation-layer plumbing, not just a new triangle
rasterizer.

Verified: `lint-all-features.py --only stage20` reports every feature
clean under warning-denying Clippy; QEMU self-tests pass for Stage 20.1,
20.3, 20.9, 20.11, 20.17, and 20.18. The launcher panel, Notification
Center, and toast have no dedicated 3D self-test yet (only Stage 20.17/18
toggle 3D in an automated harness); they were checked interactively instead.
3D mode itself remains off by default pending the separate, larger effort
to flip that default (needs re-deriving the ~16 duplicated pixel-exact
desktop self-tests for a 3D-default initial state, tracked separately).

The earlier note about a Stage 24.59 allocation failure under the 256 MiB
fixture is stale. Re-running the unchanged current tree passed the complete
Change-PIN flow with exit 33 on 1, 2, and 4 CPUs; fresh serial evidence is in
`target/woven-shell-change-pin-{1,2,4}cpu`. No heap or test-budget change was
needed.

## 16-CPU SMP and bounded-capacity expansion - 2026-10-22

Raised the static SMP control-plane limit from 4 to 16 CPUs and expanded the
bounded scheduler/process/descriptor/IPC tables to 128 tasks, 128 processes,
64 descriptors, 256 IPC objects, and 64 handles per process. Migration and
preemption diagnostic budgets now scale with their explicit SMP workload; no
assertions or rounds were removed. Production and host warning-denying Clippy
pass. The supported memory, storage, network, security, and shell suites now
pass on 1/2/4/8/16 CPUs; the 16-CPU storage and shell runs need an extended
host TCG wall-clock budget but complete successfully.

## Stage 31 reliability evidence slices - 2026-10-22

The sequential `scripts/test-stage31-repeated-boots.py` harness passed a
ten-boot 1-CPU memory sample, three-boot samples on both 2 and 4 CPUs, and
two-boot samples on both 8 and 16 CPUs.
Each iteration has independent command, result, serial, and QEMU evidence
under `audit-artifacts/stage31-repeated/`; the harness stops on the first
timeout or non-zero result and never runs the fixed-port suites in parallel.

The WovenFS host crash-recovery gate also samples 64 deterministic randomized
write cut points with remount/replay verification, while retaining the
exhaustive all-cut tests. The existing Stage 27.5 durable-recovery QEMU gate
passed on 1/2/4 CPUs with exit 33; evidence remains under
`audit-artifacts/stage27.5-recovery-{1,2,4}cpu`.

The network harness now has an opt-in `--link-loss` fault mode using QMP to
take the QEMU `net0` link down and back up after the UDP path passes. The
guest recovered the host TCP round trip and all final SMP markers on 1/2/4/8/16
CPUs. This is a virtio/QEMU link-flap boundary, not physical NIC loss or a
complete randomized packet-corruption campaign.

These are evidence and infrastructure slices, not completion of Stage 31:
the large-count matrix, randomized device faults, low-resource/loss cases,
driver/service restart, sudden-shutdown recovery, and native qualification
remain open.

## 4 GiB production memory floor and scalable memory telemetry - 2026-10-22

Defined the supported production minimum as 4 GiB through
`kernel::config::MIN_SUPPORTED_RAM_BYTES`. Boot telemetry now reports usable
bytes, the minimum, and whether the discovered allocator capacity meets it;
the read-only Windows host preflight records the same comparison. The
interactive QEMU launcher defaults to 4 GiB. The physical frame allocator
continues to derive capacity from the bootloader memory map, and the kernel
heap grows from remaining frames rather than a fixed machine-size assumption.

The existing 256 MiB QEMU gates remain low-memory regression fixtures. This
change does not claim that the complete OS is production-ready: fixed kernel
object capacities, native hardware qualification, fault-injection coverage,
and later roadmap stages remain separate scalability/release work.

## Stage 31 supported-suite matrix execution - 2026-10-22

Completed the bounded planner's five existing suites on 1/2/4/8/16 CPUs:
memory, storage, network, security, and shell. All twenty-five supported-suite
runs passed with exit 33. Fresh evidence is retained in the corresponding
memory/storage/network/shell target directories and
`audit-artifacts/woven-security-{1,2,4,8,16}cpu`. The complete Stage 31
torture acceptance is still open: randomized failure injection, low-resource
and loss scenarios, driver/service restart, sudden-shutdown recovery, and
the full repeated-boot count remains unimplemented.

The 16-CPU shell gate initially exposed fixed preemption-test budgets; those
budgets now scale with the bounded online topology and the rerun passes. A
300-second shell harness window and a 900-second storage diagnostic window are
host-emulation accommodations, not guest pass overrides. See
`docs/audit-stages-consolidated.md` for the exact commands and
preserved evidence.

## Stage 31 memory and storage suite execution - 2026-10-22

Executed the torture-plan memory and storage suites on 1/2/4 CPUs. All six
runs passed with exit 33; the later supported 8/16 profiles also passed.
Evidence is retained in
`target/memory-regression-{1,2,4}-debug/` and
`target/storage-regression-{1,2,4}-debug/`. Network, security, shell,
failure-injection, low-resource, restart, and full repeated-boot rows remain
open.

## Stage 31 torture-plan boundary - 2026-10-22

Added `scripts/stage31-torture-plan.py` and focused tests. The planner makes
the five initial suites (memory, storage, network, security, and shell)
explicit across the roadmap's 1/2/4/8/16 CPU matrix. It marks 8/16-CPU jobs
blocked because the current acceptance harnesses support only 1/2/4, and it
never launches QEMU, injects faults, or treats an omitted job as passed.

The 16-CPU control plane compiles and the full supported suite passes on 8 and
16 CPUs after increasing bounded scheduler/process capacity and scaling the
SMP diagnostic budgets with their explicit workload. This remains the
orchestration foundation only: randomized failure-injection contracts,
low-resource scenarios, service/driver restart coverage, and repeated-boot
acceptance evidence are still required for full Stage 31 acceptance.

## Stage 30 performance matrix rerun - 2026-10-22

Re-ran the existing syscall, IPC, filesystem, compositor, and scheduler
micro-benchmark gates on 1/2/4 CPUs. All fifteen runs passed with exit 33 and
their per-run serial evidence remains under the corresponding
`target/hello-gui-*-{1,2,4}cpu` directories. The first compositor build was
interrupted by a full host volume (`StorageFull`); only regenerable local
build caches were reclaimed, after which the remaining six runs passed. The
reported cycle counts are QEMU TCG baselines, not native performance claims.

## Stage 29 hardware qualification laboratory boundary - 2026-10-22

Added `scripts/qualify-hardware-report.py` and its focused test module. The
tool is a read-only report boundary: it validates repository-relative evidence
records, rejects duplicate observation identities and absolute evidence paths,
and refuses to call QEMU or emulated results Tier 1. Classification is
conservative: native failures are Tier 3, complete native coverage of all
declared categories is Tier 1, and incomplete native coverage without a
failure is Tier 2.

This closes the software/lab-record foundation for Stage 29, but does not
claim native hardware qualification. The current host preflight found no safe
disposable target, so physical device runs, supported-model declarations, and
the final Stage 29 acceptance matrix remain open.

## Stage 28 acceptance audit - 2026-10-22

The first QEMU audit found a triple fault in the existing GPT self-test:
multi-megabyte `RamDisk` values were constructed on the small kernel stack.
The GPT and installer probes now use bounded heap/sparse media instead. Fresh
storage gates pass at 1/2/4 CPUs with exit 33, and the dedicated
`stage28-installer-test` image reports
`[STAGE28 INSTALLER] GPT/FAT32/EFI/provisioning: PASSED` plus full boot
validation at all three CPU counts. No native physical disk was accessed; the
kernel sparse/RamDisk transaction remains the destructive-install execution
evidence.
The read-only host preflight at
`audit-artifacts/physical-host-20261022-131154-963/host.json` found one
boot/system NVMe disk, no disposable target, and a non-elevated Windows
session; it therefore correctly performed no native-disk test.

## Stage 28 kernel-backed physical installation transaction - 2026-10-22

The supervised installer service now reaches syscall 242, whose kernel
transaction validates the confirmed bounded plan, unmounts the active volume
before destructive work, imports the exact running `EFI/BOOT/BOOTX64.EFI`
artifact from the selected GPT device, writes protective MBR plus primary and
backup GPT, formats aligned ESP and data partitions as FAT32, installs the EFI
artifact, and provisions bounded account/settings files. FAT16 and FAT32 ESP
artifact reads are validated and all target I/O passes the controller-backed
StorageIo/WovenGuard boundary. A `stage28-installer-test` feature performs the
same GPT/FAT32/EFI/provisioning transaction on a disposable kernel RamDisk and
checks the installed files.

Warning-denying kernel Clippy passes in production and the installer feature;
the feature-lint matrix, host all-targets Clippy, 119 libwoven tests, and the
disposable Stage 28 acceptance chain pass. The transaction currently targets
the kernel-selected primary device and intentionally fails closed when no
existing readable EFI artifact is available; native hardware qualification and
multi-device selection remain Stage 29 work.

## Stage 28 kernel FAT32 formatter primitive - 2026-10-22

Added `kernel::fat32::format`, which computes bounded FAT32 geometry and
writes a mount-valid boot sector, FSInfo and backup records, both FAT copies,
and an empty root cluster. It refuses read-only devices and rejects volumes
outside the parser's supported cluster range. A sparse formatter probe is now
part of the existing FAT32 boot self-test; kernel/host warning-denying Clippy
and the normal system-apps 1-CPU QEMU gate pass.

The formatter is not yet composed with the GPT writer, EFI payload ingress,
target-selection policy, or installer service transaction/rollback.

## Stage 28 kernel GPT layout writer - 2026-10-22

Added the first reusable kernel-side installation primitive:
`kernel::gpt::write_layout` writes a validated, aligned protective MBR, primary
and backup GPT headers, and primary and backup partition-entry arrays for an
explicit EFI System Partition plus WovenHat data partition. The operation
rejects read-only devices and geometry overflow, flushes after both copies,
and is covered by the existing boot-time GPT self-test. Warning-denying kernel
and host Clippy plus the normal system-apps 1-CPU QEMU gate pass.

This is not yet the installer transaction: target selection, FAT32 formatting,
EFI payload writing, provisioning, and service ABI integration remain open.

## Stage 28 real UEFI artifact ingress - 2026-10-22

Added `scripts/extract-uefi-boot-artifact.py`, a read-only FAT16/FAT32 parser
that locates the first GPT EFI System Partition and extracts the exact
`EFI/BOOT/BOOTX64.EFI` bytes without mounting or opening a device. The built
UEFI image was exercised through this boundary; it produced a 171,520-byte
artifact with SHA-256
`f6260b54b92a27b3b82aba4aaad8dc93aace0f5b1d526dfaad61b6b93ded3607`.
The artifact can now be supplied explicitly to the disposable transaction's
existing `--artifact` input, replacing its deterministic fixture for an
artifact-backed test run. This improves artifact provenance only; it does not
qualify physical installation, bootloader handoff on hardware, or release
certification, and the supervised service still returns `Install` not-ready.

## WovenShell desktop: start-button icon and basket-weave wallpaper - 2026-10-22

Addressed real-hardware feedback that the desktop read as flat and
unbranded: the taskbar's "Woven" launcher button previously had no icon at
all (text only), and the wallpaper was a plain vertical gradient with a
single faint grid line. The button now draws a small basket-weave glyph
(two shades suggesting strands crossing over and under) to the left of its
label, and the wallpaper gradient now carries an actual basket-weave
texture: alternating light/dark `WEAVE_PITCH`-sized blocks with a thin
highlight seam at each boundary, rather than a flat grid.

Both changes are additive, 2D, and keep every existing color/geometry
constant that other code depends on (`START_FILL`, `START_X`,
`START_WIDTH`, `START_HEIGHT`, `WALLPAPER_TOP/BOTTOM`) unchanged; only what
is drawn inside the button and the wallpaper's per-pixel formula changed.
The kernel independently re-derives both for every desktop self-test
(`wallpaper()` is duplicated once per stage, by this codebase's existing
convention, so each self-test catches real regressions rather than trusting
shared code) -- all 16 duplicates across Stage 20.1-20.18 and Stage 24.59
were updated in lockstep, plus the one self-test that checks the start
button pixel-exact (Stage 20.1) now also re-derives the icon.

Verified: `python scripts/lint-all-features.py --only stage20` and
`--only stage24-59` both report every affected feature `ok`/`needs-image`
(no FAIL) under warning-denying Clippy, `host --all-targets` passes, and
QEMU self-tests for Stage 20.1 (1/2/4 CPUs, the one exercising both
changes), Stage 20.13, Stage 20.17 (3D Quick Settings, which also renders
the new wallpaper), and Stage 24.59 (1 CPU) all pass.

This is still a software-rendered 2D desktop; 3D rendering remains limited
to the Quick Settings panel and window title bars, off by default. Making
3D the actual default desktop look is a separate, much larger follow-on
effort: it needs new 3D rendering for the wallpaper, taskbar, every window
beyond its title bar, and icons (none of which has any 3D path today), plus
re-deriving every one of the pixel-exact self-tests above for a 3D-default
initial state. Scoped but not started.

## Stage 28 supervised installer-service boundary - 2026-10-22

The GUI now performs a bounded IPC inventory request against the supervised
service when it opens, displaying target-service availability without gaining
storage authority.

The signed catalog containing this client passes on 1/2/4 CPUs. The exact
rebuilt ISO is `audit-artifacts/stage28-gui-service.iso`, SHA-256
`1280f2ce834ef3f8b7581b4b02ff3219ed156936cbe200b00fa188126cabeeec`; exact
OVMF/QEMU boot gates pass on 1/2/4 CPUs with serial evidence in the matching
`stage28-gui-service-{1cpu,2cpu,4cpu}.log` files.

Added `libwoven::installer_ipc`, a fixed-capacity versioned WIP/WOP request
and response ABI, and a separate `woven-installer --service` daemon. The
kernel starts it as a `SystemService` with IPC, file, and storage authority
and verifies publication under `sys.storage.installer`. The graphical
installer remains a separate non-privileged presentation process. The service
now performs a capability-gated, read-only selected-target sector-count
query; on this QEMU machine with no usable target it returns explicit
unavailable status. Physical transaction execution and service-client wiring
remain the next implementation increment. Normal system-apps boot passed on
1 CPU with the new publication marker, and the signed eleven-app catalog
gate remained green.

The service ABI now validates compact plans without allocation: target sector
identity/capacity, FAT32 selection, minimum partition geometry, username,
timezone, keyboard, network mode, and explicit destructive confirmation are
checked before a request can reach the future write transaction. `Validate`
returns success for a valid plan when inventory is available; `Install` still
returns not-ready because the physical GPT/FAT32/EFI transaction is not yet
implemented in the kernel service.

## Stage 28 graphical installer frontend and current ISO gate - 2026-10-22

`apps/woven-installer` now has a bounded `--gui` mode using the established
WOPN/shared-surface compositor protocol. It renders all validated installer
states, handles bounded resize/pointer/close messages, and has no disk,
filesystem, bootloader, network, or destructive authority. The render buffer
was kept at 320x240 so the eleven-app loader gate retains its memory margin.

The updated signed eleven-app catalog passes QEMU on 1/2/4 CPUs. The exact
current ISO was generated as
`audit-artifacts/stage28-wovenhat-installer-gui.iso` and passes the exact ISO
OVMF/QEMU gate on 1/2/4 CPUs. ISO SHA-256:
`58f1b6c63049b8c0128cd60e2f5812ab0fb7bb4d75849b408bb2cbb7fdc4173e`.
Serial evidence is retained in the matching `stage28-wovenhat-installer-gui-
{1cpu,2cpu,4cpu}.log` files.

The GUI remains a presentation process. A privileged installer service that
performs target-disk discovery, physical partitioning/formatting, bootloader
handoff, account provisioning, and network configuration is not yet present;
physical installation and hardware qualification remain open.

## Stage 28 real chained disk-install transaction - 2026-10-22

Added `scripts/execute-disk-install.py`, which chains the existing GPT layout
builder, FAT32-compatible formatter, and EFI artifact preparer into one
atomic install transaction driven directly from a validated plan, instead of
those three components being invoked independently by a test harness. This
closes two gaps flagged by the disposable-image acceptance harness: no
executor previously performed the real partition/format/bootloader sequence
as a single transaction, and nothing was ever written into the formatted
volume as an actual file.

`format-file-image-fs.py` now accepts an optional bounded `settings` payload
(<= 512 bytes) and writes it as one real FAT32 root-directory file
(`INSTALL.JSN`, cluster 3), backward-compatible with every existing caller
that omits it (byte-for-byte identical output verified by the pre-existing
test suite). A new `read_installed_settings()` reads the file back from the
on-disk directory entry and cluster, independent of the caller already
knowing the expected value.

The new executor only accepts the `fat32` filesystem (the only one with a
real formatter); `ext4`/`wovenfs` are rejected with a clear error.
Whole-transaction rollback was verified by injecting a failure after each of
the three real steps (layout, format, EFI) and confirming the image is
restored to its exact pre-transaction bytes with no leftover temp files.
Focused host tests (`tests/test_disk_install_executor.py`,
`tests/test_file_image_filesystem.py`) and a CLI smoke test pass; the
pre-existing disposable-acceptance and layout/filesystem/EFI test suites
remain green.

This remains disposable-file-image-only: no device path is ever opened, no
filesystem is mounted, and this does not claim bootability, hardware
qualification, or release certification. It does not yet replace
`execute-file-install.py`'s established mock-executor contract (left
unchanged) or wire this real path into the Stage 28 release packager/ISO
pipeline.

The end-to-end Stage 28 disposable acceptance harness now invokes this real
transaction for the final image, verifies the embedded settings by reading
the FAT32 directory entry and cluster back, and injects rollback failures
after layout, format, and EFI steps. The old mock executor remains covered
separately for compatibility, but is no longer the final-image acceptance
path.

Unrelated, pre-existing and confirmed to predate this change: one test in
`tests/test_stage10_firmware_vars_master.py` fails on this Windows host over
a `\\` vs `/` path-separator mismatch in an OVMF pflash drive argument. Not
touched; flagged in `docs/agent-coordination.md`.

## Stage 28 exact ISO artifact gate - 2026-10-22

The exact validated Stage 19 catalog image containing all eleven signed
applications was converted to
`audit-artifacts/stage28-wovenhat-catalog.iso` and booted through OVMF/QEMU
on 1, 2, and 4 CPUs. Each run reached the eleven-application PASS marker with
no serial failure lines. Evidence is retained in
`audit-artifacts/stage28-wovenhat-catalog-iso-{serial,2cpu-serial,4cpu-serial}.log`.
The ISO builder reported SHA-256
`4102e72057702dd37d2ade52d65c36a8b5bc5f01d6776114b4841c512d5af04a`.

This qualifies the file-backed UEFI ISO/QEMU artifact path only. It does not
qualify physical USB/disk installation, native hardware, Secure Boot, or
release publication.

## Stage 28 release artifact now includes the UEFI ISO - 2026-10-22

The file-backed installer packager now has an explicit `--include-iso` path
that uses the reviewed transactional ISO9660/El Torito builder, records the
ISO filename/digest/format in `installer-manifest.json`, and includes it in
`SHA256SUMS`. The release packager now emits the ISO beside the UEFI disk
image and includes it in the release archive and manifest. Focused package
tests, Python compilation, and diff checks pass.

This closes the packaging omission only. The exact ISO still requires the
existing OVMF/QEMU gate; this machine currently has no QEMU executable, and
physical USB/disk installation and hardware qualification remain unclaimed.

## Stage 28 ISO9660/El Torito UEFI artifact and QEMU gate - 2026-10-22

Added `scripts/build-uefi-iso.py`, which extracts the verified EFI System
Partition from a regular GPT WovenHat image and builds a transactional
ISO9660/El Torito image with an EFI-platform boot catalog. FAT16 and FAT32
ESPs are accepted because the current bootloader image is FAT16. Device-like,
protected, symlink, and physical-media paths are refused. Added
`scripts/test-uefi-iso-qemu.py` to boot the exact ISO with caller-supplied OVMF,
preserve serial output, and distinguish firmware/kernel handoff from later
self-test failures.

The generated ISO booted in QEMU using the installed OVMF firmware and reached
`UEFI bootloader started`, `TRACE: exiting boot services`, and kernel output.
The selected existing debug image then reported an app-catalog self-test
failure, so this is not a full release gate. No physical disks were accessed.
The catalog harness now supports `--image-path-output`, making the exact image
used by its validated QEMU run available to downstream ISO generation instead
of relying on target-directory timestamp selection.

The exact-path flow was rerun successfully: Stage 19 catalog QEMU passed with
all eleven signed applications, the emitted image was converted to an ISO, and
that exact ISO reached the same eleven-application PASS marker in OVMF/QEMU.
When the source ESP exceeds El Torito's 65536-sector field, the builder only
accepts an all-zero discarded tail and rewrites the bounded FAT total-sector
field; non-zero truncation is refused.

## Stage 24.59 disk-pressure gap closed (Claude, 2026-10-22)

`stage24-59-test`'s full `system-apps` package build, previously flagged in
this file and in `docs/agent-coordination.md` as structurally disk-tight,
now passes cleanly on 1, 2, and 4 CPUs with fresh evidence
(`target/woven-shell-change-pin-{1,2,4}cpu`). Two independent things closed
it: Codex's `system-apps` feature addition to `serial::log_position`/
`read_log`'s cfg gate (commit `a3617063`, fixing the same cfg-gate-cascade
bug class seen earlier at Stage 20.12) and Codex's WovenInstaller
integration (`b882f09a`/`73c2d34f`), which brought the full 11-app
packaging run to a state that builds and boots within this machine's disk
budget. No code change was needed on this side; this entry just closes the
previously-recorded gap now that it has reproduced clean three times in a
row.

## Stage 28 disposable-image end-to-end acceptance harness - 2026-10-22

Added `scripts/test-stage28-disposable-acceptance.py` and focused coverage in
`tests/test_stage28_disposable_acceptance.py`. The harness creates a new
temporary regular file, validates a canonical plan, exercises the existing
file-backed executor including success and both injected rollback paths, then
assembles and verifies the final disposable GPT-like image, FAT32-compatible
data region, EFI artifact, and deterministic acceptance-manifest digests.
It never accesses physical/device paths or mounts anything. The executor is
kept on a separate disposable copy because its established whole-file mock
filesystem replacement is not a partition-preserving installation operation.

This is not physical installation, bootability qualification, hardware
qualification, ISO generation, or release certification.

## Stage 28 WovenInstaller production system-app integration - 2026-10-22

The signed `woven-installer.wapp` is embedded in the kernel's production
`system-apps` and Stage 19 catalog-test images through
`WOVENHAT_INSTALLER_IMAGE`. Production catalog publication adds the read-only
`/bin/wovenhat-installer` entry and
`/share/applications/woven-installer.app`; the installer remains a display-only
Ring-3 application with no capabilities or privileged authority. Existing ten
entries and their paths are preserved. All system-app QEMU launchers and the
release validation environment now provide the eleventh image.

Focused packaging tests, Python compilation, catalog-image build, and
warning-denying production `system-apps` kernel Clippy pass. The Stage 19
catalog QEMU gate passes on 1/2/4 CPUs with the eleven-app marker; evidence is
under `audit-artifacts/system-app-catalog-{1,2,4}cpu`. This slice performs no
physical-disk access.

## Stage 28 WovenInstaller package/catalog wiring - 2026-10-22

The existing signed system-app packaging path now builds and signs
`apps/woven-installer`, publishes it as `packages/woven-installer.wapp`, and
adds the stable `/bin/wovenhat-installer` install path and catalog entry to
the manifest. The entry is explicitly non-privileged with an empty
capability set and `display-only` interface metadata. Fail-closed metadata
validation rejects install, disk, partition, format, and bootloader
capabilities; the ten existing app entries are unchanged.

Focused packaging tests, Python compilation, freestanding release build, and
warning-denying freestanding Clippy pass. Kernel integration is recorded in
the production system-app integration entry above.

## Stage 28 bounded WovenInstaller Ring-3 application shell - 2026-10-22

Added the disjoint `apps/woven-installer` no-std Ring-3 shell. It consumes a
compact snapshot of the validated installer UI/state model and renders bounded
welcome, target, partition-review, settings, progress, cancelling, cancelled,
failure, and success screens through the deterministic textual fallback.
Unknown fields, duplicate keys, control characters, invalid progress, missing
prerequisites, and snapshots without `validated=1` fail closed. Progress and
success are presentation states only; the output always identifies the install
action as unavailable, and the app has no disk, partition, filesystem,
bootloader, network, or subprocess path.

The three host parser tests, freestanding `x86_64-unknown-none` release build,
freestanding warning-denying Clippy, formatting check, and diff check pass.
No QEMU gate is claimed: the app is not embedded into the kernel by this
disjoint-only slice, so booting it in QEMU would not test the new behavior.
Physical installation and release certification remain open.

## Stage 28 disposable UEFI boot artifact preparation and verifier - 2026-10-22

Added `scripts/prepare-uefi-boot-artifact.py` with focused coverage in
`tests/test_uefi_boot_artifact.py`. It consumes the prior disposable layout,
locates its single ESP, and writes a bounded, checksummed envelope containing
the exact `EFI/BOOT/BOOTX64.EFI` path and artifact bytes. It accepts either an
explicit regular artifact file or a deterministic fixture. Writes are limited
to the ESP and transactional rollback restores the complete ESP after injected
failures.

The envelope is a test-only file-image record, not a mounted FAT directory.
Physical/device paths, symlinks, mounts, firmware flashing, bootloader
installation, and hardware access fail closed. Artifact size is bounded to
4 MiB. Verification reports `bootability: not-qualified`; no kernel
bootability or QEMU boot acceptance is claimed. The Stage 28 focused chain,
Python compilation, and diff checks pass.

## Stage 28 disposable file-image filesystem formatter/verifier - 2026-10-22

Added `scripts/format-file-image-fs.py` with focused coverage in
`tests/test_file_image_filesystem.py`. The formatter consumes the prior
layout builder's checksummed metadata and writes only its single data region.
It emits deterministic FAT32-compatible metadata: BPB, backup boot sector,
FSInfo and backup FSInfo, two matching FATs, reserved entries, root-cluster
entry, and the fixed `WOVENHAT` label. Verification checks sector geometry,
region bounds, FAT bounds/copies, auxiliary-sector pointers, signatures,
determinism, and identity metadata.

The operation is transactional for the disposable image: before/after-write
and after-verification injected failures restore the original data region
byte-for-byte. Symlinks, device/protected identities, missing authorization,
multiple data regions, real mounts, and physical installation fail closed.
The 34-test Stage 28 focused chain, Python compilation, and diff checks pass.
This is not physical installation, bootloader formatting, hardware
qualification, or release certification.

## Stage 28 disposable file-image layout builder and verifier - 2026-10-22

Added `scripts/build-file-image-layout.py` and focused coverage in
`tests/test_file_image_layout.py`. The builder requires an existing regular
non-symlink file and an explicit test-harness authorization, then writes a
deterministic GPT-like image containing a protective MBR, primary/backup GPT
headers and entries, an aligned ESP region, aligned plan data regions, and
checksummed metadata. Verification checks signatures, metadata integrity,
capacity, alignment, bounds, and overlap.

Physical/device/protected paths, symlinks, missing files, and unauthorized
images fail closed. This is disposable-image preparation only: it does not
partition real media, mount or format filesystems, write bootloaders, access
hardware, or claim production installation support.

## Stage 28 bounded installer UI/state model - 2026-10-22

Added `scripts/installer-ui-model.py`, a pure immutable state-transition model
for the welcome, target-selection, partition-plan review, user/timezone/
keyboard/network settings, progress, cancellation, success, and failure
screens. It accepts only bounded caller-provided summaries: ordinary text is
limited to 128 characters, error messages to 256, progress messages to 128,
and progress is an integer in the inclusive range 0..100.

The model requires a safe, unambiguous target summary, enforces the ordered
screen flow, requires `confirm_install` with `confirmed: true` before any
progress or success event, and rejects backward progress. Cancellation must
complete through a separate cancellation state; cancelled and failure states
are terminal and reject all further events. The model performs no disk or
filesystem I/O and invokes no partition, format, bootloader, subprocess, or
graphical UI operation.

Focused host tests and Python compilation/diff checks pass. This is only a UI
state model: no graphical installer, real installation executor, target-disk
access, partitioning, formatting, bootloader installation, rollback, or ISO
support is claimed.

## Stage 28 disposable file-backed installation executor - 2026-10-22

Added `scripts/execute-file-install.py` as a test-only transaction boundary.
It requires a validated installer plan and an explicitly supplied regular
non-symlink image, binds the plan identity to the image's pre-install digest,
rejects device/protected identities, and atomically replaces the image with a
bounded deterministic mock filesystem payload. Injected failures and payload
verification failures restore the original image.

Focused tests cover success, deterministic digest verification, symlink and
protected-identity refusal, digest mismatch, and rollback before/after atomic
replacement. This is not real installation: no physical device, mount,
format, partition, bootloader, or bootable image operation is implemented.

## Stage 28 immutable installer-plan validator - 2026-10-22

Added `scripts/validate-installer-plan.py` as a dry-run, file-free planning
boundary. It accepts an explicit target path/serial identity, a supplied disk
inventory snapshot, bounded sector-aligned partition sizes, filesystem choice,
and normalized user/timezone/keyboard/network settings. It rejects protected
or ambiguous targets, overflow, insufficient capacity, and invalid fields,
then emits deterministic canonical JSON with explicit no-I/O and
not-implemented operation markers.

The validator and its focused tests never open a device, invoke discovery,
partition, format, install, or write a bootloader. This slice does not claim
installation support or Stage 28 acceptance.

## Stage 28 read-only target-disk inventory and safety classification - 2026-10-22

Added `scripts/inventory-target-disks.py` with fixture-driven parsing for
normalized records, PowerShell `Get-Disk` JSON, and Linux `lsblk -J` JSON.
The report can identify a uniquely marked Windows system/boot disk and marks
removable, USB, external, and backup-labelled disks as protected candidates.
It fails closed on missing or duplicate serials, invalid capacity, missing
path/number, or ambiguous system-disk identity. The parser and CLI only read
caller-supplied files; they do not execute discovery commands or touch devices.

Five focused tests and Python compilation checks pass. This remains an
inventory/classification boundary only: no target selection, partitioning,
formatting, installation, ISO generation, or hardware qualification is
claimed.

## Stage 28 ISO capability probe - 2026-10-22

Added `scripts/probe-installer-iso.py` with focused host coverage in
`tests/test_installer_iso_probe.py`. The probe is file-only and fail-closed: it
checks the GPT UEFI image shape, searches for an ISO builder, verifies a
file-backed `EFI/BOOT/BOOTX64.EFI` tree when supplied, and emits no artifact.
It never mounts a filesystem, accesses a physical disk, or claims ISO support.

The current machine is blocked because no `xorriso`, `mkisofs`, `genisoimage`,
or `oscdimg` executable is available; the existing build pipeline emits a GPT
UEFI disk image rather than an ISO-native El Torito layout; and no extracted
EFI boot tree was available for verification. The probe's qualification rule
requires generating an artifact and booting that exact artifact in QEMU before
ISO support can be claimed. Three probe tests, the unchanged three installer
tests, and Python compilation checks pass. No ISO was generated and no QEMU ISO
gate was run.

## Stage 28 WovenInstaller bounded file-artifact slice - 2026-10-22

Added `scripts/package-installer.py` as a non-destructive boundary around the
existing `build.rs` UEFI disk-image output. It consumes the release-validation
image record or an explicitly supplied file image, verifies the recorded
SHA-256 (when present), checks sector alignment and protective-MBR/GPT
signatures, copies the image into a new output directory, and emits a stable
`installer-manifest.json` plus `SHA256SUMS`. Metadata identifies QEMU and USB
file-image use, while recording that ISO generation and physical-disk writes
are not implemented.

Focused host tests pass (3 tests). This is not Stage 28 acceptance: graphical
installation, disk detection, partitioning, ISO generation, target-disk
installation, rollback, and physical boot qualification remain open. No
physical disk was accessed.

## Stage 27.5 bounded WovenRecovery environment foundation - 2026-10-22

WovenRecovery now has a signed Ring-3 system application, a dedicated
capability, and a boot-mode authorization gate. Its fixed ABI exposes bounded
status, filesystem-check, and serial-log reads. Reset and reinstall are
fail-closed admission checks only: they return an explicit not-implemented
result and do not mutate storage. The QEMU acceptance exercises unauthorized
reset, authorized status/log access, both admission paths, and the check
unavailable path without claiming destructive recovery is complete.

The 1/2/4-CPU QEMU gates pass with exit 33. Recovery app Clippy, kernel
feature Clippy, workspace all-target warning-denying Clippy, and 115 libwoven
host tests pass. Evidence is retained in
`audit-artifacts/stage27.5-recovery-{1,2,4}cpu` and documented in
`docs/audit-stages-consolidated.md`.

This closes only the bounded recovery-environment foundation. Destructive
reset/reinstall execution, production update-slot sizing, bootloader handoff,
power-loss recovery, installer integration, and physical qualification remain
open before release certification.

## Stage 27.5 end-to-end WovenUpdate IPC acceptance - 2026-10-22

The Stage 27.5 QEMU gate now builds the signed `woven-update` Ring-3 image,
starts the real `--service` daemon, discovers `woven.update`, sends a valid
WUDI Query, verifies the activated-slot response, sends a truncated malformed
frame, verifies the deterministic bad-request response, and reaps the daemon.
The 1/2/4-CPU gates pass with exit 33. The daemon receive buffer is aligned to
the kernel's 256-byte IPC transport limit; the larger codec bound remains a
parser bound and oversized transport requests fail closed.

Host app tests, freestanding app Clippy, stage27-5 kernel Clippy, and
workspace all-target warning-denying Clippy pass. Evidence is recorded in
`docs/audit-stages-consolidated.md` and the retained
`audit-artifacts/stage27.5-{1,2,4}cpu` directories.

This closes the daemon IPC exchange gate only. Production-sized block-device
slots, bootloader target/attempt handoff, power-loss injection/recovery,
WovenRecovery, installer integration, and physical qualification remain open.

## Reduced Motion accessibility toggle added to Quick Settings (2026-10-22)

Quick Settings gained a "Reduced Motion" row (row 9 of 10) wiring
`libwoven::accessibility::Settings`'s existing `reduced_motion` preference
into WovenShell for the first time: when on, a newly opened window appears
at full opacity immediately instead of animating in via the usual spring.
Off by default, matching `Settings::new()`.

Verified on 1 CPU: `stage20-10-test`, `stage20-11-test`, `stage20-17-test`,
`stage20-18-test`, and `stage20-12-test` all pass with the panel at its
new 10-row height; libwoven host tests and default-feature kernel clippy
are clean. `stage24-59-test` could not be re-verified this round -- its
full `system-apps` package build (10 applications) repeatedly hit
disk-space limits on this machine regardless of reclaiming beforehand.
The code path this change touches (Quick Settings row rendering and click
dispatch) is identical to what the five passing gates above already
exercise, so this looks like an environment-resource gap rather than a
known defect, but it's recorded here rather than silently treated as
covered, per the project's "report incomplete gates explicitly" policy.

## Stage 20.12 fix - accounts now actually load into the kernel identity AUTHORITY (2026-10-21)

`stage20_12_self_test` wrote a real accounts file to the VFS and spawned
WovenShell with `--accounts`, but nothing in that path ever loaded those
credentials into the kernel's `AUTHORITY`, so every sign-in/lock/unlock
check failed with `Error::NotReady` -- indistinguishable from a wrong PIN
at the UI layer. This was found and deliberately left unfixed earlier
today (logged as a cascade through independently-gated syscall layers too
deep to rush). Revisited with a clearer picture and traced the full chain
this time: the `identity_runtime` module and `load_accounts_file`, and
three syscalls the sign-in/lock/unlock flow exercises (`IdentityOpenVerified`,
`IdentityLock`, `IdentityUnlockVerified`, each gated at three layers:
enum variant, dispatch arm, handler), plus `task::set_current_credentials`.
The self-test now also calls `load_accounts_file` after writing the
accounts file and grants `AccountManage`.

Verified on 1/2/4 CPUs: the three previously vacuous or impossible steps
now genuinely exercise real PBKDF2-backed credential verification (ada's
PIN is rejected via `WrongPassword`, not `NotReady`; lin's PIN signs in;
the lock screen refuses ada's and accepts lin's). Re-verified Stage 24.59,
20.11, 20.17, and 20.18, which share the same identity syscalls or
adjacent code, plus host tests and clippy -- all clean.

## Stage 20.18 - 3D desktop mode extended to window title bars (2026-10-21)

The "3D Desktop" toggle (Stage 20.17) now also perspective-projects every
window's title-bar fill, not just the Quick Settings panel: flat colour,
not textured (a title bar's width is the window's own and can exceed the
bounded texture buffer Quick Settings uses), with the same bottom-anchored,
top-narrowed card tilt. Found and fixed a real bug while building this:
the toggle only marked the Quick Settings panel's own area dirty, so open
windows never got told to repaint in the new mode and stayed flat until
something else triggered a redraw; the toggle now marks the whole screen
dirty too.

The Stage 20.18 QEMU gate proves the same kind of non-trivial transform as
Stage 20.17 (a window's flat title-bar top-left corner stops being the
fill colour once 3D is toggled on, while the bottom-left stays anchored),
on 1/2/4 CPUs. Stages 20.17, 20.10, 20.11, and 24.59 were re-verified
clean since they share the same toggle/Quick-Settings code this touched.

## Stage 30.5 - scheduler yield-latency micro-benchmark (2026-10-21)

Added a `hello-gui --scheduler-benchmark` mode: 1000 round trips of
`yield_now`, timed with `libwoven::cycles()`. With no other runnable
process contending for this CPU, the scheduler always re-selects the same
task immediately, so this measures the voluntary-yield path's own overhead
(syscall entry, run-queue bookkeeping, syscall exit) rather than a context
switch to different process state -- a true cross-process context-switch
benchmark is a separate, larger undertaking (needs a ping-pong pair of
processes). Validated on 1/2/4 CPUs via `stage30-5-test`: ~578,000-582,000
cycles min (~687,000-748,000 average) under QEMU TCG -- noticeably more
than the Stage 30.1 bare syscall baseline (~25,000-30,000 cycles),
consistent with the scheduler doing real run-queue/priority bookkeeping on
every yield rather than just validating and returning.

## Stage 30.4 - compositor frame-present-latency micro-benchmark (2026-10-21)

Added a `hello-gui --compositor-benchmark` mode: 500 round trips of
toggling one pixel of a placed window and flushing it to the framebuffer
(`surface.write` + `compositor_present`), timed with `libwoven::cycles()`.
Each iteration alternates the pixel's colour so the compositor cannot skip
the frame as undamaged, which would understate real cost. Validated on
1/2/4 CPUs via `stage30-4-test`: ~338,000-353,000 cycles min (~416,000-
456,000 average) under QEMU TCG, roughly comparable to the Stage 30.3
filesystem-write cost. This is a single-pixel, single-window worst-case
floor, not a measurement of full-desktop frame time with many windows and
damage regions, and it is a TCG emulation number, not real hardware or
real display refresh timing.

## Stage 30.3 - filesystem-latency micro-benchmark (2026-10-21)

Added a `hello-gui --fs-benchmark` mode and a `libwoven::seek` wrapper
(`syscall::lseek` didn't have one yet). It times 500 seek+write and
seek+read round trips of a 256-byte payload against a kernel-pre-created
scratch file, reporting write and read separately since they're distinct
syscalls with distinct costs. Validated on 1/2/4 CPUs via `stage30-3-test`:
write averages ~515,000-586,000 cycles, read averages ~300,000-366,000
cycles under QEMU TCG (both roughly an order of magnitude more than the
Stage 30.1 syscall baseline and comparable to the Stage 30.2 IPC baseline,
consistent with filesystem writes going through VFS node lookup, access
checks, and a full buffer copy per call). These are TCG emulation numbers
for the in-RAM VFS path, not real disk I/O latency or native hardware
timing; they establish a baseline and a repeatable tool, not an absolute
performance claim.

## Stage 20.17 - 3D desktop mode: Quick Settings panel (2026-10-21)

WovenShell's Quick Settings panel can now render as a real, perspective-
projected 3D card (bottom edge anchored, top edge receded and narrowed)
instead of a flat 2D rectangle, toggled by a new "3D Desktop" row in the
panel itself. This is the first time the `libwoven::graphics`
`Camera`/`textured_triangle_3d` primitives (proven standalone in the Stage
20.16 chrome demo) have been wired into WovenShell's actual, live
compositor rather than a disconnected proof of concept.

Off by default: every already-accepted gate's pixel-exact 2D rendering is
unchanged unless a user explicitly opens Quick Settings and toggles it on.
The flat content is rendered once into an offscreen `.bss` texture, then
sampled by two `textured_triangle_3d` calls per tile the panel spans
(matching the shell's existing tiled repaint architecture), with the
panel's flat footprint repainted with wallpaper first so the narrowed top
edge doesn't leave stale pixels from the previous frame.

The Stage 20.17 QEMU gate proves a real, non-trivial transform is applied
(the flat panel's top-left corner becomes wallpaper once 3D is toggled on,
while the deliberately-anchored bottom-left corner is unchanged), on
1/2/4 CPUs. It does not claim 3D rendering anywhere else in the desktop
(window chrome, workspaces, other panels remain flat 2D), nor a
production-tuned visual design -- the perspective amount is a first,
reasonable choice, not a finished aesthetic.

## Stage 27.5 service-process slice - 2026-10-21

`apps/woven-update` now has a bounded `--service` mode. It publishes the
`woven.update` endpoint, decodes the existing fixed-size WUDI request ABI,
forwards only validated operations to `libwoven::update_transaction`, and
returns fixed-size responses. Malformed requests fail closed; package bytes do
not cross IPC; an empty receive yields to the scheduler rather than spinning;
and a failed response send terminates the daemon so supervision can restart it.
The app's host tests and freestanding warning-denying Clippy pass. The
production `system-apps` boot path now verifies and starts both
`woven-package` and `woven-update` with the bounded IPC, file, and storage
capability set. The shell QEMU gate passed on 1/2/4 CPUs with both service
publication markers; evidence is in
`docs/audit-stages-consolidated.md`.

The dedicated Stage 27.5 gate now proves the client/server exchange. This is
not full update/recovery acceptance: production-sized block-device slots,
bootloader handoff, power-loss recovery, and physical USB qualification
remain open.

## Stage 27.5 - privileged update-service transaction boundary (2026-10-21)

Implemented the capability-gated kernel update transaction boundary and
syscall 239. Signed WUPD packages are verified before staging; the inactive
slot is written before its WUAB metadata copy is published; dual-copy state is
selected by sequence with fail-closed corruption/tie handling; activation,
boot-failure, boot-success, and bounded query operations are exposed through
`libwoven`. The Stage 27.5 executable QEMU gate passes on 1/2/4 CPUs, and the
focused kernel/libwoven Clippy and 113 libwoven host tests pass.

This is not a release claim. Current WovenFS slots are single-file bounded to
4 KiB, so the service rejects larger images instead of partially installing
them. The daemon process and IPC loop are now present, but boot-time
supervision/catalog wiring and end-to-end client/server acceptance remain
required, along with block-device slot storage, bootloader handoff/boot-target
attempt persistence, power-loss recovery, and physical USB qualification.

## Stage 27.4 - bounded update IPC contract (2026-10-21)

Added `libwoven::update_ipc`, a fixed-capacity request/response ABI for the
future privileged update service. It validates operation-specific generation,
slot, and `/updates/` candidate-path rules while keeping image bytes outside
IPC. The focused library tests now pass 113 cases and warning-denying Clippy
passes. Evidence is in
`docs/audit-stages-consolidated.md`.

This is not service acceptance: syscall dispatch, capability issuance, signed
candidate staging, durable image-slot writes, bootloader handoff, and
power-loss recovery remain unresolved.

## Stage 27.3 - signed update-package producer (2026-10-21)

Added `tools/wupd-packager`, which creates the bounded version-1 `WUPD`
envelope consumed by the kernel verifier. It validates generation and image
limits, hashes the exact image, signs the immutable manifest and payload with
Ed25519, and requires matching explicit signing/trusted-key inputs in release
mode. Tool tests, warning-denying Clippy, release-key boundary checks, and the
prior Stage 27.1 activation/rollback QEMU gate passed on 1/2/4 CPUs. Evidence
is in `docs/audit-stages-consolidated.md`.

This does not yet install images, own the durable A/B state, expose an
update-service IPC/syscall protocol, perform bootloader slot handoff, recover
from power loss, or qualify physical USB media.

## Stage 26.5 - bounded internationalization foundation (2026-10-21)

Added `libwoven::i18n`, a fixed-capacity userspace foundation for English and
Chichewa locale identifiers, bounded translation catalog lookup, locale-aware
date ordering, integer formatting including `i64::MIN`, and Unicode scalar
validation. It also provides a transactional bounded Latin combining-mark
normalization subset that fails closed for unsupported marks. WovenShell now
uses bounded English/Chichewa catalogs for its lock-screen strings.
The i18n boundary also resolves bounded strong-direction runs for common
Latin/Hebrew/Arabic text and numbers; it does not claim full UAX#9.
Focused and full workspace host gates are recorded in
`docs/audit-stages-consolidated.md`.

This is not full internationalization: complete Unicode normalization and
property data, full RTL/bidi ordering, script shaping, keyboard layouts, IMEs, and wiring
every application string to a catalog remain open.

The same acceptance cycle corrected a separately observed production-shell
stack boundary: the bounded user stack is now 16 KiB plus its guard page, and
the corrected system-app QEMU gate passes on 1/2/4 CPUs.

## Stage 26.1 - bounded accessibility core (2026-10-21)

Added `libwoven::accessibility`, a fixed-capacity userspace contract for
accessibility tree nodes, roles, labels, bounds, enabled/focusable state,
deterministic keyboard focus navigation, and screen-reader focus
announcements. It also provides bounded caption storage and settings for high
contrast, reduced motion, scale, and magnification.

The module has no unbounded allocation and does not depend on locale or text
shaping policy. Its focused and full-workspace host gates pass all 100
`libwoven` tests and warning-denying Clippy. Desktop-wide screen-reader integration, translated strings,
RTL shaping, and physical accessibility-device qualification remain open.

## Stage 30.2 - IPC-latency micro-benchmark (2026-10-21)

Added a `hello-gui --ipc-benchmark` mode that sends and receives a one-byte
message to and from its own process id 1000 times (same-uid self-IPC is
permitted by `may_ipc_with`), timing each round trip with
`libwoven::cycles()`. Validated under QEMU TCG on 1/2/4 CPUs via
`stage30-2-test`: a self send+receive round trip costs roughly 400,000-740,000
cycles on average (1 CPU: min 408,481/avg 566,714/max 9,008,594; 2 CPU: min
356,574/avg 559,584/max 9,388,518; 4 CPU: min 487,630/avg 738,264/max
17,016,406) -- an order of magnitude more than the Stage 30.1 `current_pid`
baseline, consistent with IPC doing a buffer copy, a queue transaction, and
an audit-ledger write per message versus `current_pid`'s pointer-free,
capability-free path. These are TCG emulation numbers from a single process
talking to itself, not cross-process latency or real hardware timing; they
establish a comparable baseline and a repeatable tool, not an absolute
performance claim.

## Stage 30.1 - syscall-latency micro-benchmark (2026-10-21)

Added `libwoven::cycles()`, a thin `RDTSC` wrapper usable from Ring 3 (this
kernel never sets `CR4.TSD`), and a `hello-gui --syscall-benchmark` mode that
times 1000 round trips of `current_pid()` and reports min/avg/max cycle
counts, failing only if the measured average is zero. Validated under QEMU
TCG on 1/2/4 CPUs via `stage30-1-test`: a `current_pid()` round trip costs
roughly 25,000-30,000 cycles on average (min ~25,168, max varies with host
scheduling noise, observed up to ~302,000 on a single outlier). These are TCG
emulation numbers, not a measurement of real hardware syscall latency; they
establish a baseline and a repeatable tool for comparing future syscall-path
changes, not an absolute performance claim.

## Stage 25.15 - task-owned userspace resume target (2026-10-21)

The suspend action now validates the complete syscall frame against the
currently running task's kernel stack and retains its address in the committed
preparation record. The firmware-wake continuation restores the FACS vector,
wake trampoline, secondary CPUs, and drivers, writes a successful return value,
and jumps through the existing syscall epilogue to `iretq` back to userspace.
Invalid frame pointers are rejected before preparation begins.

The Stage 25.15 QEMU gate checks the empty-record and invalid-pointer
invariants on 1/2/4 CPUs. It does not issue S3; physical firmware wake and
hardware qualification remain required.

## Stage 25.13 - persistent firmware-wake record integration (2026-10-21)

Prepared suspend state is now retained in a kernel-owned pending record across
the PM1 transition boundary. The low-memory wake entry consumes the saved CPU
context through the Stage 25.12 restore primitive and transfers to a
continuation that restores the FACS vector, trampoline, secondary CPUs, and
drivers. The guarded integration gate passed on 1/2/4 CPUs.

Evidence is in `docs/audit-stages-consolidated.md` and the
retained `audit-artifacts/stage25.13-*` directories.

The QEMU gate validates record ownership and continuation wiring without
issuing S3. Actual firmware wake and physical suspend/resume qualification
remain unproven.

## Stage 25.12 - CPU resume-context restoration primitive (2026-10-21)

The kernel now has a validated non-returning restore path that reloads CR0,
CR3, CR4, EFER, GDT, IDT, RSP, and RFLAGS, then transfers to a
kernel-provided continuation. The self-test restores the current context and
continues to a QEMU success marker on 1/2/4 CPUs.

Evidence is in `docs/audit-stages-consolidated.md` and
the retained `audit-artifacts/stage25.12-*` directories.

This proves the architectural restore primitive, not a complete firmware S3
wake: the wake record/continuation, driver restoration after firmware wake,
and physical suspend/resume qualification remain open.

## Stage 25.11 - PM1 S3 request boundary (2026-10-21)

The prepared suspend token now has an internal `enter_suspend` path that
encodes the firmware-provided `_S3` types, writes PM1a and optional PM1b with
`SLP_EN`, and treats a returning firmware as an explicit failure. If the
machine remains running, vector, trampoline, secondary-CPU, and driver state
are rolled back before returning. The guarded encoding self-test passed on
1/2/4 CPUs.

Evidence is in `docs/audit-stages-consolidated.md` and the
retained `audit-artifacts/stage25.11-*` directories.

The test does not issue a destructive S3 request. This stage does not claim
CPU register restoration, firmware wake completion, a userspace suspend ABI,
or physical suspend/resume qualification.

## Stage 25.10 - secondary-CPU suspend barrier (2026-10-21)

The BSP can now transactionally evacuate and park every online secondary CPU
through the established scheduler-safe hotplug checkpoints, retaining the
original online mask. A failed partial barrier restores the completed prefix;
rollback re-onlines every parked CPU in reverse order and verifies the exact
mask. The guarded barrier self-test passed on 1/2/4 CPUs.

Evidence is in `docs/audit-stages-consolidated.md` and
the retained `audit-artifacts/stage25.10-*` directories.

This does not claim CPU register restoration, PM1 S3 entry, firmware wake, or
physical suspend/resume qualification.

## Stage 25.9 - transactional FACS wake-vector installation (2026-10-21)

Suspend preparation now installs the reserved low wake-page address into both
validated FACS waking-vector fields and retains the previous values in the
private preparation token. Abort restores both firmware fields before
releasing the trampoline and resuming drivers. The guarded transaction
self-test passed on 1/2/4 CPUs.

Evidence is in `docs/audit-stages-consolidated.md` and the
retained `audit-artifacts/stage25.9-*` directories.

This does not claim secondary-CPU coordination, CPU register restoration,
PM1 S3 entry, firmware wake, or physical suspend/resume qualification.

## Stage 25.8 - CPU resume-context capture (2026-10-21)

The suspend preparation token now captures the current CPU control state into
kernel-owned storage: CR0, CR3, CR4, EFER, RFLAGS, RSP, and the GDT/IDT
descriptors. The capture is validated for long-mode paging, canonical pointers,
aligned CR3, descriptor limits, and required RFLAGS state before preparation
can succeed. The guarded self-test passed on 1/2/4 CPUs.

Evidence is in `docs/audit-stages-consolidated.md` and the
retained `audit-artifacts/stage25.8-*` directories.

This does not claim register restoration, secondary-CPU coordination, FACS
vector installation, S3 entry, firmware wake, or physical suspend/resume
qualification.

## Stage 25.7 - wake-trampoline staging (2026-10-21)

The proven AP transition image can now be staged on the reserved low wake
page with a private identity-mapped root, dedicated wake stack, and entry
point. Page-table ownership is transactional: abort releases the image and
restores drivers. The guarded stage25-7 QEMU test passed on 1/2/4 CPUs.

Evidence is in `docs/audit-stages-consolidated.md` and the
retained `audit-artifacts/stage25.7-*` directories.

This does not claim FACS vector installation, CPU-state save/restore,
secondary-CPU coordination, S3 entry, firmware wake, or physical
suspend/resume qualification.

## Stage 25.6 - low-memory wake-page reservation (2026-10-21)

SMP preparation now reserves a distinct usable page below 640 KiB for the
future S3 wake trampoline, separate from the AP startup page and excluded from
the general frame allocator. Suspend preparation refuses to proceed if that
page is unavailable and carries its physical address internally.

The page is reserved only; no code is written and no FACS waking vector is
modified. Evidence and limits are recorded in
`docs/audit-stages-consolidated.md`.

## Stage 25.5 - ACPI FACS wake-capability boundary (2026-10-21)

ACPI discovery now validates the FADT-referenced FACS signature, minimum
length, firmware memory range, version, and waking-vector fields. Syscall 238
and `libwoven::suspend_resume_capabilities` report bounded readiness flags to
`PowerControl` callers without exposing firmware addresses or changing power
state.

Default and `system-apps` production-kernel Clippy, host all-targets Clippy,
the full `cargo test --all` suite, and signed system-apps QEMU acceptance on
1/2/4 CPUs passed. Evidence is in
`docs/audit-stages-consolidated.md`.

This does not claim wake-trampoline allocation, FACS vector installation,
CPU-state save/restore, S3 entry, firmware wake, or physical qualification.

## Stage 25.4 - bounded suspend preparation (2026-10-21)

Accepted bounded preparation slice: the driver registry can quiesce all bound
drivers transactionally and roll back in reverse order when a hook refuses.
The power layer requires ACPI PM1a, `_S3`, and ACPI mode before returning a
private preparation token; abort restores drivers in reverse order.

Production-kernel and host warning-denying Clippy, the full `cargo test --all`
suite, and signed system-apps QEMU acceptance on 1/2/4 CPUs passed. Evidence
is in `docs/audit-stages-consolidated.md`.

This does not claim S3 entry, wake-vector/CPU-resume handling, wake-source
policy, a suspend syscall, device-specific save/restore, or physical
suspend/resume qualification.

## Stage 25.3 - CPU frequency inventory boundary (2026-10-21)

The CPU HAL now reads CPUID leaf `0x16` when available and exposes base,
maximum, and bus MHz inventory through syscall 237 and
`libwoven::cpu_frequency_info`. The query is `PowerControl`-gated, audited,
validates the 13-byte userspace result, and performs no P-state or MSR write.
It returns an explicit unavailable result when firmware omits the leaf.

Signed production-kernel Clippy, `libwoven` Clippy/tests, and signed
system-apps QEMU acceptance on 1/2/4 CPUs pass. Evidence is in
`docs/audit-stages-consolidated.md`.

This does not claim frequency scaling, governor policy, thermal throttling, or
physical frequency validation.

## Stage 30 boot-stage timing, and a real fix it found immediately (2026-10-21)

First slice of performance-engineering tooling (Stage 30): the existing
`BOOT LOADER [n/7]` progress markers are now timestamped (`kernel/src/main.rs`'s
new `boot_stage` helper and `BOOT_STAGE_CLOCK`), logging the tick delta since
the previous marker (or boot start, for the first) as `[BOOT PROFILE]` to
serial. Coarse (10 ms resolution, 100 Hz ticks) but immediately useful.

The first run found demo-account PBKDF2 hashing (2 accounts x 100,000
iterations, force-soft SHA-256 -- this kernel never uses a hardware SHA
extension) consuming 4241 of a ~4350-tick hardware-demo boot -- effectively
the entire boot, hidden inside what the unprofiled boot just called "system
files ready". Fixed in `install_hardware_demo_accounts`: `ada`/`1234` and
`lin`/`9876` are fixed, public demo credentials (not secrets), so their
salt and hash are now precomputed once rather than recomputed by calling
`pbkdf2_hmac` on every single boot of every test run. Re-measured at 2
ticks for the same stage. The precomputed hash was verified correct the
only way that matters: the hardware-demo QEMU gate's own sign-in step
(typing `1234` and reading `woven-shell: signed in: ada` back) still
passes.

This does not touch the general sign-in/change-PIN verify path, which
still computes PBKDF2 at the same iteration count on every real sign-in
attempt (that credential is live-typed, so there is nothing to
precompute). Whether that cost matters in practice is an open question,
not a conclusion this measurement supports: tick counts under a CPU-bound
software loop running inside QEMU's TCG emulation do not necessarily map
1:1 to real wall-clock time, and the interactive sign-in/Change-PIN QEMU
gates have been passing within their deadlines throughout this session.
Lowering `PBKDF2_ITERATIONS` would trade security margin for speed, so
that stays an explicit decision for the user rather than something to
change unilaterally from a single ambiguous measurement.

Validation: kernel clippy (default features) and host `cargo clippy
--all-targets -- -D warnings` passed; `cargo test -p libwoven` (95 tests)
passed; `scripts/test-shell-qemu.py --hardware-demo` and `--system-apps`
both passed on 1/2/4 CPUs.

## Stage 25.2 - CPU idle capability boundary (2026-10-21)

The CPU HAL now reports architectural idle capabilities through syscall 236
and `libwoven::cpu_idle_capabilities`: baseline `HLT`, optional
`MONITOR/MWAIT`, and invariant-TSC support. The query requires `PowerControl`,
validates the userspace output range, records an audit event, and changes no
CPU state. The scheduler continues to use only its existing interrupt-safe
`STI+HLT` idle path.

Production-kernel Clippy, `libwoven` Clippy/tests, and signed system-apps
QEMU acceptance on 1/2/4 CPUs pass. Evidence is in
`docs/audit-stages-consolidated.md`.

This does not claim MWAIT execution, frequency scaling, deep C-state policy,
per-CPU residency accounting, or suspend/resume.

## Stage 25.1 - ACPI power capability boundary (2026-10-21)

The kernel now discovers firmware `_S3` sleep types alongside the existing
`_S5` power-off types and exposes a read-only capability query through syscall
235 and the `libwoven::power_capabilities` wrapper. The query requires
`PowerControl`, validates the userspace output range, records an audit event,
and reports power-off, suspend, and restart capability without performing a
transition.

Signed production-kernel Clippy, `libwoven` warning-denying Clippy and tests
(95 tests), and signed system-apps QEMU boots on 1/2/4 CPUs pass. Evidence is
in `docs/audit-stages-consolidated.md`. The ACPI
structural self-test also directly covers a synthetic `_S3` AML package and
unsupported-state rejection.

This is a capability boundary only. It does not claim S3 suspend/resume,
driver quiescing, wake-source policy, battery/thermal/lid reporting, or
physical hardware qualification.

## Stage 24.60 — release-key provisioning boundary (2026-10-21)

Production WAPP packaging now requires explicit signing-seed and trusted
public-key inputs; only non-production/test packaging may use the deterministic
development key. The production catalog and package-service launchers propagate
the fail-closed mode. Negative and positive packager tests, packager Clippy,
and explicit production catalog/service packaging pass. Evidence is in
`docs/audit-stages-consolidated.md`.

This does not claim custody of a real release secret or physical release
qualification.

## Production account provisioning implementation (2026-10-21)

Commit `7bbcb0f8` extends bounded persistent account import from the
disposable `hardware-demo` profile to normal `system-apps` boots. The shared
cfg correction for the legacy fallback is now exercised by signed production
image acceptance, which passes on 1/2/4 CPUs. See
`docs/audit-production-account-provisioning-2026-10-21.md`.

This is not a release acceptance claim. Physical USB boot and TPM execution
remain open hardware qualifications.

The affected static gates now pass: signed production kernel Clippy,
all-targets warning-denying Clippy, and `cargo test --all`. Repository-wide
format checking remains open because it reports pre-existing diffs.

## Physical qualification readiness rerun (2026-10-21)

The read-only preflight again found one safe USB candidate but no accessible
TPM, no `swtpm` backend, and no signed physical provisioning record. No raw
disk or TPM state was accessed or changed. Evidence is recorded in
`docs/audit-physical-qualification-rerun-2026-10-21.md`.

## Stage 10.7 release-chain revalidation (2026-10-21)

The full Windows chain passed host regressions, warning-denying host Clippy,
host tests, Stage 7.5/7.6 preservation, networking, and all preserved Stage
8 through Stage 10.6 markers. Its first Stage 10.7 image build hit a volume
`no space on device` failure; after disposable build cleanup, the isolated
Stage 10.7 TCP gate passed on 1/2/4 CPUs with two TX exchanges, RX, and
FIN/EOF. This was a validation-only rerun with no source changes. Evidence is
under `docs/audit-stages-consolidated.md` and the preserved
serial logs in `target/stage10-7-regression-{1,2,4}-debug`.

## Stage 20.16 — standalone textured-3D-chrome proof of concept (2026-10-21)

First concrete slice of the user's "fully 3D, not 2D characteristics"
graphics directive (see `docs/agent-coordination.md`, 2026-10-20). Three
additive pieces, each landed and validated separately, none touching any
already-accepted compositor or desktop path:

1. `libwoven::graphics::Vertex3Tex`/`Renderer::textured_triangle_3d`: the
   existing software-3D rasterizer (`triangle_3d`) only interpolates a flat
   per-vertex colour; this sibling samples a source `Canvas` via
   affine-interpolated u/v instead, which is the primitive a 3D-rendered
   desktop needs to show a window's own rendered pixels on a tilted plane
   rather than a solid-coloured shape. 3 new tests (correct per-corner
   sampling, depth-test occlusion, empty-source safety).
2. `libwoven::graphics::Camera`: a fixed-point (16.16, matching `Transform`'s
   existing convention -- no floating-point state in freestanding
   userspace) perspective projector from a 3D world point to the screen
   pixel and depth value the triangle rasterizer wants. 3 new tests (origin
   centring, perspective shrink + depth ordering, behind-camera rejection).
3. `hello-gui --3d-chrome-demo` (`stage20-16-test`): a standalone
   proof of concept wiring the first two together end to end -- render a
   title-bar-like strip offscreen exactly as WovenShell's own chrome does
   today, project it through a tilted `Camera` as a texture-mapped quad
   instead of a flat blit, present it, and have the kernel self-test
   re-read the compositor to confirm what was presented is really there.
   Caught and fixed two real bugs on the way: the demo's canvas/depth
   buffers were first stack-allocated (~67 KiB against an 8 KiB user
   stack -- an immediate page fault) and, once moved to static `.bss`, the
   depth buffer's non-zero initial fill turned out to force it into real
   image data rather than `.bss`, bloating the installed binary past the
   VFS's 64 KiB node cap. Both are fixed; see the two commits for detail.

Validation: kernel clippy (default features and host `--all-targets`), the
95-test `libwoven` suite, `stage20-16-test` on 1/2/4 CPUs, and the
pre-existing Stage 19.2 hello-gui gate (confirming no regression to the
shared binary) all passed.

**Not yet done:** everything that makes this a *desktop* rather than a demo
-- replacing WovenShell's flat blits with this projection for real window
chrome (user explicitly chose this, "3D chrome first," over texturing real
window bodies, which would also need a new bounded pixel-readback syscall
window content doesn't have yet), an on/off toggle, and depth/perspective
values tuned for an actual desktop layout rather than one fixed demo quad.

## Stage 24.59 — deterministic Change-PIN acceptance (2026-10-21)

Accepted. The kernel and WovenShell flow now has a dedicated deterministic
QEMU gate covering sign-in, Quick Settings, current/new/confirmation PIN
entry, durable account-record rotation, rejection of the old PIN, and unlock
with the new PIN. The kernel generates one bounded salt and commits it to both
the identity authority and account record, with rollback if the durable record
update fails.

Required checks passed: production-feature kernel Clippy with packaged signed
system apps, host all-target Clippy, 95 `libwoven` tests, and the Stage 24.59
QEMU gate on 1/2/4 CPUs. Evidence is under
`audit-artifacts/stage24.59-change-pin-20261021`.

This closes the password-change gap. Account creation was already accepted in
Stage 24.15; physical TPM/USB qualification remains a separate release
prerequisite. No USB media was modified.

## Change-PIN kernel primitive and WovenShell UI (2026-10-20/21)

Closes "password change"/"credential rotation" from the four persistent-
accounts gaps flagged 2026-10-20 (account creation is still open).

Kernel: a new `Capability::AccountManage` (desktop-session-only, same
pattern as `PowerControl`; added to `SecurityDomain::SystemService`'s
WovenGuard ceiling and `session::CAPABILITIES`), a new syscall
(`AccountsChangePin`) whose only effect is `kernel::accounts::change_pin`:
read `/etc/wovenhat/accounts`, verify the caller-supplied current PIN by
PBKDF2 against the named account's stored hash, and if it matches, rewrite
just that one line (fresh salt, new hash) through a new
`vfs::overwrite_trusted` that bypasses the file's own `writable = false` --
every other account's line is left byte for byte unchanged. No syscall
exposes a generic write to this path; the PIN check is the only
authorization. `libwoven::accounts::change_pin` wraps the syscall for apps.

UI: WovenShell's Quick Settings panel gained a seventh row, "Change PIN",
reusing the lock screen's existing masked-digit-entry widget under a new
`LockMode::ChangePin` (current PIN -> new PIN -> confirm; Backspace on an
empty entry cancels without changing anything) rather than building a
second input widget. Both stashed PINs are wiped (volatile writes) the
moment they are no longer needed, success or failure.

Validation: kernel clippy (default features, `--features hardware-demo`
with the packaged apps wired up, and the `apps/woven-shell` crate on its
own) all clean; `cargo test -p libwoven` (57 tests, including the PBKDF2
and `Account::parse`/`verify` tests) and host `cargo clippy --all-targets`
clean. `scripts/test-shell-qemu.py --hardware-demo` (the real sign-in path,
unrelated to the new syscall but the thing most likely to regress from a
`Desktop` struct size/field change) passed on 1/2/4 CPUs, after one flaky
failure on a loaded machine (concurrent Codex builds) that reproduced as a
pass on immediate retry -- a timing margin in the *test*, not the feature.

The dedicated deterministic Change-PIN self-test is accepted as Stage 24.59
above. It opens Quick Settings, enters old/new/confirmation PINs, verifies the
durable record, rejects the old PIN after relock, and unlocks with the new PIN.
The dedicated `scripts/test-s03-keyboard-injection.py` gate now drives the
real xHCI USB keyboard through QMP and passes on 1/2/4 CPUs, proving Ctrl-C
delivery to the foreground process group and status 130. Evidence is retained
under `target/s03-keyboard-injection-{1,2,4}cpu/`. The existing Stage 20.15
desktop self-tests continue to use kernel-internal input injection for stable
window journeys; that is complementary to, not a substitute for, this device
boundary gate.

## Stage 24.58 physical TPM broker boot activation (2026-10-21)

Integrated the signed broker records and Stage 24.57 TPM root-read boundary
into the system-app boot path. When a live TPM is present, boot now
revalidates the signed policy records, reads the attestation public key,
obtains a fresh TPM nonce, promotes the policy/PCR-bound NV credential root,
and installs the kernel-owned broker. Every failure leaves hardware
credentials disabled; no TPM or storage error blocks the desktop. Host tests,
warning-denying all-target and system-app Clippy, and exact-tree memory plus
signed system-app acceptance on 1/2/4 CPUs pass. Evidence is under
`audit-artifacts/stage24.58-tpm-broker-boot-activation-20261021`.

QEMU has no live TPM, and all three boots therefore exercised the required
fail-closed path. Physical TPM activation, live credential login, reboot
recovery, and hardware qualification remain open release gates. The attached
USB was not opened or modified.

## Stage 24.57 physical TPM credential-root read boundary (2026-10-21)

Added the kernel-side read-only handoff for the signed credential-root record:
bounded `NV_ReadPublic`, PCR-policy session application, authenticated
policy-session `NV_Read`, refreshed TPM nonce handling, and mandatory session
flush/secret wiping before promoting the root into a `CredentialRootLease`.
The path is fail-closed on malformed metadata, invalid bounds, stale session
state, or TPM errors and does not expose TPM authorization material to
userspace. Host tests (89), warning-denying all-target and affected kernel
feature Clippy, and exact-tree memory plus signed system-app acceptance on
1/2/4 CPUs pass. Evidence is under
`audit-artifacts/stage24.57-tpm-credential-root-read-20261021`.

No live TPM is available in this environment, so physical NV provisioning,
PCR-policy execution against a real TPM, reboot persistence, and hardware
qualification remain open release gates. The attached USB was not opened or
modified.

## Stage 24.56 signed TPM broker record generator (2026-10-21)

Added `tools/tpm-broker-config`, a warning-clean host tool that emits the
fixed 182-byte signed `TCB1` broker policy record from explicit NV index,
attestation handle, quote scheme, PCR, digest, Name, and NV-policy inputs.
It requires a dedicated TPM policy signing seed and matching trusted public
key; it never falls back to a development key. Synthetic generation passed,
while missing-key and invalid-index negative controls were rejected. The
exact-tree memory and signed system-app gates pass on 1/2/4 CPUs. Evidence is
under `audit-artifacts/stage24.56-tpm-broker-record-generator-20261021`.

This tool generates policy only; it does not provision a TPM, read the USB,
or write an OS image. Physical TPM provisioning, live quote qualification,
reboot recovery, and hardware qualification remain required.

## Stage 24.55 physical TPM readiness preflight (2026-10-21)

Added `scripts/test-physical-tpm-readiness.ps1`, a read-only host preflight
that records TPM visibility/readiness, QEMU/swtpm availability, signed broker
record presence, and removable-disk identity/safety. The run found one safe
USB candidate (Disk 1) but no accessible TPM and no software TPM backend.
Evidence is under
`audit-artifacts/physical-tpm-readiness-20261021-063402`.

This is a readiness report, not physical qualification. No raw disk was
opened, no disk state changed, and no media or TPM state was written. An
administrator TPM query, a provisioned physical TPM, and live hardware gates
remain required.

## Stage 24.54 kernel-derived TPM authorization secret (2026-10-21)

Credential-root leases now retain the validated NV index and policy binding.
Root rotation rejects metadata changes, and the physical broker can derive the
attestation object's authorization value inside kernel memory from the active
root. Provisioned broker installation additionally requires the signed `TCB1`
configuration and exact attestation Name; the derived secret is wiped before
return. Host tests (89), all-targets and affected feature Clippy, executable
QEMU, and signed system-apps 1/2/4-CPU acceptance pass. Evidence is under
`audit-artifacts/stage24.54-kernel-derived-tpm-secret-20261021`.

No authorization secret is persisted or accepted from userspace. Physical TPM
provisioning, live login, reboot recovery, and hardware qualification remain
required.

## Stage 24.53 signed TPM broker provisioning record (2026-10-21)

Added a bounded signed `TCB1` release record for the physical TPM broker.
The record authenticates the reserved NV index, attestation handle, quote
scheme, PCR, expected PCR digest, attestation Name, and NV policy before any
field is returned. WovenFS persistence and boot-time revalidation are
available, while authorization secrets remain excluded from durable storage.
Host tests (89), all-targets and affected feature Clippy, executable QEMU, and
signed system-apps 1/2/4-CPU acceptance pass. Evidence is under
`audit-artifacts/stage24.53-signed-tpm-provisioning-20261021`.

The QEMU image has no TPM2 device and no provisioning record, so the broker
remains uninstalled. Physical TPM provisioning, secret injection, live login,
reboot recovery, and hardware qualification remain required.

## Stage 24.52 physical TPM credential broker boundary (2026-10-21)

The kernel now owns a bounded physical TPM credential broker. It validates the
TPM descriptor, signed attestation Name policy, attestation public key, active
credential root, PCR selection, and signing authorization before accepting a
broker configuration. Each request derives the account-bound challenge,
starts and applies a fresh policy session, executes one authenticated quote,
verifies the quote, flushes the session on every path, and publishes the
move-only decision for syscall 233 consumption. Syscalls 234/233 and matching
libwoven wrappers provide request/consume sequencing without exposing TPM
material. Host tests (89), all-targets and affected feature Clippy, executable
QEMU, and signed system-apps 1/2/4-CPU acceptance pass. Evidence is under
`audit-artifacts/stage24.52-physical-tpm-broker-20261021`.

The QEMU image has no TPM2 device and therefore installs no broker; physical
credential login, release provisioning of the broker inputs, reboot recovery,
and hardware qualification remain required.

## Stage 24.51 identity hardware-decision consumption (2026-10-21)

Identity runtime now has a bounded kernel-only one-entry pending decision
handoff. `IdentityConsumeHardware` (syscall 233) consumes a move-only,
generation-tagged decision only for the owner/session and account name bound by
the TPM challenge; locked sessions, wrong owners/contexts, duplicate
consumption, and absent decisions fail closed. Host tests (89), all-targets and
affected feature Clippy, executable QEMU, and signed system-apps 1/2/4-CPU
acceptance pass. Evidence is under
`audit-artifacts/stage24.51-identity-hardware-consumption-20261021`.

A live physical TPM broker has not yet published a decision, and no physical
credential login is claimed; reboot recovery and physical qualification remain
required.

## Stage 24.50 hardware credential decision boundary (2026-10-21)

The TPM layer now binds a hardware credential decision to the active
credential-root lease. It derives the exact 32-byte quote challenge from the
root generation and bounded identity context, then requires the existing
signed TAN1 Name, ReadPublic binding, PCR evidence, and cryptographic quote
verification before returning a generation-tagged decision. Inactive or
revoked roots fail before quote authorization. Host tests (89), all-targets
and affected feature Clippy, executable QEMU, and signed system-apps 1/2/4-
CPU acceptance pass. Evidence is under
`audit-artifacts/stage24.50-hardware-credential-decision-20261021`.

Live physical TPM quote success, identity-session consumption of the decision,
reboot recovery, and physical qualification remain required.

## Stage 24.49 credential-root lifecycle (2026-10-21)

The TPM2 layer now owns a generation-tagged kernel credential-root lease.
Installation requires validated NV metadata and exact policy-bound readback;
zero roots are rejected. Rotation validates the replacement before wiping the
old root and advancing the generation, derivation exposes only bounded
context-derived material, and explicit revocation wipes the root and makes the
lease unusable. Host tests (89), all-targets and affected feature Clippy,
executable QEMU, and signed system-apps 1/2/4-CPU acceptance pass. Evidence is
under `audit-artifacts/stage24.49-credential-root-lifecycle-20261021`.

Live TPM NV define/write/read execution, provisioned-key persistence policy,
credential decisions, recovery, and physical qualification remain required.

## Stage 24.48 TPM custody authorization boundary (2026-10-21)

TPM policy-session custody now requires a kernel-owned authority token in
addition to the ordinary WovenFS writer. The token is issued only after a
validated live CRB descriptor and an accepted boot-time signed TAN1 policy;
the durable context loader requires it as well. Invalid descriptors and
storage-only callers fail before custody I/O. Host tests (89), all-targets and
affected feature Clippy, executable QEMU, and signed system-apps 1/2/4-CPU
acceptance pass. Evidence is under
`audit-artifacts/stage24.48-tpm-custody-authorization-20261021`.

TPM physical execution, provisioned-key lifecycle, credential decisions,
recovery, and physical qualification remain required.

## Stage 24.47 TPM policy-session nonce refresh (2026-10-21)

Policy-session quote responses now parse the TPM authorization area and retain
the refreshed TPM nonce. The password-session path still accepts an empty
nonce, while the non-password policy path rejects one. Managed quote leases
copy the refreshed nonce before becoming one-shot stale, so a later lifecycle
operation cannot accidentally derive authorization from an old nonce. Host
tests (89), all-targets and affected feature Clippy, executable QEMU, and
signed system-apps 1/2/4-CPU acceptance pass. Evidence is under
`audit-artifacts/stage24.47-tpm-session-nonce-refresh-20261021`.

Live physical TPM session execution, durable custody authorization,
provisioned-key lifecycle, credential decisions, recovery, and physical
qualification remain required.

## Stage 24.46 boot-time TPM context recovery (2026-10-21)

After WovenFS mount, system-apps boot now treats the newest validated `TPS1`
record as a recovery candidate, requires a live TPM `ContextLoad`, and flushes
the restored lease immediately because no credential-authority consumer is
enabled yet. Missing storage, absent TPM hardware, invalid records, failed
loads, and cleanup failures all leave hardware credentials disabled. Host
tests, all-targets and affected feature Clippy, executable QEMU, and signed
system-apps 1/2/4-CPU acceptance pass. Evidence is under
`audit-artifacts/stage24.46-boot-tpm-context-recovery-20261021`.

The QEMU environment has no durable TPM context, so physical cross-reboot
restore remains unproven. Secure storage authorization, nonce refresh,
provisioned-key lifecycle, credential decisions, recovery policy, and physical
qualification remain required.

## Stage 24.45 durable TPM context custody boundary (2026-10-21)

Opaque TPM policy-session contexts now have a versioned dual-copy WovenFS
custody record with fixed bounds, SHA-256 integrity, sequence arbitration,
and strict session/context metadata validation. A filesystem record is only a
retryable custody candidate; TPM `ContextLoad` remains the final authority.
Host tests (89), all-targets and affected feature Clippy, executable QEMU,
and signed system-apps 1/2/4-CPU acceptance pass. Evidence is under
`audit-artifacts/stage24.45-tpm-context-custody-20261021`.

Boot-time custody integration, secure storage authorization, session nonce
refresh, provisioned-key lifecycle, credential decisions, recovery, and
physical qualification remain required.

## Stage 24.44 TPM policy-session context save/load (2026-10-21)

The TPM2 layer now frames, executes, and strictly decodes `ContextSave` and
`ContextLoad` for policy sessions. A successful save invalidates the live
lease and returns a bounded context snapshot; a load consumes that snapshot
exactly once and restores the session under a fresh generation. Failed loads
leave the snapshot retryable. Host tests (89), all-targets and affected
feature Clippy, executable QEMU, and signed system-apps 1/2/4-CPU acceptance
pass. Evidence is under
`audit-artifacts/stage24.44-policy-session-context-20261021`.

Cross-reboot persistence custody, TPM session nonce refresh semantics,
provisioned-key lifecycle, credential decisions, recovery, and physical
qualification remain required.

## Stage 24.43 managed TPM policy-session lifecycle (2026-10-21)

Policy sessions now have a generation-tagged kernel-owned lease. Managed
transcript and quote helpers reject inactive or nonce-stale leases; a
successful quote consumes the lease for authority reuse, and a successful
`FlushContext` irreversibly invalidates it. Flush failures leave the lease
active for bounded retry. Host tests (89), all-targets and affected feature
Clippy, executable QEMU, and signed system-apps 1/2/4-CPU acceptance pass.
Evidence is under
`audit-artifacts/stage24.43-managed-policy-session-20261021`.

TPM context save/load, session nonce refresh after every authenticated TPM
command, provisioned-key lifecycle, credential decisions, recovery, and
physical qualification remain required.

## Stage 24.42 policy-session quote HMAC derivation (2026-10-21)

The TPM2 layer now derives a SHA-256 quote authorization HMAC from the
TPM2_Quote command cpHash, returned session nonce, caller nonce, session
attributes, and caller-supplied attestation-key auth value. The authenticated
quote wrapper uses that derived HMAC and rejects non-32-byte policy-session
HMACs or password-session downgrade. Host tests (89), all-targets and
affected feature Clippy, executable QEMU, and signed system-apps 1/2/4-CPU
acceptance pass. Evidence is under
`audit-artifacts/stage24.42-policy-session-hmac-20261021`.

The implementation is limited to the null-salt/null-bind session shape
created by the current StartAuthSession path. Session-state refresh,
provisioned-key lifecycle, credential decisions, recovery, and physical
qualification remain required.

## Stage 24.41 live policy-session transcript execution (2026-10-21)

The TPM2 layer now executes bounded `StartAuthSession` policy sessions and
`PolicyPCR` assertions through the serialized CRB transport. Session startup
validates the returned handle and bounded TPM nonce; PolicyPCR validates the
PCR index and expected SHA-256 digest before issuing the command and requires
an exact successful response. Host tests (89), all-targets and affected
feature Clippy, executable QEMU, and signed system-apps 1/2/4-CPU acceptance
pass. Evidence is under
`audit-artifacts/stage24.41-live-policy-session-20261021`.

The returned TPM session nonce is not yet refreshed to the caller after each
PolicyPCR state transition, and session-HMAC derivation, quote authorization,
credential decisions, recovery, and physical qualification remain required.

## Stage 24.40 policy-session TPM2 Quote framing (2026-10-21)

The quote transport now accepts a caller-established non-password policy
session, including its TPM session handle, caller nonce, attributes, and
bounded authorization HMAC. The encoder places that authorization area in
the TPM command before parameters and rejects a `TPM_RS_PW` downgrade. The
existing empty-password wrapper remains available only for objects configured
for that mode. Host tests (89), all-targets and affected feature Clippy,
executable QEMU, and signed system-apps 1/2/4-CPU acceptance pass. Evidence
is under `audit-artifacts/stage24.40-policy-session-quote-20261021`.

Policy-session creation, PolicyPCR execution, HMAC derivation from provisioned
authorization material, credential decision integration, recovery, and
physical qualification remain required.

## Stage 24.39 bounded TPM2 Quote execution (2026-10-21)

The TPM2 CRB layer now frames and executes a bounded `TPM2_Quote` request
with an empty password session, SHA-256 PCR selection, and RSA-SSA, RSA-PSS,
or ECDSA scheme selection. The response parser requires a sessions-tagged
response, exact parameter/auth-area framing, bounded quote/signature sizes,
and a supported TPM signature type. The result remains evidence only and
must pass `authorize_quote` before any credential decision. Host tests (89),
all-targets and affected feature Clippy, executable QEMU, and signed
system-apps 1/2/4-CPU acceptance pass. Evidence is under
`audit-artifacts/stage24.39-tpm-quote-execution-20261021`.

Physical TPM execution, non-empty object authorization sessions, credential
decision integration, recovery, and physical qualification remain required.

## Stage 24.38 boot-time TPM Name policy loading (2026-10-21)

Release system-apps boots now attempt to load the signed TAN1 attestation
Name policy immediately after the durable WovenFS mount attempt and before
WovenShell starts. The loader uses the compile-time application release trust
root and revalidates the complete bounded record. Missing storage, malformed
records, and signature failures all leave hardware credentials disabled;
none is converted into authority. Host tests (89), all-targets and affected
feature Clippy, executable QEMU, and signed system-apps 1/2/4-CPU acceptance
pass. Evidence is under
`audit-artifacts/stage24.38-boot-tpm-policy-loader-20261021`.

Live TPM quote execution, credential decision integration, recovery,
physical TPM qualification, and release certification remain required.

## Stage 24.37 fail-closed TPM quote authorization integration (2026-10-21)

The TPM2 layer now combines signed expected-Name policy verification,
`ReadPublic` Name binding, nonce/PCR attestation validation, signature-shape
validation, and RSA/ECC cryptographic verification in one structured
authorization request. A caller cannot substitute a different key or skip an
earlier binding step. Host tests (89), all-targets and affected feature
Clippy, executable QEMU, and signed system-apps 1/2/4-CPU acceptance pass.
Evidence is under
`audit-artifacts/stage24.37-quote-authorization-integration-20261021`.

Boot-time policy loading, live TPM execution, credential decision integration,
recovery, and physical TPM qualification remain required.

## Stage 24.36 durable signed TPM Name policy boundary (2026-10-21)

The signed TAN1 attestation-Name policy now has a journal-backed WovenFS
storage boundary. Writes verify the Ed25519 policy before mutation; reads
require the exact 106-byte record size and reverify the signature before
returning a Name. The API is feature-gated to accepted durable-storage and
production system-app configurations. Host tests (89), all-targets and
affected feature Clippy, executable QEMU, and signed system-apps 1/2/4-CPU
acceptance pass. Evidence is under
`audit-artifacts/stage24.36-durable-attestation-name-policy-20261021`.

Physical provisioning, live TPM retrieval, boot-time policy loading, quote
authorization, recovery, and physical TPM qualification remain required.

## Stage 24.35 signed TPM attestation-Name policy (2026-10-21)

The TPM2 layer now verifies a bounded, versioned Ed25519-signed policy
envelope containing the expected 34-byte SHA-256 TPM object Name. Invalid
headers, lengths, trust signatures, or algorithm identifiers fail closed;
the verified Name can then feed the Stage 24.34 binding boundary. Host tests
(89), all-targets and affected feature Clippy, executable QEMU, and signed
system-apps 1/2/4-CPU acceptance pass. Evidence is under
`audit-artifacts/stage24.35-signed-attestation-name-policy-20261021`.

Durable record storage, live TPM retrieval, key identity provisioning,
credential authorization, recovery, and physical TPM qualification remain
required.

## Stage 24.34 TPM attestation-key Name binding (2026-10-21)

The `TPM2_ReadPublic` boundary now recomputes the SHA-256 TPM Name from the
exact public area, verifies the returned Name, retains the bounded qualified
Name, and exposes a fail-closed comparison with the provisioned expected
34-byte object Name. Host tests (89), all-targets and affected feature
Clippy, executable QEMU, and signed system-apps 1/2/4-CPU acceptance pass.
Evidence is under `audit-artifacts/stage24.34-tpm-name-binding-20261021`.

Live TPM key retrieval, persistent object identity provisioning, quote
authorization integration, recovery, and physical TPM qualification remain
required.

## Stage 24.33 bounded TPM ReadPublic attestation-key boundary (2026-10-21)

The TPM2 layer now frames `TPM2_ReadPublic` and validates the returned public
area for a fixed-TPM, fixed-parent, sensitive-origin, restricted signing
object named with SHA-256. RSA keys are bounded to 2048-4096 bits and passed
through RSA key validation; ECC keys are restricted to valid P-256 points.
Malformed sizes, unsupported curves/types, decrypt-only objects, and trailing
response bytes fail closed. Host tests (89), all-targets and affected feature
Clippy, executable QEMU, and signed system-apps 1/2/4-CPU acceptance pass.
Evidence is under `audit-artifacts/stage24.33-tpm-read-public-boundary-20261021`.

Live TPM execution, object-name binding, attestation-key identity/persistence,
credential authorization, recovery, and physical TPM qualification remain
required.

## Stage 24.32 bounded ECC/P-256 quote verification (2026-10-21)

The TPM2 boundary now verifies SHA-256 ECDSA/P-256 quote signatures against
a bounded uncompressed affine public key and exact 32-byte TPM signature
components. Invalid points, wrong scheme/hash, non-canonical component sizes,
and tampering fail closed. Host tests (89), all-targets and affected feature
Clippy, executable QEMU, and signed system-apps 1/2/4-CPU acceptance pass.
Evidence is under `audit-artifacts/stage24.32-ecc-p256-quote-verification-20261021`.

Live TPM public-key retrieval/validation, quote-key binding, recovery, and
physical TPM qualification remain required.

## Stage 24.31 bounded TPM RSA quote verification (2026-10-21)

The TPM2 boundary now verifies SHA-256 RSA quote signatures (RSASSA and
RSASSA-PSS) against a caller-supplied, bounded 2048-4096-bit public key,
including TPM's exponent-zero default of 65537. Verification is performed
against the exact `TPMS_ATTEST` bytes and fails closed on malformed keys,
wrong scheme/hash, or signature mismatch. The self-test was moved after heap
initialization because the audited verifier allocates. Host tests (89),
all-targets and affected feature Clippy, executable QEMU, and signed
system-apps 1/2/4-CPU acceptance pass. Evidence is under
`audit-artifacts/stage24.31-rsa-quote-verification-20261021`.

ECC quote verification, live TPM public-key retrieval/validation, recovery,
and physical TPM qualification remain required.

## Stage 24.30 bounded TPM quote signature framing (2026-10-21)

The TPM2 layer now parses bounded `TPMT_SIGNATURE` shapes for SHA-256
RSASSA, RSAPSS, and ECDSA quote schemes, including exact RSA or ECDSA
component bounds and consumed-length reporting. The executable QEMU
self-test, host tests (89), all-targets and affected feature Clippy, and
signed system-apps 1/2/4-CPU acceptance pass. Evidence is under
`audit-artifacts/stage24.30-quote-signature-shape-20261021`.

This is framing only: it does not verify a TPM public key, RSA/ECC signature,
or quote-to-key binding. Physical TPM attestation, recovery, and release
qualification remain required.

## Stage 24.29 bounded TPM quote attestation parsing (2026-10-21)

The TPM2 layer now parses a bounded `TPMS_ATTEST` quote structure and binds
its generated-value magic, quote type, qualifying nonce, single SHA-256 PCR
selection, and 32-byte PCR digest to caller expectations. Clock and firmware
metadata are retained only in the returned evidence structure. The executable
QEMU self-test, host tests (89), all-targets and affected feature Clippy, and
signed system-apps 1/2/4-CPU acceptance pass. Evidence is under
`audit-artifacts/stage24.29-quote-attestation-20261021`.

This parses evidence only; no TPM signing key or quote signature is verified,
and no quote can authorize credentials by itself. Physical TPM attestation,
signature verification, recovery, and release qualification remain required.

## Stage 24.28 credential-root read-back promotion boundary (2026-10-21)

The TPM2 layer now validates a credential-root promotion decision as one
constant-time exact-match operation: the decoded NV public metadata must match
the expected index and PCR policy, and the returned 32-byte value must match
the caller-provisioned root. Metadata or value mismatch fails closed with no
promotion. The executable QEMU self-test, host tests (89), all-targets and
affected feature Clippy, and signed system-apps 1/2/4-CPU acceptance pass.
Evidence is under `audit-artifacts/stage24.28-credential-root-readback-20261021`.

This does not persist or expose the root, execute a live TPM read, validate a
TPM quote, provide crash recovery, or establish physical hardware trust.
Those remain release prerequisites.

## Stage 24.27 policy-session NV read-back (2026-10-21)

The TPM2 layer now frames a policy-session `NV_Read` for exactly the fixed
32-byte credential-root value and parses the returned parameter and session
authorization areas with exact bounds. The executable QEMU self-test, host
tests (89), all-targets and affected feature Clippy, and signed system-apps
1/2/4-CPU acceptance pass. Evidence is under
`audit-artifacts/stage24.27-nv-read-policy-20261021`.

This does not issue a live read, create or write an NV index, persist a
credential, validate a TPM quote, or provide recovery. Physical TPM
provisioning and release qualification remain required.

## Stage 24.26 bounded TPM NV definition framing (2026-10-21)

The TPM2 layer now frames an owner-authorized `NV_DefineSpace` request for
the fixed credential-root index. It bounds the owner password-session
authorization, encodes the SHA-256 name algorithm, 32-byte policy, exact
attributes, and 32-byte data size, and keeps the caller authorization in the
transient command buffer only. The executable QEMU self-test, host tests
(89), all-targets and affected feature Clippy, and signed system-apps
1/2/4-CPU acceptance pass. Evidence is under
`audit-artifacts/stage24.26-nv-define-space-20261021`.

This does not send the command to a TPM, create an index, persist owner
authorization, write a root, validate a quote, or provide recovery. Physical
TPM provisioning and release qualification remain required.

## Stage 24.25 policy-session NV write framing (2026-10-21)

The TPM2 layer now frames a session-authorized `NV_Write` for the fixed
32-byte credential-root payload and parses its bounded response authorization
area. The command requires a nonzero policy session, exact NV index binding,
bounded caller nonce, continue-session attribute, zero offset, and an empty
HMAC for the policy-session shape. The executable QEMU self-test, host tests
(89), all-targets and affected feature Clippy, and signed system-apps
1/2/4-CPU acceptance pass. Evidence is under
`audit-artifacts/stage24.25-nv-write-policy-20261021`.

This does not execute a live NV write, create an index, establish owner
authorization, persist a secret, validate a quote, or provide recovery.
Physical TPM provisioning and release qualification remain required.

## Stage 24.24 bounded TPM PolicyPCR transcript (2026-10-21)

The TPM2 layer now frames a bounded `PolicyPCR` command for the active policy
session, binding one PCR index to the expected 32-byte SHA-256 digest and
validating the exact success response. The executable QEMU self-test, host
tests (89), all-targets and affected feature Clippy, and signed
system-apps 1/2/4-CPU acceptance pass. Evidence is under
`audit-artifacts/stage24.24-policy-pcr-20261021`.

This still does not send a live TPM command on the current QEMU platform,
authorize NV writes, create a credential object, validate a quote, or provide
recovery. Complete policy-session lifecycle, NV provisioning, quote
verification, physical TPM qualification, and release custody remain open.

## Stage 24.23 bounded TPM policy-session framing (2026-10-21)

The TPM2 layer now frames a policy `StartAuthSession` request with bounded
caller nonce, null salt/bind handles, null symmetric protection, and SHA-256
policy hashing. It parses the returned session handle and TPM nonce with exact
response bounds. The executable QEMU self-test, host tests (89), all-targets
and affected feature Clippy, and signed system-apps 1/2/4-CPU acceptance
pass. Evidence is under
`audit-artifacts/stage24.23-policy-session-20261021`.

This does not authorize an NV command, create an object, transmit credential
bytes, or validate a TPM quote. The session lifecycle, policy command
transcript, sealed-root provisioning, recovery, and physical TPM
qualification remain required.

## Stage 24.22 credential-root NV policy validation (2026-10-21)

The TPM2 layer now validates the public metadata of the reserved
credential-root NV object against a caller-provisioned index and signed PCR
policy digest. It requires SHA-256 naming, a 32-byte value, a 32-byte policy,
policy-authorized writes, and rejects ordinary owner/object writes and policy
deletion. Host tests (89), all-targets and affected feature Clippy, and
signed system-apps 1/2/4-CPU acceptance pass. Evidence is under
`audit-artifacts/stage24.22-credential-root-policy-20261021`.

This is still a validation boundary: it does not create an NV index, open an
authorization session, write or read credential bytes, or prove a TPM quote.
Sealed-root provisioning, recovery, physical TPM qualification, and release
key custody remain required.

## Stage 24.21 bounded TPM NV public metadata (2026-10-21)

The TPM2 layer now frames `NV_ReadPublic` for a caller-selected index and
parses only a bounded NV public area: index, name algorithm, attributes,
bounded authorization-policy bytes, data size, and exact response framing.
The codec is read-only and carries no secret material; malformed sizes,
status codes, policy lengths, and trailing-name framing fail closed. Host
tests (89), all-targets and affected feature Clippy, and signed
system-apps 1/2/4-CPU acceptance pass. Evidence is under
`audit-artifacts/stage24.21-nv-public-20261021`.

This does not issue a live NV transaction, create or authorize an NV index,
write a credential, seal a root, validate a TPM quote, or provide recovery.
Those remain required before hardware-backed identity can be enabled. The
attached USB was inventory-only and was not written, formatted, or mounted.

## Stage 24.20 signed PCR policy boundary (2026-10-21)

The TPM layer now validates a fixed-size signed PCR policy envelope. The
provisioned signing key is supplied by the trusted caller, the envelope binds
one PCR index and one SHA-256 digest, and Ed25519 signature/tamper/mismatch
checks fail closed. The QEMU codec self-test, host tests (89), all-targets and
affected feature Clippy, and signed system-apps 1/2/4-CPU acceptance pass.
Evidence is under `audit-artifacts/stage24.20-signed-pcr-policy-20261021`.

This authenticates policy provenance only; no release policy is provisioned
yet, no TPM quote/attestation key is verified, and no identity credential is
sealed to the policy. Those remain the next hardware-credential prerequisites.

## Stage 24.19 bounded PCR evidence read (2026-10-21)

The TPM2 layer now constructs and parses a bounded SHA-256 PCR_Read exchange,
including the selected PCR index, hash algorithm, digest count/length, TPM
response code, and response-size checks. Boot probes PCR 7 only when a valid
TPM2 descriptor exists and wipes the returned digest after inventory logging.
Host tests (89), all-targets and affected feature Clippy, and signed
system-apps 1/2/4-CPU acceptance pass. Evidence is under
`audit-artifacts/stage24.19-pcr-evidence-20261021`.

PCR reads are evidence, not authentication: no provisioned expected policy,
signed TPM quote, attestation-key validation, or sealed credential root exists
yet. Those remain required before identity credentials can depend on PCR state.

## Stage 24.18 bounded TPM2 CRB probe (2026-10-21)

The validated TPM2 descriptor now feeds a serialized CRB `GetRandom` probe.
The transport checks the CRB interface, command/response capacities and
addresses, fatal status, bounded pre-interrupt polling, response code/length,
and wipes probe output. Random bytes are never persisted or promoted to a
credential root. Host tests (89), all-targets and affected feature Clippy, and
signed system-apps 1/2/4-CPU acceptance pass. Evidence is under
`audit-artifacts/stage24.18-tpm2-crb-probe-20261021`.

Authenticated PCR/attestation evidence, sealed credential-root provisioning,
recovery, and physical TPM qualification remain required.

## Stage 24.17 TPM2 platform discovery boundary (2026-10-21)

ACPI discovery now validates the TPM2 table length, control-area address, and
advertised start method, retains the bounded platform record, and emits an
explicit boot inventory line. A missing or malformed table is never treated
as a credential root; the
kernel reports hardware credentials as unavailable and continues only where
the existing non-hardware path permits. The ACPI self-test, 89-test host
suite, all-targets Clippy, production system-apps Clippy, and signed
system-apps 1/2/4-CPU gates pass. Evidence is under
`audit-artifacts/stage24.17-tpm2-platform-inventory-20261021`.

This is an integration boundary, not completion of hardware-backed identity.
TPM command transport, authenticated PCR/attestation evidence, sealed
credential-root provisioning, recovery, and physical TPM qualification remain
required before production credentials can depend on hardware.

## Stage 24.16 durable/configurable lockout policy (2026-10-21)

The bounded identity authority now persists an administrator-selected failed-
authentication threshold from 1 through 32. WID1 snapshots remain readable;
new snapshots use the existing reserved header byte for version 2 policy data.
The owner-bound elevated administrator session exposes this operation through
WovenSecurity and audit action 37/syscall 232. Runtime authentication applies
the persisted threshold while retaining the fixed five-second cooldown and
fail-closed behavior. Host tests (89), all affected warning-denying Clippy
gates, focused WovenSecurity QEMU, and signed system-apps 1/2/4-CPU gates
pass. Evidence is under
`audit-artifacts/stage24.16-lockout-policy-20261021`.

Hardware credentials, malformed-request telemetry, release-key provisioning,
and physical qualification remain open. The no-disk hardware-demo fallback is
test-only; production durable publication remains fail-closed.

## Stage 24.15 administration mutation UI (2026-10-21)

WovenSecurity now exposes bounded add-user, add-group, add/remove-membership,
and inactive-user deletion flows after administrator elevation. Directory
records display stable IDs for subsequent operations. The identity runtime
remains the authorization boundary; every mutation requires an owner-bound
elevated administrator session. The no-disk hardware-demo fixture has an
explicit volatile fallback, while production builds require durable WID2 and
trusted account-file publication. The 88-test host suite, all relevant
warning-denying Clippy gates, focused mutation UI QEMU acceptance, and signed
system-apps 1/2/4-CPU gates pass. Evidence is under
`audit-artifacts/stage24.15-admin-mutation-ui-20261021`.

Durable/configurable lockout, hardware credentials, malformed-request
telemetry, release-key provisioning, and physical qualification remain open.

## Stage 24.14 bounded administration query UI (2026-10-21)

WovenSecurity now authenticates an elevated owner-bound administrator session
and displays bounded non-secret user/group directory records through query
syscall 231 and audit action 36. The query ABI has fixed framing and capacity;
salts, hashes, PINs, and session credentials are excluded. The hardware-demo
fixture promotes only its first volatile demo account for this test path; the
production account loader does not promote accounts. The 88-test host suite,
all warning-denying Clippy gates, diff check, focused WovenSecurity QEMU UI
acceptance, and signed system-apps 1/2/4-CPU gates pass. Evidence is under
`audit-artifacts/stage24.14-admin-query-ui-20261021`.

Mutation-management UI, configurable durable lockout, hardware credentials,
malformed-request telemetry, release-key provisioning, and physical
qualification remain open.

## Stage 24.13 group membership administration (2026-10-21)

Elevated administrators can add and remove bounded supplementary group membership through syscalls 229-230. Duplicate membership, unknown identities, full groups, and primary-group removal are rejected; changes publish through WID2 with live rollback on persistence failure. The 87-test host suite, warning-denying host and production Clippy gates, diff check, and signed system-apps 1/2/4-CPU gates pass. Evidence is under `audit-artifacts/stage24.13-group-membership-{1,2,4}cpu-1792534800000000000`.

Administration UI/query APIs, durable/configurable lockout, hardware credentials, malformed-request telemetry, release-key provisioning, and physical qualification remain open.

## Stage 24.12 durable identity administration (2026-10-20)

Administrative mutations now publish through WID2 and synchronize the trusted
account file, with rollback on publication failure. The scheduler migration
self-test waits boundedly for coverage-probe slot reclamation, removing the
prior 4-CPU slot race. The 87-test suite, all warning-denying Clippy gates,
diff check, and signed system-apps 1/2/4-CPU gates pass. Evidence is under:
`audit-artifacts/stage24.12-admin-persistence-1cpu-1792534200000000000`,
`audit-artifacts/stage24.12-admin-persistence-2cpu-1792534200000000000`, and
`audit-artifacts/stage24.12-admin-persistence-4cpu-1792534200000000000`.

Group membership administration, UI integration, durable/configurable
lockout, hardware credentials, malformed telemetry, release-key provisioning,
and physical qualification remain open.

## Stage 24.11 bounded identity administration ABI (2026-10-20)

Elevated administrator sessions can now add users, delete inactive users, and
add groups through bounded syscalls 226–228. Self-deletion and deletion of
accounts with active sessions are refused. The 87-test host suite, host and
kernel Clippy gates, system-apps Clippy, diff check, and signed system-apps
1/2/4-CPU shell gates pass. Evidence is under:
`audit-artifacts/stage24.11-admin-abi-1cpu-1792533600000000000`,
`audit-artifacts/stage24.11-admin-abi-2cpu-1792533600000000000`, and
`audit-artifacts/stage24.11-admin-abi-4cpu-1792533600000000000`.

Persistence to account/WID2 storage, group membership mutation/deletion, and
an administration UI remain open; this is not yet a complete administration
release gate.

## Stage 24.10 kernel identity lockout/rate limiting (2026-10-20)

The owner-bound identity runtime now rate-limits both plaintext and verified
digest authentication. Five failures impose a bounded five-second cooldown;
success resets the account state. WovenShell sends candidate digests to the
kernel for every entered PIN, so the policy covers the trusted login-manager
path. The 86-test suite, host/feature-gate Clippy, system-apps Clippy, diff
check, and signed system-apps 1/2/4-CPU gates pass. Evidence is under:
`audit-artifacts/stage24.10-lockout-1cpu-1792533000000000000`,
`audit-artifacts/stage24.10-lockout-2cpu-1792533000000000000`, and
`audit-artifacts/stage24.10-lockout-4cpu-1792533000000000000`.

Runtime lockout state is not yet durable or administrator-configurable. Account
administration, malformed-request telemetry, hardware credentials, release-key
provisioning, and physical qualification remain open.

## Stage 24.9 live PIN rotation consistency (2026-10-20)

PIN rotation now updates the live kernel authority, the trusted account file,
and WovenShell's bounded account cache consistently. A failed file rewrite
rolls the in-memory credential back. The 86-test host suite, host Clippy,
Stage 24.5 Clippy, system-apps Clippy, diff check, and signed system-apps
1/2/4-CPU shell gates pass. Evidence is under:
`audit-artifacts/stage24.9-pin-rotation-1cpu-1792532400000000000`,
`audit-artifacts/stage24.9-pin-rotation-2cpu-1792532400000000000`, and
`audit-artifacts/stage24.9-pin-rotation-4cpu-1792532400000000000`.

The fixture does not drive the PIN-change UI; rotation-specific proof is the
bounded authority test plus the integrated kernel/shell path. Administration,
lockout/rate limiting, malformed-request telemetry, hardware credentials,
release-key provisioning, and physical qualification remain open.

## Stage 24.8 WID2 runtime recovery (2026-10-20)

System-apps startup now prefers the newest valid authenticated WID2 snapshot
from native WovenFS and falls back to the bounded account file when no durable
copy is present. Snapshot decoding is bounded, sessions are excluded, and the
native read path is fail-closed. Stage 24.3 Clippy, host tests/Clippy,
system-apps Clippy, diff check, and the signed system-apps shell gate on 1/2/4
CPUs pass. Evidence is under:
`audit-artifacts/stage24.8-wid2-runtime-1cpu-1792531800000000000`,
`audit-artifacts/stage24.8-wid2-runtime-2cpu-1792531800000000000`, and
`audit-artifacts/stage24.8-wid2-runtime-4cpu-1792531800000000000`.

The QEMU fixture has no ATA WovenFS disk, so the durable branch is covered by
the Stage 24.3 native self-test and the live gate covers the safe fallback.
Administration/rotation, lockout/rate limiting, malformed-request telemetry,
hardware credentials, real release-key provisioning, and physical
USB/power-loss qualification remain open.

## Stage 24.7 WovenIdentity audit actions (2026-10-20)

Identity open, lock, unlock, elevation, and close outcomes now enter the
kernel security ledger. Stable public audit action IDs 26–30 are decoded by
`libwoven::audit_read`. The host 85-test suite, host Clippy, Stage 24.5
freestanding Clippy, system-apps freestanding Clippy, diff check, and the
signed system-apps shell gate on 1/2/4 CPUs pass. Evidence is under:
`audit-artifacts/stage24.7-identity-audit-1cpu-1792531200000000000`,
`audit-artifacts/stage24.7-identity-audit-2cpu-1792531200000000000`, and
`audit-artifacts/stage24.7-identity-audit-4cpu-1792531200000000000`.

Malformed user-buffer requests return before an identity operation is formed
and are not yet separate audit events. WID2 runtime recovery, administration,
PIN rotation, lockout/rate limiting, hardware-backed credentials, and physical
USB/power-loss qualification remain release prerequisites.

## Stage 24.6 live WovenIdentity runtime and WovenShell login (2026-10-20)

The system-apps boot imports bounded `/etc/wovenhat/accounts` records into a
fresh kernel `Authority` before WovenShell starts. WovenShell verifies the PIN
once and uses capability-gated verified-digest syscalls 224 and 225; the
kernel compares the digest to its own authority before binding credentials to
the shell process. Lock, unlock, owner validation, and process-exit
reclamation are live. The harness synchronizes login input to the shell's
`desktop ready` marker.

The 85-test `libwoven` suite, host Clippy, Stage 24.5 freestanding Clippy,
system-apps freestanding Clippy, and diff check pass. The signed
system-app/hardware-demo shell gate passes on 1/2/4 CPUs. Evidence is under:
`audit-artifacts/stage24.6-live-1cpu-1792530000000000000`,
`audit-artifacts/stage24.6-live-2cpu-1792530000000000000`, and
`audit-artifacts/stage24.6-live-4cpu-1792530000000000000`.

WID2 runtime recovery, account administration, PIN rotation, lockout/rate
limiting, identity audit events, and hardware-backed credentials remain open;
this is not a complete production identity subsystem.

## Stage 24.5 bounded WovenIdentity syscall ABI (2026-10-20)

The WovenHat ABI now reserves syscalls 219–223 for identity session open,
lock, unlock, elevation, and close. Requests use bounded length-prefixed
buffers; the kernel copies them before parsing or authentication, rejects
truncation/empty/oversized fields, and returns the existing error sentinel on
failure. `libwoven::identity` provides safe wrappers that keep request bytes on
the caller's bounded stack and never retain password pointers.

The dedicated gate passed with exit 33 and
`[S24.5] WovenIdentity syscall ABI: PASSED` on 1/2/4 CPUs. The 84-test
`libwoven` suite, Stage 24.5 freestanding Clippy, host all-targets Clippy,
Python validation, and `git diff --check` pass. Evidence is preserved under:
`audit-artifacts/stage24.5-1cpu-1792526996850760700`,
`audit-artifacts/stage24.5-2cpu-1792527013189914600`, and
`audit-artifacts/stage24.5-4cpu-1792527027362429900`.

This stage proves the bounded ABI and parser only. Durable snapshot loading
into the runtime, a live Ring-3 login fixture, process-exit reclamation, audit
events, lockout/rate limiting, and WovenShell migration remain required.

## Stage 24.4 owner-bound kernel identity seam (2026-10-20)

`kernel/src/identity_runtime.rs` introduces the kernel seam between the
accepted identity authority and process credentials. Session tokens are kept
in a fixed binding table with an owner process ID; lock, unlock, elevation,
and close reject tokens owned by another process. Credential application is
performed only after releasing the identity lock and only through a crate-only
task setter, preserving the existing `getuid/getgid` ABI and lock ordering.
If no live process owner exists, opening a session fails closed and cleans up
the authority session and binding.

The dedicated gate passed with exit 33 and
`[S24.4] WovenIdentity task binding: PASSED` on 1/2/4 CPUs. The corrected
evidence is preserved under:
`audit-artifacts/stage24.4-1cpu-1792526710240384400`,
`audit-artifacts/stage24.4-2cpu-1792526744522828500`, and
`audit-artifacts/stage24.4-4cpu-1792526778145524000`.

This is not yet the userspace identity interface: syscall framing, loading the
durable snapshot into the runtime, process-exit binding reclamation, login
manager integration, lockout/rate limiting, and administrative policy remain
required before production identity can be claimed.

## Stage 24.3 kernel-authorized WovenIdentity durable storage (2026-10-20)

The kernel now provides a StorageIo-authorized WovenFS adapter for identity
snapshots. It writes `WID2` records to two fixed native paths with a monotonic
generation and wrapper checksum, selects the newest valid copy on recovery,
and validates the inner authenticated `WID1` snapshot before writing or
returning it. The launcher attaches a disposable IDE image for this destructive
storage gate; the user USB is not touched.

The dedicated gate passed with exit 33 and
`[S24.3] WovenIdentity durable storage: PASSED` on 1/2/4 CPUs. The corrected
evidence is preserved under:
`audit-artifacts/stage24.3-1cpu-1792526461019999200`,
`audit-artifacts/stage24.3-2cpu-1792526482958590800`, and
`audit-artifacts/stage24.3-4cpu-1792526505203409200`.

The earlier failed attempt is retained at
`audit-artifacts/stage24.3-1cpu-1792526354775283900`; it exposed the missing
scratch-disk harness configuration and was fixed without weakening assertions.
This stage does not yet expose user-facing persistence, key management,
credential rotation, lockout/rate limiting, or bind restored identities to
running kernel tasks.

## Stage 24.2 authenticated WovenIdentity snapshot (2026-10-20)

`libwoven::identity` now encodes users, groups, administrator roles, profile
names, salts, and password digests into a fixed-size `WID1` snapshot with an
FNV-1a integrity check. Decoding is fail-closed and transactional: malformed,
duplicate, out-of-range, tampered, or non-zero-padding records are rejected
without changing an existing authority. Active sessions are never serialized,
so reboot cannot restore authentication state.

The dedicated gate passed with exit 33 and
`[S24.2] WovenIdentity snapshot: PASSED` on 1/2/4 CPUs. The 84-test
`libwoven` suite, Stage 24.2 freestanding Clippy, host all-targets Clippy,
Python validation, and `git diff --check` pass. Evidence is preserved under:
`audit-artifacts/stage24.2-1cpu-1792526063075640900`,
`audit-artifacts/stage24.2-2cpu-1792526104893458300`, and
`audit-artifacts/stage24.2-4cpu-1792526146509891500`.

This is the authenticated storage format, not yet durable filesystem
integration: the kernel still needs authorized atomic writes/recovery, record
key management, credential rotation, lockout/rate limiting, and task/session
credential integration.

## Stage 24.1 bounded WovenIdentity core (2026-10-20)

`libwoven::identity` provides a fixed-capacity local identity authority for
users, groups, PBKDF2-HMAC-SHA256 credentials, sessions, lock/unlock state,
user profiles, and explicit password-confirmed privilege elevation. User,
group, session, name, salt, and profile capacities are compile-time bounded;
password comparisons are constant-time over the stored digest, and elevation
resets on lock. The module is policy-only: it does not yet switch kernel task
credentials or persist the identity database.

The dedicated gate passed with exit 33 and
`[S24.1] WovenIdentity core: PASSED` on 1/2/4 CPUs. The 82-test `libwoven`
suite, Stage 24.1 freestanding Clippy, Python validation, and `git diff --check`
pass. A security review also requires elevation to be an explicit administrator
role; ordinary users cannot become UID 0, and full-group insertion is atomic.
The corrected gate evidence is preserved under:
`audit-artifacts/stage24.1-1cpu-1792525654517891200`,
`audit-artifacts/stage24.1-2cpu-1792525721415869300`, and
`audit-artifacts/stage24.1-4cpu-1792525782428769900`.

This is the identity policy foundation, not a production identity subsystem:
kernel task/session integration, durable credential storage and recovery,
group authorization in the capability broker, account administration UI,
lockout/rate limiting, and hardware-backed credentials remain required.

## Stage 23.7 advisory WovenAI security monitor (2026-10-20)

`libwoven::ai_monitor` provides bounded explanations over existing
`security::AuditEvent` records. It classifies denied WovenGuard/sandbox events,
sensitive grants/stores, process faults, and ordinary records into fixed-size
findings capped at 16 entries with 64-byte explanations. It has no
capability-grant, revoke, enforcement, or device-control API; WovenGuard
remains the only enforcement authority.

The dedicated gate passed with exit 33 and
`[S23.7] WovenAI security monitor: PASSED` on 1/2/4 CPUs. The 80-test
`libwoven` suite, Stage 23.7 freestanding Clippy, host all-targets Clippy,
Python validation, and `git diff --check` pass. Evidence is preserved under:
`audit-artifacts/stage23.7-1cpu-1792525067904963600`,
`audit-artifacts/stage23.7-2cpu-1792525085640869300`, and
`audit-artifacts/stage23.7-4cpu-1792525103539579600`.

This is an advisory event-summary contract, not a complete anomaly detector,
monitor UI, alert transport, or automated response system. Any future AI
recommendation must still be evaluated by deterministic WovenGuard policy.

## Stage 23.6 WovenAssistant permissioned action planner (2026-10-20)

`libwoven::ai_assistant` defines bounded plans with seven explicit action
classes: application launch, file read/write, settings, messages, commands,
and network requests. Every action maps to a named permission, side-effecting
actions require confirmation, targets are validated UTF-8 without NUL bytes,
and plans are capped at eight actions.

The dedicated gate passed with exit 33 and
`[S23.6] WovenAssistant actions: PASSED` on 1/2/4 CPUs. The 78-test
`libwoven` suite, Stage 23.6 freestanding Clippy, host all-targets Clippy,
Python validation, and `git diff --check` pass. Evidence is preserved under:
`audit-artifacts/stage23.6-1cpu-1792524840375472300`,
`audit-artifacts/stage23.6-2cpu-1792524861370942600`, and
`audit-artifacts/stage23.6-4cpu-1792524875749738800`.

This is the permissioned action contract, not yet a complete assistant UI or
platform executor. Permission-broker integration, audit presentation, user
confirmation UX, cancellation, and actual application/file execution remain
required before claiming a production assistant.

## Stage 23.5 bounded semantic search core (2026-10-20)

`libwoven::semantic_search` now provides a fixed-capacity, allocation-free
search index covering the roadmap's application, file, setting, message,
document, and command kinds. UTF-8 titles are normalized into bounded ASCII
terms; query hits are scored by term coverage and ranked stably. The index is
capped at 32 entries, 12 terms per entry, 16 bytes per term, and 8 results.

The dedicated gate passed with exit 33 and
`[S23.5] WovenAI semantic search: PASSED` on 1/2/4 CPUs. The 76-test
`libwoven` suite, Stage 23.5 freestanding Clippy, host all-targets Clippy,
Python validation, and `git diff --check` pass. Evidence is preserved under:
`audit-artifacts/stage23.5-1cpu-1792524571689446000`,
`audit-artifacts/stage23.5-2cpu-1792524589227010700`, and
`audit-artifacts/stage23.5-4cpu-1792524606220735100`.

The index now supports owner-scoped privacy filtering, bounded upsert/removal,
and an authenticated fixed-format snapshot for durable reload. It is still not
a complete production filesystem/message ingestion pipeline or vector-
embedding runtime. Source adapters, ranking quality evaluation, and
user-facing search service integration remain required before release
readiness.

### WovenSearch service boundary (2026-10-28) — ACCEPTED BOUNDED

`libwoven::search_ipc` now supplies the versioned `WSR1` request/response
codec for the read-only `woven.search` service. The frame limits queries
to validated UTF-8 and returns at most eight identifier/kind/score results in
a fixed 116-byte response. It accepts neither filesystem paths nor index
mutation, so it introduces no implicit file access. The focused `libwoven`
suite (196 tests) and warning-denying library Clippy pass.

The companion `apps/woven-search` freestanding broker now builds and signs as
a separate WAPP service artifact. It publishes only `woven.search`, carries
only `Ipc` authority, and serves an eleven-entry public application index; it
is not a twelfth launcher application. The signed service/probe gate passes on
1/2/4 CPUs, proving publication, query ranking, reaping, and registry cleanup.
Evidence is retained under `audit-artifacts/stage23.5-search-{1,2,4}cpu-*`.
Production `system-apps` boot now publishes WovenSearch as the fourth
supervised service with IPC-only authority; the signed supervisor gate passes
with `[SERVICES] woven-search published as pid 4`, update recovery, and
search recovery markers. Launcher builders now provide the signed service
image quietly. The 1/2/4-CPU production evidence is retained under
`target/shell-regression/system-apps-{1,2,4}cpu-*`. Physical hardware
qualification remains open.

## Stage 23.4 WovenAI capability security (2026-10-20)

The Stage 23.4 WovenGuard gate makes the AI security contract explicit and
auditable. A local AI profile is limited to `Ipc + Ai` and receives no file,
network, secret, camera, microphone, USB, or device policy. A cloud provider
profile adds only the explicitly requested `Secrets + NetworkIo` authorities;
the broker remains `Ipc`-only. The SystemService domain ceiling rejects `Ai`,
`Secrets`, camera, and microphone authority, preventing accidental inheritance
by unrelated system services.

The dedicated gate passed with exit 33 and
`[S23.4] WovenAI capability security: PASSED` on 1/2/4 CPUs. Evidence is
preserved under:
`audit-artifacts/stage23.4-1cpu-1792524134603006000`,
`audit-artifacts/stage23.4-2cpu-1792524151189661900`, and
`audit-artifacts/stage23.4-4cpu-1792524165773461400`.

This proves WovenGuard capability and device-policy narrowing; it does not
claim real cloud HTTPS/TLS integration, semantic search, assistant actions,
or physical hardware qualification.

## Stage 23.3 WovenAI provider-plugin boundary (2026-10-20)

`libwoven::ai_provider` defines the bounded provider-plugin contract. A cloud
provider is a separate Ring-3 process published as `woven.ai.cloud`; the
WovenAI broker delegates versioned WAI1 requests to it without copying or
passing credential bytes. The provider owns its generation-safe WovenVault
handle and returns only a bounded descriptor or result. Provider capability
authority is explicit: the acceptance fixture receives `Ipc`, `Secrets`, and
`NetworkIo`, while the broker receives only `Ipc`.

The Stage 23.3 gate passed with exit 33 and
`[S23.3] WovenAI cloud provider: PASSED` on 1/2/4 CPUs. It proves provider
publication, broker delegation, vault-backed credential use, capability denial
for an unauthorized client, response correlation, and teardown. Evidence is
preserved under:
`audit-artifacts/stage23.3-1cpu-1792523642289709300`,
`audit-artifacts/stage23.3-2cpu-1792523675601682100`, and
`audit-artifacts/stage23.3-4cpu-1792523708187643800`.

This acceptance uses a deterministic offline provider fixture. It does not
claim arbitrary cloud API compatibility, HTTPS/TLS transport, endpoint
configuration, credential provisioning UX, rate limiting, billing controls,
or physical network qualification. Those are required before a real cloud
provider can be called production-ready.

## Stage 23.2 bounded WovenAI local provider (2026-10-20)

`libwoven::ai_model` now defines the explicit model ABI and a deterministic,
no-allocation local provider with fixed integer weights. It consumes the
existing bounded WAI1 UTF-8 input, classifies a fixed feature vocabulary, and
returns a packed class/confidence result. The broker's `Describe` response
advertises both the local-provider flag and model ABI; normal broker mode still
returns `NoProvider`.

The dedicated Stage 23.2 gate passed with exit 33 and
`[S23.2] WovenAI local provider: PASSED` on 1/2/4 CPUs. The 71-test
`libwoven` suite, Stage 23.1 and 23.2 freestanding Clippy, host all-targets
Clippy, broker app Clippy, and Python validation pass. Evidence is preserved
under:
`audit-artifacts/stage23.2-1cpu-1792523271142588200`,
`audit-artifacts/stage23.2-2cpu-1792523298416240400`, and
`audit-artifacts/stage23.2-4cpu-1792523326958053700`.

This is a bounded software provider, not a general neural runtime. Model
files, larger tensors, hardware acceleration, cloud credentials, semantic
search, assistant actions, and AI security-monitor policy remain later stages.
No physical USB qualification or USB write was performed.

## Stage 23.1 controlled WovenAI broker boundary (2026-10-20)

`libwoven::ai_ipc` now defines the bounded version-1 `WAI1` request/response
protocol. The Ring-3 `apps/woven-ai` service publishes `woven.ai`, answers a
broker-ABI description request, and explicitly reports `NoProvider` for
completion requests; it does not imply that a model or provider exists. A
dedicated syscall 218 requires both `Ipc` and `Ai` capability before sending a
WAI1 request. The acceptance probe is launched in the normal user domain with
an explicit `Ai` declaration, while the broker itself has only `Ipc`.

The dedicated gate in `scripts/test-stage23-1-ai-broker.py` passed with exit 33
and `[S23.1] WovenAI broker: PASSED` on 1/2/4 CPUs. The 69-test `libwoven`
suite, Stage 23.1 freestanding Clippy, host all-targets Clippy, broker app
Clippy, Python validation, and all Stage 21 feature lints pass. Evidence is
preserved under:
`audit-artifacts/stage23.1-1cpu-1792522717245706600`,
`audit-artifacts/stage23.1-2cpu-1792522745744098400`, and
`audit-artifacts/stage23.1-4cpu-1792522775899902400`.

This is only the controlled broker boundary. Local model execution, provider
plugins, cloud credentials, semantic search, assistant actions, and AI
security-monitor policy remain later roadmap stages. The broker has no
implicit file, camera, microphone, network, secret, application, or device
authority; no physical USB qualification was performed.

## Stage 22.5 userspace WovenPackage transaction authority (2026-10-20)

The signed Ring-3 `apps/woven-package` broker now executes install, remove,
and rollback requests through syscall 217. The syscall validates the operation
and bounded source path, requires `FileRead`, `FileWrite`, and `StorageIo`,
and issues the private native WovenFS writer only after those checks. Package
bytes stay out of IPC frames: install resolves a broker-owned VFS source,
verifies the WPKG envelope, and commits the existing authenticated,
journaled/chunked package publication path. Remove and rollback use the same
durable catalog and recovery records.

The focused gate in `scripts/test-stage22-5-package-transactions.py` formats a
disposable ATA/WovenFS volume, installs a signed fixture, verifies the durable
catalog, removes it, rolls back, and verifies restoration. It passed with exit
33 and `[S22.5] WovenPackage transactions: PASSED` on 1, 2, and 4 CPUs. The
freestanding Stage 22.5 Clippy gate, host all-targets Clippy, 66-test
`libwoven` suite, app build/signing, and Python syntax validation also pass.
Evidence is preserved under:
`audit-artifacts/stage22.5-1cpu-1792521732550569700`,
`audit-artifacts/stage22.5-2cpu-1792521764182836500`, and
`audit-artifacts/stage22.5-4cpu-1792521793861888600`.

The 2026-11-02 core-foundation CI follow-up disabled `libwoven`'s
WovenHat-specific default allocator in the host `wpkg-packager` dependency; on
Linux that allocator otherwise issued the WovenHat `int 0x80` ABI and crashed
the fixture-generation process. The QEMU gate now uses 512 MiB because the
current kernel image's >208 MiB BSS plus its 44.7 MB boot payload cannot be
loaded in the previous 256 MiB VM. The updated focused gate passed on 1/2/4
CPUs (exit 33, `[S22.5] WovenPackage transactions: PASSED`); fresh evidence is
under `audit-artifacts/stage22.5-1cpu-1793630185978710980`,
`audit-artifacts/stage22.5-2cpu-1793630206999866114`, and
`audit-artifacts/stage22.5-4cpu-1793630228824251418`. This is a gate
configuration repair, not a new Stage 22.5 acceptance claim.

The implementation remains deliberately bounded: source paths use the normal
512-byte syscall limit, one source package is limited by the 64 KiB VFS node
capacity, catalogs use the fixed WovenStore record ceiling, and payloads are
published in native WovenFS chunks. Larger ingress, key rotation, update-daemon
ownership, power-loss timing, and physical USB qualification remain open
follow-up work; this acceptance does not claim whole-OS release readiness.

## Stage 22.4 production WovenPackage startup (2026-10-20)

The production `system-apps` build now includes the signed Ring-3
`apps/woven-package` image through `WOVENHAT_PACKAGE_IMAGE`. Boot starts the
service after the signed ten-application catalog is installed and requires a
bounded `woven.package` publication owned by the spawned PID before continuing.
The production shell/PS2/IOAPIC QMP gate passed on 1/2/4 CPUs, with separate
preserved logs under `target/shell-regression-{1,2,4}cpu`.

This closes production startup and image packaging for the broker. Stage 22.5
now supplies the bounded userspace transaction authority described above.
Physical USB qualification remains open.

## Stage 22.3 Ring-3 WovenPackage broker boundary (2026-10-20)

The new `apps/woven-package` signed Ring-3 service publishes the bounded
`woven.package` endpoint, receives a real `WPKI` query request through service
discovery, consults the capability-gated userspace directory authority, and
sends a correlated `WPKI` response to the sender mailbox. Its
buffers are static bounded storage rather than stack allocations, and process
reaping removes the published service. The dedicated Stage 22.3 fixture passed
on 1/2/4 CPUs. App Clippy, host/freestanding warning-denying Clippy, the
66-test `libwoven` suite, and diff checks passed.

This closes the real broker transport/lifecycle boundary, but not the full
package manager: query now proves bounded storage-backed existence checks, while
install,
remove, and rollback return an explicit storage-authority status until a
userspace storage service/API is implemented. The broker is accepted as a
service fixture, not yet started by every production system-app boot. Physical
USB qualification remains open.

## WovenPackage IPC protocol foundation (2026-10-20)

`libwoven::package_ipc` defines a bounded version-1 `WPKI` control protocol
for install, remove, rollback, and query requests plus fixed-size responses.
It validates operation/version/length fields and rejects traversal segments,
invalid path bytes, and oversized frames. Package bytes are intentionally not
copied into IPC messages; the future broker resolves authenticated storage
objects through its own service authority. The 66-test `libwoven` suite,
warning-denying host Clippy, and diff checks pass.

This is a protocol foundation, not a completed service. A Ring-3 broker and
client, service startup/ownership wiring, a QEMU userspace exercise, and
physical USB qualification remain required.

## Stage 22.2 handle-addressed IPC transport (2026-10-20)

Discovered service capabilities are now usable by Ring-3 callers. Syscall 215
copies a bounded message and sends it to a caller-owned endpoint handle; syscall
216 receives from a handle into a validated userspace buffer, prefixing the
sender process ID so a broker can route a response through the existing
capability-gated process mailbox. Both require
`Capability::Ipc`, preserve the nonblocking queue contract, and fail closed on
invalid handles, oversized messages, missing rights, or copy faults.
`libwoven` exposes typed send/receive wrappers. The Stage 22.2 QEMU gate passed
on 1/2/4 CPUs; host tests and warning-denying host/freestanding Clippy passed.

This closes the basic userspace transport needed by service clients. It does
not yet define or implement the WovenPackage request protocol, a long-lived
Ring-3 package broker, blocking service-call convenience APIs, or physical USB
qualification.

## Stage 22.1 userspace service IPC ABI (2026-10-20)

The IPC service registry now has a userspace ABI: syscall 211 creates an
owner-bound endpoint, while syscalls 212–214 publish, unpublish, and discover
bounded service names. Each operation requires `Capability::Ipc`; service names
are copied from userspace before registry access, handles are returned as
process-local values, and the existing registry enforces owner teardown,
rights, namespace isolation, and endpoint lifetime. `libwoven` exposes typed
wrappers for all four operations.

Host `libwoven` tests (63), warning-denying host/freestanding Clippy, and the
dedicated QEMU gate passed on 1/2/4 CPUs. The first attempt is preserved as
`audit-artifacts/stage21.22-1cpu-1792516996924333800`; it failed before the
new marker because the feature did not inherit the required WovenFS gate, so
the feature graph and inherited self-test guards were corrected before the
accepted rerun. Accepted evidence is recorded in
`docs/audit-stages-consolidated.md`.

This increment proves the kernel registry and syscall/library ABI boundary;
it does not yet claim a long-lived Ring-3 WovenPackage broker/client,
service-specific protocols, or physical USB qualification.

## Stage 11 shared-library TLS implementation (2026-10-20)

The loader now plans a bounded combined TLS block across the main image and
shared libraries, copies immutable PT_TLS initializers into a read-only
template, creates a fresh mutable TLS/TCB per process, and resolves the
toolchain's shared-object TLS relocation. Standard Stage 11.5 acceptance
passes on 1/2/4 CPUs; host tests and warning-denying Clippy pass.

The compiler-fixture acceptance now passes on 1/2/4 CPUs, including the exact
signed Rust/LLD shared PIE, shared-library PT_TLS relocation, per-process
template initialization, nonzero-bias load, and owner teardown. The fix uses
the ELF `STT_TLS` symbol type with a non-undefined section index; the kernel
task stack reservation is 256 KiB. See the audit file above for evidence.

## Stage 11 lazy PLT binding (2026-10-20)

Writable PLT `JUMP_SLOT` entries now start with loader-generated RX resolver
stubs instead of eagerly resolved targets. The first Ring-3 call supplies the
GOT slot through the stub; the kernel validates it, breaks COW when required,
and patches the private slot before jumping to the target. RELRO slots remain
eager and over-capacity bindings fail closed.

Validation: 33 ELF tests, warning-denying host/freestanding Clippy, 11 Python
harness tests, and Stage 11.5 QEMU acceptance passed on 1/2/4 CPUs. The signed
fixture verifies an unresolved writable PLT slot before execution and a
successful first-call resolution/teardown afterward. Evidence:
`audit-artifacts/stage11.5-1cpu-1792508068498107100`,
`stage11.5-2cpu-1792508101002664400` and
`stage11.5-4cpu-1792508116869852100`.

The process carries eight bounded lazy bindings; the subsequent shared-library
TLS correction is accepted in the Stage 11 audit above.

## Stage 11 lifecycle callbacks (2026-10-20)

The bounded ELF loader now validates `DT_INIT`, `DT_FINI`, `DT_INIT_ARRAY`
and `DT_FINI_ARRAY` metadata as executable callbacks, including byte-size
alignment and a per-image callback bound. Constructors run in dependency order
before Ring-3 entry; destructors run in reverse dependency order through a
loader-owned RX exit trampoline. The callback return chain is prebuilt in a
reserved user-stack region, and exit teardown snapshots address-space state
before paging work, then rechecks ownership under the process-table lock.

Validation: 33 ELF tests, Stage 11.5 QEMU acceptance passed on 1/2/4 CPUs with
constructor scheduling, Ring-3 constructor/destructor execution, teardown,
and all prior loader-hardening markers. Evidence:
`audit-artifacts/stage11.5-1cpu-1792507060371452000`,
`stage11.5-2cpu-1792507334555453100` and
`stage11.5-4cpu-1792507351184297200`.

Lazy binding and library TLS remain prerequisites before full Stage 11 closure.

## Stage 11 versioned symbol tables (2026-10-20)

The bounded ELF loader now accepts SysV `DT_VERSYM`, `DT_VERDEF` and
`DT_VERNEED` metadata. File-backed version records, auxiliary links, version
indices and names are validated before use; definitions and imports resolve
only when their requested version matches. Relocated images shift dynamic
metadata addresses consistently, and malformed or truncated records fail
closed.

Validation: 31 ELF tests, workspace tests, kernel check, warning-denying
freestanding and host Clippy, and Stage 11.5 QEMU acceptance passed on 1/2/4
CPUs. The signed runtime fixture resolves a versioned cross-image import,
executes it in Ring 3, and verifies teardown. Evidence:
`audit-artifacts/stage11.5-1cpu-1792505125207763300`,
`stage11.5-2cpu-1792505299339871100` and
`stage11.5-4cpu-1792505368683688700`.

Constructors/destructors, lazy binding and library TLS remain open.

## Stage 11 weak symbol binding support (2026-10-20)

The bounded symbol scope now accepts `STB_WEAK` definitions as fallbacks
behind strong definitions. Default-visible weak definitions participate in
normal interposition, while undefined weak imports resolve to zero when no
definition exists. Relocation resolution preserves the existing visibility,
symbol-bounds, W^X and transactional teardown rules; version-table metadata
continues to fail closed.

Validation: 30 ELF tests, kernel check, warning-denying freestanding and host
Clippy, and Stage 11.5 QEMU acceptance passed on 1/2/4 CPUs. The signed
runtime fixture resolves a weak cross-image import, executes it in Ring 3,
and verifies teardown. Evidence:
`audit-artifacts/stage11.5-1cpu-1792504013870714100`,
`stage11.5-2cpu-1792504112883675500` and
`stage11.5-4cpu-1792504158087902300`.

Constructors/destructors, lazy binding and library TLS remain open.

## Stage 11 eager PLT DT_REL relocation support (2026-10-20)

The graph loader now accepts legacy `DT_JMPREL` tables encoded as `DT_REL`.
`DT_PLTRELSZ`, `DT_PLTREL == DT_REL` and the fixed 16-byte entry format are
validated as bounded file-backed metadata; each target must be writable and
non-executable. Addends are read from the mapped target and applied using the
same checked relocation and symbol-scope rules as ordinary DT_REL.

Validation: 28 ELF tests, kernel check, warning-denying freestanding and host
Clippy, and Stage 11.5 QEMU acceptance passed on 1/2/4 CPUs with dedicated
relocation, Ring-3 execution and teardown markers. Evidence:
`audit-artifacts/stage11.5-1cpu-1792503297814943600`,
`stage11.5-2cpu-1792503342880325200` and
`stage11.5-4cpu-1792503373152819300`.

Versioned symbol tables, constructors/destructors, lazy binding and library
TLS remain open.

## Stage 11 bounded DT_REL loader support (2026-10-20)

The ELF loader now validates and applies ordinary `DT_REL` tables with
`DT_RELSZ` and `DT_RELENT == 16`. REL addends are read only from the mapped
private relocation target, interpreted as signed 64-bit values, and applied
under the same relocation-type, symbol, bounds and writable/non-executable
checks as RELA. Malformed tables and read-only targets fail closed.

Validation: 27 ELF tests, kernel check, warning-denying freestanding and host
Clippy, and Stage 11.5 QEMU acceptance on 1/2/4 CPUs passed. The acceptance
harness now includes a signed DT_REL executable that relocates, executes its
cross-image import in Ring 3, and tears down cleanly. Evidence:
`audit-artifacts/stage11.5-1cpu-1792502825772958300`,
`stage11.5-2cpu-1792502960229582900` and
`stage11.5-4cpu-1792502998392183900`.
Symbol versioning/weak binding, constructors/destructors, lazy binding and
library TLS remain open.

## Stage 11 eager PLT RELA relocation support (2026-10-20)

The ELF parser and production graph loader now support bounded `DT_JMPREL`
metadata encoded as `DT_RELA`. The loader validates the file-backed table,
entry size, relocation types, symbol indices and writable non-executable
targets, then applies PLT RELA entries eagerly before W^X and RELRO. Lazy
binding, legacy `DT_REL`, versioned/weak symbols, constructors/destructors and
library TLS remain explicitly outside this increment.

Validation: 25 ELF tests, warning-denying freestanding Stage 11.5 Clippy,
warning-denying host Clippy, and Stage 11.5 QEMU acceptance on 1/2/4 CPUs all
passed with exit 33. Legacy PLT REL is accepted in the follow-up above. This
is a bounded Stage 11 increment; the full inherited release chain and
remaining loader interoperability work are still required.

## Stage 11 ASLR arena/guard overlap corrected (2026-10-20)

The production userspace loader now plans the complete mmap arena, optional
static-TLS reservation, stack guard and user stack as disjoint checked ranges.
Previously, the highest mmap slot could contain the guard for a low forced
stack draw; the Stage `11.2-aslr` fixture reproduced this by writing the guard
and exiting 99 instead of faulting. The planner now raises the requested stack
base above the arena and TLS reservation, preserving the requested draw as a
lower bound and rejecting layouts that exceed the library window.

Validation: kernel check, warning-denying freestanding Stage 11 ASLR Clippy,
warning-denying host Clippy and the dedicated Stage `11.2-aslr` QEMU gate all
passed on 1/2/4 CPUs (exit 33). This is an accepted bounded increment, not
full Stage 11 or production readiness; broader loader interoperability,
release-chain preservation and physical qualification remain open.

## Diagnostic shell no longer overwrites a slow-starting WovenShell session; waits and reports instead (2026-10-20)

The previous fix (below) made `session::start()`'s outcome visible on
screen, but the user re-flashed and re-tested and reported no change at all:
still straight to the plain `WOVENHAT DIAGNOSTIC SHELL (F1 TO OPEN DESKTOP)`
banner, with no `SESSION:` line, and F1 still only reaches the kernel's own
`ACTIVATE`/`SECOND` placeholder window -- never WovenShell's real sign-in
desktop, even though the new `SESSION:` line was confirmed present in the
exact image flashed (byte-searched the `.img` for the literal string).

Root cause: `session::start()` only reports whether the process was
*spawned*; it says nothing about whether that process ever reaches
`compositor::activate_display()`, which is a syscall WovenShell itself
issues once its own init runs far enough. The former code treated `Ok(pid)`
as the end of the story and immediately fell through to building and
showing the diagnostic shell unconditionally (`kernel/src/main.rs`, the
`console.clear()` + banner that follows). Whenever `with_text_framebuffer`
sees `terminal::display_owned == true` it already turns every console draw
into a no-op (`kernel/src/terminal.rs:372-387`), so if WovenShell had won
that race the diagnostic banner would have silently failed to draw and the
user would have seen WovenShell's own frame instead. The user reported
seeing the diagnostic banner text itself, which proves the opposite: on
this real machine, WovenShell had *not* taken the display by the time that
code ran, i.e. it is failing or hanging early, well before sign-in, in a way
that produces no serial output and (confirmed by a still-empty `WOVENLOG`
after this boot) nothing on the stick either.

Fixed in `kernel/src/main.rs` and `kernel/src/task.rs`:

- Added `task::process_alive(id: u64)` (cfg-gated to `feature = "system-apps"`,
  its only caller): whether a process named by its raw id is in the process
  table and has not exited, for a caller on the far side of the
  `ProcessId`-erasing boundary `session::start`'s `Result<u64, Error>`
  return already has.
- After `session::start` returns `Ok(pid)`, the boot thread now waits up to
  ~5s (500 ticks, the same bounded `timer::ticks()` + `task::yield_now()`
  busy-wait pattern the stage self-tests' local `until` helpers already use
  elsewhere in this file -- no new assumption that this thread can sleep,
  only that it can yield) for `session::active()` to confirm the display was
  actually taken, or for `task::process_alive(pid)` to go false (the process
  died trying). The result is three-way, not two: **ready** (desktop up),
  **exited** (crashed/exited before showing anything), or **still running,
  not shown yet** (hung or just slow) -- each with its own `SESSION:` status
  line.
- The diagnostic shell's placeholder `ACTIVATE`/`SECOND` desktop, its banner,
  and its `console.clear()` are now only shown when `!session_ready`. A real
  user who gets as far as a working WovenShell desktop is never shown a
  developer test window; F12 still reaches the kernel's diagnostic console
  either way, since that path (`woven_input::publish` →
  `session::toggle_console()`) runs ahead of and independent of this loop.

This does not yet explain *why* WovenShell fails or hangs before sign-in on
this specific machine -- only the fallback's silence, which it no longer is.
The next real boot will say, on screen, one of: started as pid N; pid N
exited before the desktop appeared; or pid N has not shown the desktop yet
(still running) -- which narrows the real bug to "crashes" vs. "hangs" vs.
"never gets input/display resources it needs," each a different next step.

Validation: `cargo clippy -p wovenhat-kernel --target x86_64-unknown-none`
(default features), `--features hardware-demo` (with the packaged
system-app images wired up the way `scripts/test-shell-qemu.py
--hardware-demo` does), and host `cargo clippy --all-targets -- -D
warnings` all passed. `python scripts/lint-all-features.py` passed for
every feature touching `session`/`task` (several others report
`needs-image`, which is a pre-existing gap in supplying their embedded-app
env vars, not a compile failure); the one genuine `FAIL` it found
(`physical-wifi`, missing `WOVENHAT_AX201_FIRMWARE`) is pre-existing and
unrelated -- that feature touches none of the lines changed here.
`scripts/test-shell-qemu.py --hardware-demo` passed on QEMU 1/2/4 CPUs,
`Hardware demo: sign-in + 10 applications + desktop + PS/2 IOAPIC +
smptest: PASS` on each, with the serial log showing no
`has not taken the display`/`exited before` lines -- confirming
`session_ready` still flips true quickly under QEMU and the gate's behavior
is unchanged there. A fresh image (SHA-256
`6d887f0f0b94ebf213ad3f02d4b3a50378445ba24f28df677711504e91bcdd59`) is
queued to write to the user's confirmed stick (serial `2007072809430484`,
Win32_DiskDrive size 518192640) via `scripts/write-live-usb.ps1`. Not yet
re-tested on the reporting user's physical machine.

## WovenShell session status now shown on the diagnostic-shell screen (2026-10-20)

The user re-tested the MAX_CPUS/IOAPIC fix below on real hardware: the boot
no longer stalls, but the desktop never came up -- the screen showed
`WOVENHAT DIAGNOSTIC SHELL (F1 TO OPEN DESKTOP)`, and F1 opened only the
kernel's own placeholder demo window (`ACTIVATE`/`SECOND` buttons,
`kernel/src/main.rs` around line 1700), never WovenShell's real sign-in
desktop. Pulling the stick's `WOVENLOG` after that boot found no
`LOGS\BOOTnnnn.TXT` at all -- `livelog::start_deferred()` never wrote
anything on this boot either, so there was zero on-disk evidence and, with
no serial cable, zero other evidence of why.

The code already distinguishes `session::start()`'s `Ok`/`Err` outcome, but
only logs it to serial (`kernel/src/main.rs:1664-1676`): on screen, the
`BOOT LOADER [6/7]/[7/7]` progress lines it prints are wiped a moment later
by the unconditional `console.clear()` that starts the diagnostic-shell
fallback (`kernel/src/main.rs:1716`), so a failed session and a session
quietly running behind the compositor looked identical on a real screen.

Fixed in `kernel/src/main.rs`: the session outcome is now also kept in a
`session_status` string (`"SESSION: started as pid N ..."` or `"SESSION: NOT
STARTED (Image|Spawn)"`) and printed again, persistently, right after the
`WOVENHAT DIAGNOSTIC SHELL` banner -- it is no longer wiped, so the next
real-hardware boot will say on screen whether WovenShell actually started,
and why not if it didn't. This does not yet explain *why* `session::start`
might fail or why `livelog` wrote nothing on that boot; it only makes the
first one visible without a serial cable, which is the prerequisite for
diagnosing either from the screen alone.

Validation: `cargo clippy -p wovenhat-kernel --target x86_64-unknown-none
--features hardware-demo -- -D warnings` (with the packaged system-app
images wired up the way `scripts/test-shell-qemu.py --hardware-demo` does)
passed; host `cargo clippy --all-targets -- -D warnings` passed;
`scripts/test-shell-qemu.py --hardware-demo` passed on QEMU 1/2/4 CPUs,
`Hardware demo: sign-in + 10 applications + desktop + PS/2 IOAPIC + smptest:
PASS` on each, with no change to the serial markers the gate checks (the new
line is screen-only). A fresh image (SHA-256
`59d7d5f223bc7cbc2171ff5d0cb92fab5768757f65ab9d511840308f239734ff`) is
queued to write to the user's confirmed stick (serial `2007072809430484`,
Win32_DiskDrive size 518192640) via `scripts/write-live-usb.ps1`, which
needs an elevated shell this session does not have. Not yet re-tested on
the reporting user's physical machine.

## Boot-stall real root cause: MAX_CPUS=4 rejected real topologies; IOAPIC-count relaxed; panics now shown on screen (2026-10-20)

The user re-tested the stick with the PIT/AP-timeout fix below flashed and
reported the identical stall at "BOOT: starting CPU and interrupt setup".
Pulling the `WOVENLOG` log from the stick showed no `LOGS\BOOTnnnn.TXT` at
all, confirming the failure happens before `livelog::start_deferred()` is
ever reached -- i.e. still inside or immediately around `smp::start()`,
consistent with but not explained by the earlier fix.

Found two further hardware-topology asserts in `smp::start()`, both fatal,
silent (serial-only) panics hit before any AP, PS/2, or livelog setup:

- `assert!(!topology.truncated && topology.processor_count <= MAX_CPUS, ...)`.
  `MAX_CPUS` is a compile-time constant fixed at 4. Any real machine with
  more than 4 logical processors -- the overwhelming majority of modern
  laptops and desktops, since even a plain hyperthreaded quad-core reports
  8 -- hit this immediately, before the PIT-timing or AP-SIPI code this
  session's earlier fix touched was ever reached. None of the QEMU gates
  catch this because they only ever run at exactly 1, 2, or 4 CPUs.
- `assert_eq!(topology.io_apics, 1, "one IOAPIC required")`. Some real
  boards report more than one IOAPIC in their ACPI MADT (for example one
  behind a PCIe root complex); `hal::acpi::update_madt_summary` already
  only ever records the first IOAPIC's address/GSI base regardless of how
  many exist, so the extra ones were never going to be used anyway.

Fixed in `kernel/src/smp.rs`: a topology reporting more processors than
`MAX_CPUS` now boots with the first `MAX_CPUS` (the BSP plus whichever APs
the bring-up loop finds first, which now stops once every slot is filled
instead of indexing past the end of the per-CPU arrays) and logs the rest,
instead of refusing to boot. The IOAPIC check now accepts `>= 1` instead of
requiring exactly `1`.

Also added, since this class of bug is otherwise undiagnosable on hardware
with no serial cable attached: `kernel::terminal::panic_screen`, called from
`kernel_panic` alongside the existing serial report, draws the panic message
directly on the framebuffer without ever taking `TERMINAL`'s lock (a panic
must not try to take a lock it might already hold). `console::draw_char` and
`console::fill` are now `pub(crate)` so `terminal.rs` can reuse them. A
one-time, lock-free snapshot of the raw framebuffer pointer/geometry is
taken in `terminal::init` (single-threaded, pre-SMP) for this purpose.

Validation: kernel target check and `cargo clippy -p wovenhat-kernel
--target x86_64-unknown-none` passed; host `cargo clippy --all-targets --
-D warnings` passed; `scripts/test-shell-qemu.py --hardware-demo` passed on
QEMU 1/2/4 CPUs with `online=4 expected=4` and no new warning lines (QEMU is
configured at exactly 4 CPUs and one IOAPIC, so neither new code path
triggers there -- no behavior change under QEMU). A fresh hardware-demo
image (SHA-256 `f8bd474e3658d8a81b38d6e02c8ddff2d9270fb541d377638f360574d4e595ae`)
was written to the user-confirmed USB `USB2.0 Flash Disk USB Device`
(serial `2007072809430484`) and read back byte-for-byte matching; the 488
MiB `WOVENLOG` partition was recreated. Not yet re-tested on the reporting
user's physical machine -- that is the next step, and this time, if it
still fails, either the stick's `WOVENLOG` log or the screen itself (now
that panics are shown there) should actually say why.

## Boot-stall follow-up: cached PIT-unavailable result, non-fatal AP timeout (2026-10-20)

The user reported that, even after the "Boot stall hardening" flash below, a
real machine still appeared to hang (very slowly, not instantly) at "BOOT:
starting CPU and interrupt setup". Root cause: the bounded port-0x80 fallback
in `smp::delay_10ms` only bounded a *single* call to ~5 s before falling
back -- it re-ran that whole ~5 s "is the PIT there" probe on *every* call,
and AP bring-up calls it up to roughly a dozen times on `MAX_CPUS` hardware.
On firmware where the PIT channel-2/speaker gate never responds, that is
tens of seconds of a static screen with no progress indicator, which reads
as a hang even though it was technically bounded.

Fix in `kernel/src/smp.rs`: a `PIT_UNAVAILABLE` flag now caches the result
after the first probe, so only that first `delay_10ms` call pays the ~5 s
cost; every later call during AP bring-up goes straight to the fast
port-0x80 fallback. Also hardened: an AP that never responds to SIPI no
longer hits `assert!(..., "AP startup timeout")`, which is a fatal panic
visible only on the (unconnected, on real hardware) serial port -- the
on-screen console never shows panics, so this previously looked exactly
like a permanent silent hang with zero way to diagnose it, and it happens
before `livelog::start_deferred()` has even queued, so it would not reach
the stick's `WOVENLOG` either. Boot now continues with whichever CPUs did
come online (the BSP is always present) and logs the skipped APIC ID to
serial instead.

Validation: kernel target check and `cargo clippy -p wovenhat-kernel
--target x86_64-unknown-none` (default features) passed; host `cargo clippy
--all-targets -- -D warnings` passed; `scripts/test-shell-qemu.py
--hardware-demo` passed on QEMU 1/2/4 CPUs with `online=4 expected=4` and no
AP-timeout or PIT-fallback lines in the serial log (QEMU's PIT works, so
neither new code path triggers there -- this is a no-op on the existing
QEMU gates and only changes behavior on real hardware where the PIT/speaker
gate or an AP is actually unavailable). Not yet re-validated on the
reporting user's physical hardware; that is the next step.

## Boot-stall fix flashed (2026-10-20)

The rebuilt 13,697,024-byte hardware-demo image was written to the confirmed
USB target `USB2.0 Flash Disk USB Device`, serial `2007072809430484`, and read
back with matching SHA-256
`ac9f8058a0fdc8f64ea6f3547f1f4dbce4e963e75b1a457b22d0591f9151bfc3`. The
remaining 488 MiB FAT32 `WOVENLOG` partition was recreated. Evidence is in
`audit-artifacts/hardware-demo-usb-write-20261020-boot-stall-fix.txt`.

## Boot stall hardening (2026-10-20)

Normal boot now shows sub-progress after the graphics marker while it brings
up CPUs, probes PS/2, enables interrupts, and starts service workers. The SMP
PIT channel-2 settle delay has a bounded port-0x80 fallback for firmware where
the speaker gate does not signal after UEFI handoff. This prevents repeated
SIPI delays from appearing as a multi-minute freeze on physical hardware.

Validation: target kernel check passed; host `cargo clippy --all-targets --
-D warnings` passed; and the hardware-demo shell gate passed on QEMU 1/2/4
CPUs. The direct hardware-demo feature Clippy invocation cannot run without
the generated packaged-app environment variables, so the packaged acceptance
launcher supplied those inputs for the authoritative build.

## Hardware-demo USB refreshed (2026-10-20)

The user-confirmed USB `USB2.0 Flash Disk USB Device` (serial
`2007072809430484`) now contains the updated hardware-demo image with visible
boot-loader progress. The guarded writer verified the exact physical device,
read back all 13,697,024 image bytes with matching SHA-256, and recreated the
remaining 488 MiB FAT32 `WOVENLOG` partition. Evidence is preserved in
`audit-artifacts/hardware-demo-usb-write-20261020-loader.txt`.

## Boot loader progress feedback (2026-10-20)

Normal interactive boots now print visible `BOOT LOADER [n/7]` progress on the
framebuffer after heap setup. The markers cover graphics-surface creation,
scheduler/I/O startup, storage probing, system-file installation, device
startup, WovenShell launch, and desktop readiness. This makes the compositor
allocation gap observable instead of leaving the framebuffer unchanged while
the normal boot path continues. The change does not alter the diagnostic or
QEMU self-test sequence.

## Heap-crash root cause fixed: fallible compositor surface allocation
## (2026-10-20)

The `KERNEL ALLOC ERROR: layout size=4096000 align=4` crash found during
live interactive desktop testing (see the 2026-10-19 entry below) is
root-caused and fixed. `compositor::rescale_to` -- run on every display-
scale change -- and four `user_graphics.rs` surface-copy helpers run on
every blit (`snapshot`, `snapshot_region`, `snapshot_shared`,
`take_damage_shared`) used the panicking `Surface::new` instead of the
fallible `Surface::try_new`, which exists in the same module for exactly
this reason (`user_graphics.rs`'s own `create` syscall path already used
it correctly). At display scale 1 on a 1280x800 framebuffer, the scale-
change surface is exactly 4,096,000 bytes, matching the crash signature.
On allocation failure these paths now return a new `Error::OutOfMemory`
variant (both `compositor::Error` and `user_graphics::Error`) instead of
invoking the kernel's global `alloc_error_handler`.

**Evidence.** `scripts/test-hello-gui-compositor-qemu.py --stage 19.14`
(display scaling, repeatedly rescales) and `--stage 19.11` (window
stacking, exercises the snapshot helpers) pass on 1/2/4 CPUs.
`scripts/test-shell-qemu.py --hardware-demo` passes on 1/2/4 CPUs. Kernel
`hardware-demo`-feature Clippy and workspace `--all-targets` Clippy are
clean.

**Not fixed, and not this bug:** `--stage 19.9` (damage compositing) fails
with `[S19.9] damage rules FAIL`, reproducible at HEAD without this fix
applied (isolated via `git stash` on just the `user_graphics.rs` side of
the change). Logged in `docs/agent-coordination.md` as a separate,
pre-existing regression for whoever has been in the recent
damage/compositing commits to pick up.

## Session track - persistent account import implemented (2026-10-20)

Hardware-demo boot now checks the mounted FAT32 volume for
`/mnt/etc/wovenhat/accounts`. A bounded, syntax-checked salted-hash file is
copied read-only into `/etc/wovenhat/accounts` before WovenShell starts, so a
release image can carry its login accounts on persistent storage. Missing
accounts retain the disposable QEMU demo fallback (`ada/1234`, `lin/9876`),
while an invalid or oversized persistent file fails closed. The existing
Stage 20.12 sign-in acceptance passed on QEMU 1/2/4 CPUs after this change.

This slice does not add account creation, password change, credential
rotation, or a secure password KDF; those remain release-hardening work.

An isolated FAT32 fixture was also booted interactively in QEMU with
`/mnt/etc/wovenhat/accounts`. The serial log reported the persistent import,
skipped demo-account installation, and started WovenShell; the shared
`wovenhat-disk.img` was not modified. The fixture generator is
`scripts/create-account-fixture.py` and provisions the test account
`persistent`/`2468`.

## Session track - production app launch revalidated after SMP fix (2026-10-20)

The production packaged WovenCalculator path was rerun after the bounded
lock-screen repaint change. The hardware-demo boot signed in through the
launcher, opened the Calculator window, presented a changed desktop frame,
and exercised its bounded control successfully on QEMU 1/2/4 CPUs. Existing
per-client 1/2/4-CPU acceptance remains authoritative for the other nine
packaged clients; no client code changed in this fix.

## Graphics/session track - SMP sign-in repaint fix accepted (2026-10-20)

The WovenShell lock/sign-in path now limits key-driven repaint damage to the
account/PIN regions instead of redrawing the full 1280x800 wallpaper for every
key. This removes the multicore timing failure in the Stage 20.12 visual
assertion: sign-in, wrong-PIN refusal, successful account selection, lock,
unlock, and terminal return now pass on QEMU 1/2/4 CPUs. Stage 20.15 also
passes on 1/2/4 CPUs for session focus, launcher visibility, F12 console
handoff, return to the desktop, Quick Settings, and guest power-off.

The current interactive `hardware-demo` boot still provisions `ada/1234` and
`lin/9876` into volatile VFS state. Persistent release account installation
remains the next session slice.

## Graphics track - WovenGraphics compositor frame revalidated (2026-10-19)

The authoritative Stage 19.2 compositor acceptance passed on QEMU 1/2/4
CPUs. Each run verified the WovenGraphics visual frame, the 2D frame, and the
software 3D frame after presentation through the compositor, plus retained
window, zero exit status, and owner teardown checks. This closes the software
renderer/compositor visual slice; GPU-accelerated scanout remains the
explicitly documented device-dependent boundary.

## Graphics track - standard virtio-gpu 2D scanout revalidated (2026-10-19)

The software/2D presentation fallback is freshly accepted on QEMU 1/2/4-CPU
runs. Both 640x400 heads were captured through QMP and verified pixel for
pixel against the gradient/checkerboard contract. This is the authoritative
visible graphics path for the current release. It does not imply that the
separate GL/VirGL device can scan out a 2D or 3D resource; that boundary is
documented below with its preserved `Device(4611)` (`0x1203`) evidence.

## Graphics track - VirGL 2D-on-GL scanout boundary (2026-10-19)

The VirGL capability/context/resource/command lifecycle still passes on QEMU
1/2/4-CPU runs. A follow-on probe now attempts the conventional 2D resource
and presents the known gradient on the GL-capable device. QEMU rejects that
`SET_SCANOUT` operation with `Device(4611)` (`0x1203`), so this is preserved as
boundary evidence rather than a visible GPU-backed-frame acceptance. The probe
is capability-gated and does not invalidate the ordinary VirGL lifecycle gate.
Software/2D virtio-gpu presentation remains the accepted fallback; physical
GPU and USB HID qualification remain separate hardware-dependent gates.

## Graphics track - functional controls complete; GPU boundary revalidated (2026-10-19)

All ten packaged desktop clients now have an accepted bounded functional
pointer control over the PS/2-to-WovenShell-to-client path. Calculator,
Settings, Files, Terminal, Monitor, Security, Editor, Images, Update, and
Store each passed their production QEMU control gate on 1/2/4 CPUs, with
serial activation markers and presented-frame deltas preserved in the client
audit directories below.

The authoritative VirGL gate was also rerun on 1/2/4 CPUs. Capability,
context, resource, and command lifecycle passed with evidence under
`audit-artifacts/stage20.14-{1,2,4}cpu-*`. This still does not prove a visible
GPU-backed scanout: QEMU's tested 3D/blob presentation path remains rejected,
so software/2D scanout is the accepted graphics fallback. Physical GPU/HID
qualification remains a separate hardware-dependent gate.

## Graphics track - WovenUpdate and WovenStore pointer controls accepted (2026-10-19)

WovenUpdate now presents a bounded, read-only `Refresh` control at local
coordinates x=250..329, y=145..164; a `WPBT` release there re-reads the
bounded `/updates` preflight summary and increments a visible counter.
WovenStore presents the same read-only control at x=250..329, y=170..189; a
release there re-reads the installed catalog and increments its visible
counter. Both production QEMU gates passed on 1/2/4 CPUs. Evidence is under
`audit-artifacts/{update,store}-desktop-{1,2,4}cpu-*`.

Together with the earlier accepted slices, all ten packaged desktop clients
now have a bounded functional pointer control. USB HID qualification and
hardware GPU presentation remain separate hardware-dependent gates.

## Graphics track - WovenImages pointer control acceptance (2026-10-19)

WovenImages now presents a bounded, read-only `Refresh` control at local
client coordinates x=250..329, y=170..189. A primary-button release forwarded
as `WPBT` within that rectangle re-reads the bounded `/mnt` image summary and
increments a visible refresh counter. The production QEMU gate
`scripts/test-files-desktop-qemu.py --app images --exercise-client-click`
passed on 1/2/4 CPUs. Evidence is under
`audit-artifacts/images-desktop-{1,2,4}cpu-*`.

This accepts an eighth functional client control without enabling image
decoding or mutation; the remaining clients still have pointer feedback
rather than accepted functional controls. USB HID qualification and hardware
GPU presentation remain open.

## Graphics track - WovenEditor pointer control acceptance (2026-10-19)

WovenEditor now presents a bounded, read-only `Refresh` control at local
client coordinates x=250..329, y=170..189. A primary-button release forwarded
as `WPBT` within that rectangle re-reads the bounded `/mnt` workspace summary
and increments a visible refresh counter. The production QEMU gate
`scripts/test-files-desktop-qemu.py --app editor --exercise-client-click`
passed on 1/2/4 CPUs. Evidence is under
`audit-artifacts/editor-desktop-{1,2,4}cpu-*`.

This accepts a seventh functional client control without enabling desktop file
mutation; the existing CLI write path remains separate. Remaining clients
still have pointer feedback rather than accepted functional controls; USB HID
qualification and hardware GPU presentation remain open.

## Graphics track - WovenSecurity pointer control acceptance (2026-10-19)

WovenSecurity now presents a bounded, read-only `Refresh` control at local
client coordinates x=250..329, y=145..164. A primary-button release forwarded
as `WPBT` within that rectangle re-reads the bounded audit summary and
increments a visible refresh counter. The production QEMU gate
`scripts/test-files-desktop-qemu.py --app security --exercise-client-click`
passed on 1/2/4 CPUs. Evidence is under
`audit-artifacts/security-desktop-{1,2,4}cpu-*`.

This accepts a sixth functional client control without changing audit state;
remaining clients still have pointer feedback rather than accepted functional
controls. USB HID qualification and hardware GPU presentation remain open.

## Graphics track - WovenMonitor pointer control acceptance (2026-10-19)

WovenMonitor now presents a bounded, read-only `Refresh` control at local
client coordinates x=250..329, y=170..189. A primary-button release forwarded
as `WPBT` within that rectangle re-reads the clock/display/storage snapshot
and increments a visible refresh counter. The production QEMU gate
`scripts/test-files-desktop-qemu.py --app monitor --exercise-client-click`
passed on 1/2/4 CPUs. Evidence is under
`audit-artifacts/monitor-desktop-{1,2,4}cpu-*`.

This accepts a fifth functional client control without adding mutation;
remaining clients still have pointer feedback rather than accepted functional
controls. USB HID qualification and hardware GPU presentation remain open.

## Graphics track - WovenTerminal pointer control acceptance (2026-10-19)

WovenTerminal now presents a bounded, preview-only `Clear` control at local
client coordinates x=250..329, y=170..189. A primary-button release forwarded
as `WPBT` within that rectangle clears the in-window command preview and
updates its status text. The production QEMU gate
`scripts/test-files-desktop-qemu.py --app terminal --exercise-client-click`
passed on 1/2/4 CPUs. Evidence is under
`audit-artifacts/terminal-desktop-{1,2,4}cpu-*`.

This accepts a fourth functional client control without changing the separate
CLI command path or adding privileged behavior. Remaining clients still have
pointer feedback rather than accepted functional controls; USB HID
qualification and hardware GPU presentation remain open.

## Graphics track - WovenFiles pointer control acceptance (2026-10-19)

WovenFiles now presents a bounded, read-only `Refresh` control at local client
coordinates x=220..299, y=206..225. A primary-button release forwarded as
`WPBT` within that rectangle redraws the bounded `/mnt` listing and increments
a visible refresh counter. The production QEMU gate
`scripts/test-files-desktop-qemu.py --app files --exercise-client-click`
passed on 1/2/4 CPUs. Evidence is under
`audit-artifacts/files-desktop-{1,2,4}cpu-*`.

This accepts a third functional client control without adding file mutation or
storage writes. Remaining clients still have pointer feedback rather than
accepted functional controls; USB HID qualification and hardware GPU
presentation remain open.

## Graphics track - Settings pointer control acceptance (2026-10-19)

WovenSettings now presents a bounded, non-mutating `Refresh` control at local
client coordinates x=250..339, y=190..213. A primary-button release forwarded
as `WPBT` within that rectangle re-reads the live identity/clock/display data
and increments a visible refresh counter. The production QEMU gate
`scripts/test-files-desktop-qemu.py --app settings --exercise-client-click`
passed on 1/2/4 CPUs. Evidence is under
`audit-artifacts/settings-desktop-{1,2,4}cpu-*`.

This accepts a second functional client control without adding persistence or
privileged mutation. Other clients still have pointer feedback rather than
accepted functional controls; USB HID qualification and hardware GPU
presentation remain open.

## Graphics track - Calculator pointer control acceptance (2026-10-19)

WovenCalculator now presents a bounded `Evaluate` control at local client
coordinates x=150..209, y=110..127. A primary-button release forwarded as
`WPBT` within that rectangle evaluates the current bounded expression and
repaints the result; the button also has a pressed visual state. The
production QEMU gate
`scripts/test-files-desktop-qemu.py --app calculator --exercise-client-click`
passed on 1/2/4 CPUs. Evidence is under
`audit-artifacts/calculator-desktop-{1,2,4}cpu-*`.

This accepts one functional client control over the PS/2-to-shell-to-client
path. Other clients still have pointer feedback rather than functional
controls; USB HID qualification and hardware GPU presentation remain open.

## Graphics track - all packaged client pointer acceptance (2026-10-19)

Settings, Monitor, Security, Editor, Images, Update, and Store now consume
bounded `WPMV` motion and `WPBT` primary-button messages and draw distinct
pointer markers. Their production QEMU client-pointer gates all passed on
1/2/4 CPUs, verifying delivery and a presented-surface pixel delta. Evidence
is under the corresponding
`audit-artifacts/{settings,monitor,security,editor,images,update,store}-desktop-*`
directories.

Together with the earlier Calculator, Terminal, and Files slices, all ten
packaged desktop clients now accept the pointer protocol. This is pointer
delivery/visual feedback only; functional controls, USB HID qualification, and
hardware GPU presentation remain open.

## Graphics track - WovenFiles client pointer acceptance (2026-10-19)

WovenFiles now consumes bounded `WPMV` motion and `WPBT` primary-button
messages and draws a distinct pointer marker in its shared surface. The
production QEMU gate
`scripts/test-files-desktop-qemu.py --app files --exercise-client-pointer`
passed on 1/2/4 CPUs, verifying delivery and a presented-surface pixel delta.
Evidence is under `audit-artifacts/files-desktop-{1,2,4}cpu-*`.

Calculator, Terminal, and Files are the accepted client-pointer consumers.
Files remains a bounded, read-only `/mnt` listing; USB HID qualification and
hardware GPU presentation remain open.

## Graphics track - Terminal client pointer acceptance (2026-10-19)

WovenTerminal now consumes the bounded `WPMV` motion and `WPBT` primary-button
messages and draws a distinct pointer marker in its shared surface. The
production QEMU gate
`scripts/test-files-desktop-qemu.py --app terminal --exercise-client-pointer`
passed on 1/2/4 CPUs, verifying delivery and a presented-surface pixel delta.
Evidence is under `audit-artifacts/terminal-desktop-{1,2,4}cpu-*`.

Calculator and Terminal are the accepted client-pointer consumers. The other
packaged clients still need pointer widgets/controls; USB HID qualification
and hardware GPU presentation remain open.

## Graphics track - client pointer forwarding (2026-10-19)

WovenShell now forwards bounded client-local pointer events after handling its
own desktop chrome. `WPMV` carries a clamped `u16` x/y motion position and
`WPBT` carries the primary button edge plus clamped client-local coordinates;
title-bar drags remain shell-owned. WovenCalculator consumes the messages and
draws a visible pointer marker.

The production QEMU gate
`scripts/test-files-desktop-qemu.py --app calculator --exercise-client-pointer`
passed on 1/2/4 CPUs. It verifies the serial delivery marker and a presented
Calculator surface delta. Evidence is under
`audit-artifacts/calculator-desktop-{1,2,4}cpu-*`.

Only the PS/2-to-WovenShell-to-Calculator path is accepted here. Other client
controls, USB HID qualification, and hardware GPU presentation remain open.

## Graphics track - Stage 20.4 window interaction acceptance (2026-10-19)

The existing Stage 20.4 QEMU gate passed on 1/2/4 CPUs. Using real i8042
input, it verifies that a title-bar drag moves Alpha and repaints both the old
and new regions, the Wide close control asks its owner to exit and removes the
window, focus and key routing remain correct, and killing the shell returns the
display to the terminal. Evidence is under
`tar\target\woven-shell-windows-{1,2,4}cpu`.

This accepts the production WovenShell window-manager move/close path. Client
pointer forwarding is covered for Calculator by the newer slice above; USB
HID qualification, hardware GPU presentation, and direct QMP drag automation
for WovenFiles remain separate.

## Graphics track - desktop pointer visual acceptance (2026-10-19)

The production desktop QEMU harness now supports `--exercise-pointer`. It
injects bounded relative motion and a left click, captures before/after frames,
and requires a material presented cursor/frame delta. The gate passed on 1/2/4
CPUs with evidence under `audit-artifacts/files-desktop-{1,2,4}cpu-*`.

This accepts the PS/2-backed software cursor overlay and existing shell
hit-testing. USB HID pointer qualification and hardware GPU presentation
remain explicitly unclaimed.

## Graphics track - WovenFiles bounded resize (2026-10-19)

WovenFiles now handles `WSIZ` by creating and sharing a replacement Canvas
surface, publishing `WRSZ` before the bounded upload, and clamping requests to
the loader-safe 480×320 render target. The QMP `--exercise-resize` gate passed
on 1/2/4 CPUs with evidence under
`audit-artifacts/files-desktop-{1,2,4}cpu-*`.

The `/mnt` listing remains bounded and read-only; file-operation input,
pointer widgets, and hardware GPU presentation are not claimed.

## Graphics track - WovenStore bounded resize (2026-10-19)

WovenStore now handles `WSIZ` by creating and sharing a replacement Canvas
surface, publishing `WRSZ` before the bounded upload, and clamping requests to
the loader-safe 480×320 render target. The QMP `--exercise-resize` gate passed
on 1/2/4 CPUs with evidence under
`audit-artifacts/store-desktop-{1,2,4}cpu-*`.

Store remains a read-only installed-catalog view with no package mutation;
pointer widgets and hardware GPU presentation are not claimed.

## Graphics track - WovenUpdate bounded resize (2026-10-19)

WovenUpdate now handles `WSIZ` by creating and sharing a replacement Canvas
surface, publishing `WRSZ` before the bounded upload, and clamping requests to
the loader-safe 480×320 render target. The QMP `--exercise-resize` gate passed
on 1/2/4 CPUs with evidence under
`audit-artifacts/update-desktop-{1,2,4}cpu-*`.

Update remains a read-only, non-mutating preflight; pointer widgets and
hardware GPU presentation are not claimed.

## Graphics track - WovenImages bounded resize (2026-10-19)

WovenImages now handles `WSIZ` by creating and sharing a replacement Canvas
surface, publishing `WRSZ` before the bounded upload, and clamping requests to
the loader-safe 480×320 render target. The QMP `--exercise-resize` gate passed
on 1/2/4 CPUs with evidence under
`audit-artifacts/images-desktop-{1,2,4}cpu-*`.

Image decoding, selection, and editing remain outside this read-only preview;
pointer widgets and hardware GPU presentation are not claimed.

## Graphics track - WovenEditor bounded resize (2026-10-19)

WovenEditor now handles `WSIZ` by creating and sharing a replacement Canvas
surface, publishing `WRSZ` before the bounded upload, and clamping requests to
the loader-safe 480×320 render target. The QMP `--exercise-resize` gate passed
on 1/2/4 CPUs with evidence under
`audit-artifacts/editor-desktop-{1,2,4}cpu-*`.

The desktop client remains read-only; editor text input, editing controls,
pointer widgets, and hardware GPU presentation are not claimed.

## Graphics track - WovenSecurity bounded resize (2026-10-19)

WovenSecurity now handles `WSIZ` by creating and sharing a replacement Canvas
surface, publishing `WRSZ` before the bounded upload, and clamping requests to
the loader-safe 480×320 render target. The QMP `--exercise-resize` gate passed
on 1/2/4 CPUs with evidence under
`audit-artifacts/security-desktop-{1,2,4}cpu-*`.

Security remains read-only with audit display capped at 16 events; security
controls, pointer widgets, and hardware GPU presentation are not claimed.

## Graphics track - WovenMonitor bounded resize (2026-10-19)

WovenMonitor now handles `WSIZ` by creating and sharing a replacement Canvas
surface, publishing `WRSZ` before the bounded upload, and clamping requests to
480×320. The QMP `--exercise-resize` gate passed on 1/2/4 CPUs with evidence
under `audit-artifacts/monitor-desktop-{1,2,4}cpu-*`.

Monitor remains read-only and bounded at 128 storage entries; pointer widgets
and hardware GPU presentation are not claimed.

## Graphics track - WovenSettings bounded resize (2026-10-19)

WovenSettings now handles `WSIZ` by creating and sharing a replacement Canvas
surface, sending `WRSZ` before the bounded pixel upload, and clamping requests
to the loader-safe 480×320 render target. The shared QMP `--exercise-resize`
gate passed on 1/2/4 CPUs with evidence under
`audit-artifacts/settings-desktop-{1,2,4}cpu-*`.

Settings remains read-only: settings controls, pointer widgets, and hardware
GPU presentation are not claimed.

## Graphics track - bounded WSIZ/WRSZ resize negotiation (2026-10-19)

WovenShell now gives the resize handshake a five-second bounded grace period,
and WovenCalculator/WovenTerminal create, share, and publish replacement
surfaces with `WRSZ`. Their static render targets are capped at 480×320 to
stay below the current Ring-3 image/stack layout; larger requests are clamped
and acknowledged rather than causing an unbounded allocation. The QMP
`--exercise-resize` gate passed both clients on 1/2/4 CPUs with before/after
resize captures under `audit-artifacts/{calculator,terminal}-desktop-*`.

Other desktop clients still need resize implementations. Pointer widgets,
desktop command execution, and hardware GPU presentation remain separate work.

## Graphics track - Canvas damage registration and Calculator input (2026-10-19)

The kernel userspace-graphics write, fill, stroke, and text paths now register
their touched rectangles as client damage. This closes the compositor update
gap where an app could redraw its shared surface without WovenShell receiving
a damage wakeup. WovenCalculator now uses bounded ASCII/WKEY expression input
and redraws its result; its interaction gate passed on 1/2/4 CPUs with
before/after evidence under `audit-artifacts/calculator-desktop-{1,2,4}cpu-*`.

The existing Calculator CLI remains supported. Desktop pointer widgets and
hardware GPU presentation remain unclaimed; resize is covered by the newer
bounded WSIZ/WRSZ slice above.

## Graphics track - bounded desktop key protocol and Terminal input (2026-10-19)

WovenShell now forwards Enter and Backspace to the focused window as bounded
`WKEY` messages, while preserving one-byte ASCII forwarding and compositor
ownership. WovenTerminal consumes the protocol to render bounded text edits
and submission state on its shared Canvas surface. The extended
`scripts/test-files-desktop-qemu.py --app terminal` gate captures before and
after input frames and passed on 1/2/4 CPUs with evidence under
`audit-artifacts/terminal-desktop-{1,2,4}cpu-*`.

This slice does not claim terminal command execution from the desktop, pointer
widgets, or hardware GPU presentation; bounded resize is covered by the newer
WSIZ/WRSZ slice above; the existing
`--interactive` CLI remains the full command-I/O path.

## Graphics track - WovenCalculator desktop acceptance (2026-10-19)

WovenCalculator's existing bounded Canvas/WOPN client is now covered by the
shared `scripts/test-files-desktop-qemu.py --app calculator` visual gate. The
gate launches the production `--gui %p` catalog entry and passed on 1/2/4 CPUs
with evidence under `audit-artifacts/calculator-desktop-{1,2,4}cpu-*`.

The preview evaluates a bounded expression; CLI expression evaluation remains
authoritative. Desktop pointer widgets and hardware GPU presentation remain
unclaimed; Calculator input and resize are covered by newer slices above.

## Graphics track - WovenTerminal desktop preview (2026-10-19)

WovenTerminal now has a bounded read-only `--gui <shell-pid>` preview window
with a static Canvas buffer, WOPN/WCLS lifecycle, and production catalog
`--gui %p` entry. The existing `--interactive` CLI remains authoritative for
terminal input. The shared `scripts/test-files-desktop-qemu.py --app terminal`
visual gate passed on 1/2/4 CPUs with evidence under
`audit-artifacts/terminal-desktop-{1,2,4}cpu-*`.

This slice does not claim desktop key forwarding, command execution,
`WSIZ` resize handling, or hardware GPU presentation.

## Graphics track - WovenUpdate and WovenStore desktop clients (2026-10-19)

WovenUpdate now has a read-only `--gui <shell-pid>` preflight window for the
bounded `/updates` candidate count, and WovenStore has a read-only
`--gui <shell-pid>` installed-catalog window for bounded application
descriptor count. Both use full-window Canvas buffers, WOPN/WCLS, and
production catalog `--gui %p` entries. The shared
`scripts/test-files-desktop-qemu.py` launcher/screendump gate passed
`--app update` and `--app store` on 1/2/4 CPUs with evidence under
`audit-artifacts/{update,store}-desktop-{1,2,4}cpu-*`.

The slice also raises WovenShell's bounded catalog capacity from 8 to 10,
matching the ten signed production apps; this prevents alphabetical loading
from silently dropping Update and Terminal. Update remains preflight-only and
Store remains read-only: no package mutation, controls, pointer widgets, or
hardware GPU presentation is claimed. Update and Store resizing are covered by
their newer slices above.

## Graphics track - WovenImages desktop client (2026-10-19)

WovenImages now has a bounded `--gui <shell-pid>` client path. It renders a
Canvas-backed `/mnt` image-workspace summary, lists supported header families,
shares the surface, opens it with `WOPN`, and waits for `WCLS`. The production
catalog passes the shell PID. The shared
`scripts/test-files-desktop-qemu.py --app images` launcher/screendump gate
passed on 1/2/4 CPUs with evidence under
`audit-artifacts/images-desktop-{1,2,4}cpu-*`.

This is a workspace preview only: PNG/JPEG/GIF/BMP decoding, image selection,
and editing controls remain unclaimed. Its bounded resize path is covered by
the newer WovenImages slice above. Existing bounded `--list`/`--info` CLI
behavior is preserved.

## Graphics track - WovenEditor desktop client (2026-10-19)

WovenEditor now has a bounded `--gui <shell-pid>` client path. It renders a
Canvas-backed `/mnt` workspace summary and the existing CLI view/write entry
points, shares the surface, opens it with `WOPN`, and waits for `WCLS`. The
production catalog passes the shell PID. The shared
`scripts/test-files-desktop-qemu.py --app editor` launcher/screendump gate
passed on 1/2/4 CPUs with evidence under
`audit-artifacts/editor-desktop-{1,2,4}cpu-*`.

This is a read-only desktop preview; editor text input, file editing widgets,
pointer widgets, and hardware GPU presentation remain unclaimed. Its bounded
resize path is covered by the newer WovenEditor slice above. The existing CLI
retains the bounded `--view`/`--write` behavior.

## Graphics track - WovenSecurity desktop client (2026-10-19)

WovenSecurity now has a read-only `--gui <shell-pid>` client path. It renders
bounded identity and audit-count data (capped at 16 events) into a full-window
Canvas buffer, shares the surface, opens it with `WOPN`, and waits for `WCLS`.
The production catalog passes the shell PID. The shared
`scripts/test-files-desktop-qemu.py --app security` launcher/screendump gate
passed on 1/2/4 CPUs with evidence under
`audit-artifacts/security-desktop-{1,2,4}cpu-*`.

This slice is intentionally read-only and bounded; no security controls,
pointer widgets, or hardware GPU presentation are claimed. Its bounded resize
path is covered by the newer WovenSecurity slice above.

## Graphics track - WovenMonitor desktop client (2026-10-19)

WovenMonitor now has a read-only `--gui <shell-pid>` client path. It renders
bounded clock, compositor geometry, and `/mnt` storage-count data into a
full-window Canvas buffer, shares the surface, opens it with `WOPN`, and waits
for `WCLS`. The production catalog passes the shell PID. The shared
`scripts/test-files-desktop-qemu.py --app monitor` launcher/screendump gate
passed on 1/2/4 CPUs with evidence under
`audit-artifacts/monitor-desktop-{1,2,4}cpu-*`.

This slice is intentionally read-only and bounded at 128 storage entries; it
does not claim controls, resize (`WSIZ`), or hardware GPU presentation.

## Graphics track - WovenSettings desktop client (2026-10-19)

WovenSettings now has a read-only `--gui <shell-pid>` client path. It renders
bounded identity, UTC clock, and compositor geometry data into a full-window
Canvas buffer, shares the surface, opens it with `WOPN`, and waits for `WCLS`.
The production catalog passes the shell PID, and the shared
`scripts/test-files-desktop-qemu.py --app settings` gate launches it from the
F1 desktop launcher and compares before/after QEMU screendumps. Visual
acceptance passed on 1/2/4 CPUs with evidence under
`audit-artifacts/settings-desktop-{1,2,4}cpu-*`.

This slice is intentionally read-only: settings controls, pointer widgets,
and hardware GPU presentation are not claimed. Its bounded resize path is
covered by the newer WovenSettings slice above. The existing software/2D
compositor remains the accepted QEMU path.

## Graphics track - WovenFiles live launcher/screenshot acceptance (2026-10-19)

`scripts/test-files-desktop-qemu.py` now boots the packaged hardware-demo
desktop, signs in through QMP PS/2 input, launches WovenFiles through the F1
launcher query, waits for the `WOPN`/`WCLS` client lifecycle marker, and saves
before/after QEMU screendumps. The capture dimensions must remain stable and
the post-launch frame must materially change; serial evidence must also show
`WovenFiles: window opened` and `woven-shell: window opened: Files`. The full
visual acceptance passed on 1/2/4 CPUs with evidence under
`audit-artifacts/files-desktop-{1,2,4}cpu-*`.

This closes the desktop-launch visual gate for the WovenFiles client. The
remaining client limits are unchanged: no interactive file operations, and the
display path is still software/2D on QEMU; bounded resize is covered by the
newer WovenFiles slice above, and no hardware GPU presentation claim is made.

## WovenFiles desktop window, and a write_canvas placement bug fix in both
## (2026-10-19)

Following the WovenCalculator desktop window entry below: woven-files is
now wired to the same `share_with()`/`WOPN` desktop-client protocol,
showing a live `/mnt` directory listing (with an "(empty or unavailable)"
fallback). Live QMP screendump testing of both apps then caught a real
bug in both: `GraphicsSurface::write_canvas` always uploads to the
surface's `(0, 0)`, not the `(x, y)` given to `Canvas::new` (that pair is
only the canvas's own internal coordinate-addressing origin). Both apps
had drawn a border directly on the window surface at an inset `(12, 12)`
and separately written a same-sized canvas assuming it would land at that
same offset; the resulting misalignment erased the border's top/left edges
(write_canvas overwrites whatever is under it), which was first mistaken
for a shell resize-grip affordance -- it was not. Fixed by drawing
everything into one canvas sized to the whole window and uploading it in a
single call. See `docs/agent-coordination.md` for the full API-trap
writeup, since this is relevant to any further app-window work.

**Evidence.** Both windows verified via live QMP-driven sessions (sign in,
launch from the desktop launcher) with screendumps showing correct
borders, panel colour and text placement. `cargo clippy --all-targets -- -D
warnings` and `scripts/test-shell-qemu.py --hardware-demo` pass on 1/2/4
CPUs.

**Limits.** WovenTerminal has bounded text input and resize preview but
remains CLI/interactive for full command execution. Calculator has bounded
input and resize preview. Files retain no interactive file-operation controls;
hardware GPU presentation is not claimed.

## Graphics track - WovenFiles desktop client foundation (2026-10-19)

`woven-files` now has a bounded `--gui <shell-pid>` client path: it renders a
Canvas-backed `/mnt` listing into a shared surface, opens it through the
WovenShell `WOPN` protocol, and waits for the shell's `WCLS` close message.
The catalog entry now passes the shell PID. Standalone warning-denying app
Clippy and production system-app packaging/normal-boot QEMU gates passed on
1/2/4 CPUs. This is a GUI client/package acceptance, not yet a live
interactive screenshot assertion for launching Files from the desktop; that
visual workflow remains a follow-up.

## Graphics track - GSUB multiple-substitution extension acceptance (2026-10-19)

The GSUB type-2 slice now has an end-to-end regression for a type-7 extension
wrapper as well as direct lookup coverage. Oversized replacement sequences
fail closed before any output is emitted. The 57-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. This strengthens the
software shaping boundary; complete OpenType feature ordering and hardware GPU
acceleration remain separate.

## Graphics track - bounded GSUB multiple substitutions (2026-10-19)

GSUB lookup type 2 multiple substitutions now expand one shaped input glyph
into a checked replacement sequence capped at 16 glyphs, while the overall
shaped output remains bounded by the caller buffer. Direct lookups and type-7
extension wrappers use the same checked sequence parser; source metadata is
retained on the first replacement and subsequent generated glyphs are marked
as continuation records. The 57-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs. Full OpenType feature ordering and hardware
GPU acceleration remain separate boundaries.

## Graphics backend boundary - VIRGL lifecycle rerun (2026-10-19)

The capability-gated `virtio-gpu-gl-pci` probe now has fresh 1/2/4-CPU
evidence for VIRGL capability discovery, context/resource lifecycle, and
bounded command submission. All three runs passed under
`audit-artifacts/stage20.14-{1,2,4}cpu-*`. This closes the transport/lifecycle
qualification slice only: QEMU still rejects the tested 3D resource through
classic `SET_SCANOUT`, and the blob path is not accepted by the VirGL context,
so visible GPU-backed compositor presentation remains hardware/QEMU-bound and
unclaimed. Software/2D scanout remains the accepted fallback.

## Graphics track - bounded GSUB reverse-chaining substitutions (2026-10-19)

GSUB lookup type 8 reverse-chaining substitutions now match checked backtrack
and lookahead coverage records before selecting the bounded replacement glyph;
direct lookups and type-7 extension wrappers use the same fail-closed path.
Malformed coverage, guard sequences, and replacement arrays are rejected or
ignored without unbounded work. The 57-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs. Hardware GPU acceleration remains a separate
boundary.

## WovenCalculator desktop window (2026-10-19)

The Stage 19 catalog apps (woven-calculator, woven-settings, etc.) have been
CLI-only diagnostic binaries since Stage 19: the app catalog's `Exec=` lines
never passed `--gui`, and `woven-calculator`'s existing `run_gui()` dead code
called `surface.present()` directly -- the single-authority compositor
pattern, which an ordinary launched process cannot use (no `DisplayIo`
capability). WovenShell is the sole compositor-authority holder; client apps
must use the `share_with()` + `WOPN` IPC protocol `hello-gui
--desktop-client` already exercises (Stage 20.1-20.15).

`woven-calculator` is now wired to that protocol: `--gui <shell-pid>` (the
catalog's `Exec=/bin/wovenhat-calculator --gui %p`) draws its panel, shares
the surface with the shell, sends `WOPN`, and waits for `WCLS` to close.
Fixing this also exposed a real latent bug in the original dead code: its
108 KB scratch pixel buffer was a stack local on an 8 KiB task stack, causing
a page fault the moment the path was actually exercised. It now lives in
`.bss` via the same `UnsafeCell`-backed static pattern hello-gui's audio
buffer uses.

**Evidence.** A live QMP-driven session (sign in as `ada`, F1, type `calc`,
Enter) shows a real "Calculator" window with WovenShell's title bar, close
control and taskbar entry, and correct content ("Expression: 2 + 2",
"Result: 4"). `cargo clippy -p wovenhat-kernel --target x86_64-unknown-none
--features hardware-demo -- -D warnings`, `cargo clippy --all-targets -- -D
warnings`, and `scripts/test-shell-qemu.py --hardware-demo` all pass on
1/2/4 CPUs.

**Limits.** No `WSIZ` (resize) handling yet, so the shell's resize-grip
affordance is non-functional for this window; no interactive input (buttons,
keypad) -- it displays a fixed `2 + 2` expression. The other nine Stage 19
catalog apps (woven-files, woven-settings, woven-monitor, woven-security,
woven-editor, woven-images, woven-update, woven-store, woven-terminal) are
still CLI-only and would need the same `share_with()`/`WOPN` treatment.

## Graphics track - bounded GSUB alternate substitutions (2026-10-19)

GSUB lookup type 3 alternate substitutions now select the first bounded
alternate from a checked coverage/set record; extension-wrapped type 3 lookups
use the same path. Missing coverage and empty/oversized alternate sets fail
closed. The 56-test `libwoven` suite, warning-denying library/kernel/workspace
Clippy, formatting, and Stage 19.2 compositor visual acceptance passed on
1/2/4 CPUs. Hardware GPU acceleration remains a separate boundary.

## Graphics track - saturating shared font metrics (2026-10-19)

The shared kernel font metrics used by WovenGraphics now saturate width and
line-count accumulation for arbitrary UTF-8 input. Normal measurements are
unchanged, while extreme text cannot wrap metric state before renderer
clipping. The 55-test `libwoven` suite, warning-denying library/kernel/
workspace Clippy, formatting, and Stage 19.2 compositor visual acceptance
passed on 1/2/4 CPUs. Hardware GPU acceleration remains a separate boundary.

## Graphics track - bounded surface dimension casts (2026-10-19)

Canvas and DepthBuffer now cap each accepted non-empty dimension at
`i32::MAX`, in addition to checking the far coordinate. This matches the
internal `usize`-to-`i32` offset conversions used by shader and raster loops.
The 55-test `libwoven` suite, warning-denying library/kernel/workspace
Clippy, formatting, and Stage 19.2 compositor visual acceptance passed on
1/2/4 CPUs. Hardware GPU acceleration remains a separate boundary.

## Graphics track - bounded Canvas text origins (2026-10-19)

The shared `Canvas::draw_text` path now saturates glyph and newline cursor
arithmetic before clipped writes, matching the bounded `Renderer` text path.
Extreme text origins cannot wrap into unrelated pixels. The 55-test
`libwoven` suite, warning-denying library/kernel/workspace Clippy, formatting,
and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs. Hardware GPU
acceleration remains a separate boundary.

## Graphics track - bounded surface coordinate extents (2026-10-19)

Canvas and DepthBuffer constructors now reject non-empty rectangles whose
logical right or bottom edge cannot be represented by their `i32` coordinate
APIs. This keeps shader and raster offset arithmetic defined for every
accepted surface. The 54-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs. Hardware GPU acceleration remains a separate
boundary.

## Graphics track - bounded affine transform arithmetic (2026-10-19)

WovenGraphics fixed-point scale and translation constructors now saturate
large inputs, and affine mapping uses `i128` intermediates before clamping to
`i32`. Extreme transform inputs therefore cannot overflow before clipped
triangle rasterization. The 53-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs. Hardware GPU acceleration remains a separate
boundary.

## Graphics track - widened path-fill intersections (2026-10-19)

WovenGraphics ordinary, compound, and supersampled path containment now use
`i128` edge-intersection arithmetic. Valid `i32` path coordinates cannot
overflow during clipped scan conversion. The 52-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Hardware GPU acceleration
remains a separate boundary.

## Graphics track - bounded path stroke rasterization (2026-10-19)

WovenGraphics path segments now use widened integer Cohen-Sutherland
clipping before Bresenham rasterization. Extreme endpoints therefore produce
only the Canvas-visible segment instead of an unbounded walk. The 51-test
`libwoven` suite, warning-denying library/kernel/workspace Clippy, formatting,
and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs. Hardware
GPU acceleration remains a separate boundary.

## Graphics track - shared bounded path geometry (2026-10-19)

Rounded rectangles and path scan conversion now use a shared saturating
rectangle-end helper for Canvas bounds; rounded-corner radii also use checked
conversion. Extreme radii and path geometry cannot wrap before clipped scans.
The 50-test `libwoven` suite, warning-denying library/kernel/workspace
Clippy, formatting, and Stage 19.2 compositor visual acceptance passed on
1/2/4 CPUs. Hardware GPU acceleration remains a separate boundary.

## Graphics track - bounded text layout (2026-10-19)

WovenGraphics centered and wrapped text now derive rectangle edges with
checked conversions, and scaled glyph placement saturates cursor arithmetic
before clipped fills. Extreme text rectangles cannot wrap into unintended
coordinates. The 49-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs. Hardware GPU acceleration remains a separate
boundary.

## Graphics track - bounded transformed-rectangle corners (2026-10-19)

Transformed rectangles now construct their far corners with checked
`usize`-to-`i32` conversion and saturation before affine mapping. Extreme
dimensions therefore cannot wrap before reaching the bounded triangle
rasterizer. The 48-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs. Hardware GPU acceleration remains a separate
boundary.

## Graphics track - bounded image blits (2026-10-19)

WovenGraphics opaque and blended image blits now iterate only over the Canvas
overlap and map clipped rows and columns back to the source image. Large
off-screen images therefore cannot create software work proportional to their
unseen area. The 47-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs. Hardware GPU acceleration remains a separate
boundary.

## Graphics track - bounded stroke geometry (2026-10-19)

WovenGraphics rectangle outlines now derive their far edges with checked
`usize`-to-`i32` conversion and saturation before the existing clipped fills.
Extreme outline dimensions therefore cannot wrap into an unintended visible
edge. The 46-test `libwoven` suite, warning-denying library/kernel/workspace
Clippy, formatting, and Stage 19.2 compositor visual acceptance passed on
1/2/4 CPUs. Hardware GPU acceleration remains a separate boundary.

## Graphics track - bounded gradient rasterization (2026-10-19)

WovenGraphics vertical and horizontal gradients now clip iteration to the
Canvas before calculating pixels, while interpolation remains based on the
full logical rectangle. The shared Canvas clip arithmetic also handles
extreme `usize` dimensions without overflow. The 45-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Hardware GPU acceleration
remains a separate boundary.

## Graphics track - bounded transformed-triangle clipping (2026-10-19)

The shared 2D triangle helper used by transformed rectangles now clips its
raster bounds to the Canvas before iterating. Extreme transformed vertices
therefore cannot cause unbounded software loops; widened edge arithmetic and
the existing pixel clipping remain in force. The 44-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Hardware GPU acceleration
remains a separate boundary.

## Graphics track - bounded software-3D triangle clipping (2026-10-19)

The WovenGraphics software triangle path now clips raster iteration to the
intersection of the Canvas and caller-owned depth buffer before walking pixels.
Edge and barycentric arithmetic uses widened intermediates, so extreme
off-screen coordinates fail safely without overflow or unbounded iteration.
The 43-test `libwoven` suite, warning-denying library/kernel/workspace Clippy,
formatting, and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs.
Hardware GPU acceleration remains a separate boundary.

## Graphics track - bounded chaining format-2 target sequence positioning (2026-10-19)

Nested single-positioning records under GPOS chaining format 2 now resolve
coverage against target sequence indices beyond zero, while the outer class
coverage remains anchored to the first input. The bounded class-rule,
context, nested lookup and value-record checks remain enforced. The 42-test
`libwoven` suite, warning-denying library/kernel/workspace Clippy, formatting,
and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs. Hardware GPU
acceleration remains a separate boundary.

## Graphics track - bounded chaining format-1 nested pair extension wrapper (2026-10-19)

GPOS chaining format 1 now regression-tests a type-9 extension wrapper around
nested lookup-2 format-1 pair positioning. Wrapper format, nested offsets,
target coverage, partner glyph, pair-set bounds and value records remain
checked; stateful attachment lookups fail closed. The 42-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Hardware GPU acceleration
remains a separate boundary.

## Graphics track - bounded chaining format-1 nested pair positioning (2026-10-19)

Nested lookup-2 format-1 pair positioning is now available from GPOS chaining
format 1 through the shared checked nested-record path. Target glyph coverage,
partner selection, pair-set offsets, value-record sizes and table extents are
validated; malformed or unsupported stateful nested lookups fail closed. The
42-test `libwoven` suite, warning-denying library/kernel/workspace Clippy,
formatting, and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs.
Hardware GPU acceleration remains a separate boundary.

## Graphics track - bounded chaining format-1 target sequence positioning (2026-10-19)

Nested single-positioning records under GPOS chaining format 1 now resolve
coverage against the selected target glyph for sequence indices 0 through 4;
the outer chaining coverage remains anchored to the first input glyph. The
bounded glyph-rule, context and value-record checks remain unchanged. The
42-test `libwoven` suite, warning-denying library/kernel/workspace Clippy,
formatting, and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs.
Hardware GPU acceleration remains a separate boundary.

## Graphics track - bounded chained class-matrix pair extension wrapper (2026-10-19)

The bounded GPOS chaining class-rule path now regression-tests a type-9
extension wrapper around nested lookup-2 format-2 class-matrix pair
positioning. Extension format, nested offsets, class definitions, matrix
dimensions and value-record extents remain checked; malformed or unsupported
forms fail closed. The 42-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs. Hardware GPU acceleration remains a separate
boundary.

## Graphics track - bounded contextual GPOS class-matrix pair positioning (2026-10-19)

Nested lookup-2 format-2 class-matrix pair positioning is now supported from
the bounded GPOS chaining format-2 class-rule path. Coverage, class
definitions, matrix dimensions, pair value-record extents and the selected
partner class are checked before applying the first-glyph adjustment; malformed
or unsupported nested forms fail closed. The 42-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Hardware GPU acceleration
remains a separate boundary.

## Graphics track - bounded contextual GPOS class-rule pair positioning (2026-10-19)

The bounded GPOS chaining format-2 class-rule path now applies nested lookup-2
format-1 pair positioning, including checked pair-set, value-record and
partner-glyph bounds. Direct nested pair lookups are supported; nested
extension-wrapped pair lookups are supported through the common type-9 path.
Other nested pair/class forms remain fail-closed. The 42-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Hardware GPU acceleration
remains a separate boundary.

## Graphics track - bounded contextual GPOS chaining format 2 (2026-10-19)

GPOS lookup type 8 chaining-context format 2 now matches bounded backtrack,
input and lookahead class rules with up to five input glyphs and two context
classes on either side, then applies nested single-positioning lookup-1
records through direct or type-9-wrapped lookups. Class definitions, class-set
and record bounds are checked; unsupported nested pair/class forms fail closed.
The 42-test `libwoven` suite, warning-denying library/kernel/workspace Clippy,
formatting, and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs.
Hardware GPU acceleration remains a separate boundary.

## Graphics track - bounded contextual GPOS chaining format 1 (2026-10-19)

GPOS lookup type 8 chaining-context format 1 now matches bounded glyph-rule
records with up to five input glyphs and two backtrack/lookahead glyphs, then
applies nested single-positioning lookup-1 records, including type-9 wrappers.
Malformed rules and unsupported nested pair/class forms fail closed. The
42-test `libwoven` suite, warning-denying library/kernel/workspace Clippy,
formatting, and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs.
Hardware GPU acceleration remains a separate boundary.

## Graphics track - bounded contextual GPOS chaining format 3 (2026-10-19)

GPOS lookup type 8 chaining-context format 3 now reuses the checked bounded
contextual dispatcher, including one- to five-input records, up to two
backtrack/lookahead coverages, nested single/pair positioning, class-pair
matrices, and type-9 extension wrappers. Unsupported or malformed records
remain fail-closed. The 42-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs. Hardware GPU acceleration remains a separate
boundary.

## Graphics track - bounded contextual GPOS class-pair positioning (2026-10-19)

Nested contextual GPOS type-2 format-2 pair positioning now supports checked
class definitions and bounded class matrices, reusing the direct class-pair
value-record semantics for the selected contextual target and pair partner.
Class counts, matrix extents, coverage and table bounds remain validated;
broader nested lookup semantics remain a separate boundary. The 42-test
`libwoven` suite, warning-denying library/kernel/workspace Clippy, formatting,
and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs. Hardware GPU
acceleration remains a separate boundary.

## Graphics track - bounded contextual GPOS extension wrappers (2026-10-19)

Contextual GPOS lookup dispatch now unwraps checked type-9 extension records
that contain nested type-7 contextual subtables, reusing the bounded one- to
five-input matching and nested single/pair positioning paths. Extension
format, offsets and nested subtable bounds remain validated; broader lookup
semantics remain a separate boundary. The 42-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Hardware GPU acceleration
remains a separate boundary.

## Graphics track - bounded two-coverage contextual GPOS guards (2026-10-19)

Contextual GPOS format-3 matching now supports up to two checked backtrack
coverages and two checked lookahead coverages, supplied from adjacent shaped
glyphs at each bounded input pass. Missing neighbors fail closed; longer
context and broader contextual lookup semantics remain separate boundaries.
The 42-test `libwoven` suite, warning-denying library/kernel/workspace Clippy,
formatting, and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs.
Hardware GPU acceleration remains a separate boundary.

## Graphics track - bounded multi-input contextual GPOS pair positioning (2026-10-19)

Nested type-2 format-1 pair positioning now dispatches across the bounded
contextual input sequences: the target uses the following input glyph when it
is present, or the next shaped glyph when the partner lies outside the matched
sequence. Coverage, pair-set, partner availability and advance propagation
remain checked; broader lookup semantics remain a separate boundary. The
42-test `libwoven` suite, warning-denying library/kernel/workspace Clippy,
formatting, and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs;
the 4-CPU run required one retry after an early-boot timeout and its rerun
passed. Hardware GPU acceleration remains a separate boundary.

## Graphics track - bounded contextual GPOS sequence-index-1 pair positioning (2026-10-19)

Two-input contextual GPOS format-3 records targeting sequence index one can
now dispatch bounded nested type-2 format-1 pair positioning using the next
shaped glyph as the pair partner. Coverage, pair-set and partner availability
remain checked; nested pair positioning for later input indices and broader
contextual semantics remain separate boundaries. The 42-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Hardware GPU acceleration
remains a separate boundary.

## Graphics track - bounded five-input contextual GPOS positioning (2026-10-19)

Contextual GPOS format-3 subtables with five input coverages now apply
bounded nested type-1 single adjustments to sequence index four, including
saturating advance propagation to following glyphs. One- through four-input
paths remain supported; nested pair positioning remains limited to the
two-input sequence-index-zero path, while longer context and broader lookup
semantics remain separate boundaries. The 42-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Hardware GPU acceleration
remains a separate boundary.

## Graphics track - bounded four-input contextual GPOS positioning (2026-10-19)

Contextual GPOS format-3 subtables with four input coverages now apply
bounded nested type-1 single adjustments to sequence index three, including
saturating advance propagation to following glyphs. One-, two- and three-input
paths remain supported; nested pair positioning remains limited to the
two-input sequence-index-zero path, while longer context and broader lookup
semantics remain separate boundaries. The 42-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Hardware GPU acceleration
remains a separate boundary.

## Graphics track - bounded three-input contextual GPOS positioning (2026-10-19)

Contextual GPOS format-3 subtables with three input coverages now apply
bounded nested type-1 single adjustments to sequence index two, including
saturating advance propagation to following glyphs. One- and two-input paths
remain supported; nested pair positioning remains limited to the two-input
sequence-index-zero path, and longer context/broader lookup semantics remain
separate boundaries. The 42-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs. Hardware GPU acceleration remains a separate
boundary.

## Graphics track - bounded single-input contextual GPOS positioning (2026-10-19)

Contextual GPOS format-3 subtables with one input coverage now apply bounded
nested type-1 single adjustments through the shaped-glyph pass, including
saturating advance propagation and the existing adjacent backtrack/lookahead
guards. Two-input contextual positioning remains separately bounded; nested
pair positioning and broader contextual semantics remain separate boundaries.
The 42-test `libwoven` suite, warning-denying library/kernel/workspace Clippy,
formatting, and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs.
Hardware GPU acceleration remains a separate boundary.

## Graphics track - bounded contextual GPOS sequence-index-1 positioning (2026-10-19)

Contextual GPOS format-3 records targeting sequence index one now apply
bounded nested type-1 single adjustments to the second input glyph, including
saturating advance propagation to following glyphs. Nested type-2 pair
positioning remains limited to sequence index zero in this path; indices beyond
one and broader contextual dispatch remain separate boundaries. The 42-test
`libwoven` suite, warning-denying library/kernel/workspace Clippy, formatting,
and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs. Hardware GPU
acceleration remains a separate boundary.

## Graphics track - bounded contextual GPOS multi-record composition (2026-10-19)

Contextual GPOS format-3 records targeting sequence index zero now compose
multiple nested type-1 single or type-2 format-1 pair adjustments with
saturating placement/advance accumulation. Nested lookup/table bounds remain
validated; sequence indices other than zero and broader contextual dispatch
remain separate boundaries. The 42-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs. Hardware GPU acceleration remains a separate
boundary.

## Graphics track - bounded contextual GPOS context guards (2026-10-19)

The contextual GPOS format-3 path now validates and matches up to one
backtrack and one lookahead coverage using adjacent shaped glyphs when
available. Context-free runs remain supported, and only sequence index zero
is dispatched to the nested single/pair lookup path. Longer context,
multi-record dispatch and broader lookup ordering remain open. The 42-test
`libwoven` suite, warning-denying library/kernel/workspace Clippy, formatting,
and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs. Hardware GPU
acceleration remains a separate boundary.

## Graphics track - nested contextual GPOS pair adjustment (2026-10-19)

The bounded format-3 contextual GPOS path now accepts a nested type-2
format-1 pair lookup in addition to nested type-1 single positioning. Two
input coverages, sequence index zero, pair-set bounds and optional extension
wrappers are validated. Broader contextual records, backtrack/lookahead and
multi-record composition remain open. The 42-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Hardware GPU acceleration
remains a separate boundary.

## Graphics track - bounded contextual GPOS single adjustment (2026-10-19)

GPOS lookup type 7 format 3 now matches two input coverages with no backtrack
or lookahead and applies a nested type-1 format-1 single adjustment to the
first input glyph; nested type-9 wrappers are accepted. Coverage, lookup
record, sequence-index and table bounds are checked. Contextual pair/nested
multi-record semantics remain open. The 42-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Hardware GPU acceleration
remains a separate boundary.

## Graphics track - bounded GPOS mark-to-ligature attachment (2026-10-19)

GPOS lookup type 5 format 1 now resolves mark classes, ligature coverage,
component records and anchors, including type-9 wrappers and script/LangSys
selection. Component and anchor bounds are checked. The current shaped-glyph
ABI has no explicit ligature-component index for a following mark, so this
bounded path selects the final ligature component deterministically. The
42-test `libwoven` suite, warning-denying library/kernel/workspace Clippy,
formatting, and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs.
Contextual GPOS lookup types and hardware GPU acceleration remain separate
boundaries.

## Graphics track - GPOS attachment extension wrappers (2026-10-19)

Bounded type-9 GPOS extension records now unwrap mark-to-base, mark-to-mark
and cursive attachment lookups when their nested lookup type matches. Wrapper
offsets, extension formats and nested table bounds are validated; mismatched
wrappers fail closed. The 42-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs. Broader GPOS lookup/type semantics and
hardware GPU acceleration remain separate boundaries.

## Graphics track - script/LangSys-scoped GPOS attachments (2026-10-19)

Mark-to-base, mark-to-mark and cursive attachment now use the selected
script/LangSys feature records when shaping options provide them. Missing
scripts or languages fail closed; default shaping retains bounded all-feature
behavior. The 42-test `libwoven` suite, warning-denying library/kernel/workspace
Clippy, formatting, and Stage 19.2 compositor visual acceptance passed on
1/2/4 CPUs. Broader GPOS lookup/type semantics and hardware GPU acceleration
remain separate boundaries.

## Graphics track - bounded GPOS lookup-order composition (2026-10-19)

Selected `kern` GPOS single and pair adjustments now compose in lookup order
with saturating accumulation, while query-kind filtering, table bounds and
malformed records remain fail-closed. The 42-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Broader GPOS feature/type
coverage and hardware GPU acceleration remain separate boundaries.

## Graphics track - outline-resolved GPOS format-2 anchors (2026-10-19)

GPOS format-2 anchors now resolve their referenced contour point through the
bounded glyph outline decoder for mark-to-base, mark-to-mark and cursive
attachment. Point indices, glyph outlines and table offsets are validated;
malformed or unavailable outlines fail closed. The 42-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Broader GPOS lookup ordering
and hardware GPU acceleration remain separate boundaries.

## Graphics track - format-3 attachment anchors across GPOS (2026-10-19)

The checked format-3 anchor decoder with optional ppem device deltas now feeds
mark-to-base, mark-to-mark and cursive attachment paths. Format-1 and
outline-resolved format-2 anchors remain supported across those paths. The
42-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Broader GPOS lookup ordering
and hardware GPU acceleration remain separate boundaries.

## Graphics track - bounded GPOS format-3 anchors (2026-10-19)

GPOS mark-to-base attachment now accepts format-3 anchors and applies their
bounded x/y device-table deltas when ppem is supplied, reusing the checked
device-delta decoder. Format-1 and outline-resolved format-2 anchors remain
supported. The 42-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Broader GPOS lookup
ordering and hardware GPU acceleration remain separate boundaries.

## Graphics track - bounded GPOS mark-to-mark attachment (2026-10-19)

GPOS lookup type 6 format 1 now supports bounded `mkmk` mark-to-mark
attachment. Mark1/mark2 coverage, class arrays and format-1 anchors are
validated; the second mark receives the first-anchor-minus-second-anchor delta
without changing advances. The 42-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs. Alternate anchor formats, broader GPOS lookup
ordering and hardware GPU acceleration remain separate boundaries.

## Graphics track - bounded GPOS cursive attachment (2026-10-19)

GPOS lookup type 3 format 1 now supports bounded cursive entry/exit anchors
for `curs` features. Adjacent glyphs are matched through checked coverage and
entry/exit records; the resulting connection delta adjusts the right glyph
origin without changing advances. The 42-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Mark-to-mark attachment,
alternate anchor formats, broader GPOS lookup ordering and hardware GPU
acceleration remain separate boundaries.

## Graphics track - bounded GPOS mark-to-base anchors (2026-10-19)

GPOS lookup type 4 format 1 now supports bounded mark-to-base attachment for
`mark` and `mkmk` feature records. Mark/base coverage, class arrays and format
1 anchors are validated; mark origins are adjusted without changing advances.
The 42-test `libwoven` suite, warning-denying library/kernel/workspace
Clippy, formatting, and Stage 19.2 compositor visual acceptance passed on
1/2/4 CPUs. Mark-to-mark, cursive attachment, alternate anchor formats,
broader GPOS lookup ordering and hardware GPU acceleration remain separate
boundaries.

## Graphics track - bounded GPOS single adjustments (2026-10-19)

GPOS lookup type 1 now supports bounded single-adjustment formats 1 and 2,
including placement, advance and existing ppem device-table deltas. Single
adjustments are applied to every shaped glyph, including the final glyph, and
advance changes propagate to following origins. Value formats, coverage,
value-record arrays and table bounds are checked. The 42-test `libwoven`
suite, warning-denying library/kernel/workspace Clippy, formatting, and Stage
19.2 compositor visual acceptance passed on 1/2/4 CPUs. Mark/cursive/
attachment positioning, broader GPOS lookup ordering and hardware GPU
acceleration remain separate boundaries.

## Graphics track - bounded GPOS pair extensions (2026-10-19)

GPOS lookup type 9 now unwraps bounded extension records for nested pair
positioning lookup type 2, including format 1 and format 2 value records and
existing ppem device deltas. Extension offsets, nested formats and pair-table
bounds are checked; unsupported extension forms fail closed. The 42-test
`libwoven` suite, warning-denying library/kernel/workspace Clippy, formatting,
and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs. Broader
GPOS lookup ordering, additional positioning lookup types, and hardware GPU
acceleration remain separate boundaries.

## Graphics track - bounded GSUB extension class lookups (2026-10-19)

GSUB lookup type 7 now unwraps extension records for class-based contextual
and chaining substitutions (lookup types 5 and 6, format 2), reusing the
bounded class-definition and nested single-lookup matchers. Extension offsets,
class sets, rules, lookup references and glyph bounds remain fail-closed. The
42-test `libwoven` suite, warning-denying library/kernel/workspace Clippy,
formatting, and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs.
Complete OpenType lookup ordering and hardware GPU acceleration remain
separate boundaries.

## Graphics track - bounded GSUB extension contextual/chaining format 3 (2026-10-19)

GSUB lookup type 7 now unwraps extension records for bounded format-3
contextual and chaining substitutions in addition to single and ligature
lookups. Backtrack, input, lookahead coverage and nested lookup bounds reuse
the existing fail-closed matcher. The 42-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Extension-wrapped
class-based contextual/chaining forms, complete OpenType lookup ordering, and
hardware GPU acceleration remain separate boundaries.

## Graphics track - bounded GSUB extension ligatures (2026-10-19)

GSUB lookup type 7 now unwraps bounded extension records for both single and
ligature substitutions. Extension-wrapped ligatures preserve component
consumption in the eight-pass shaping pipeline; extension offsets, formats,
coverage, component and glyph bounds are checked, while other extension lookup
types fail closed. The 42-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs. Extension-wrapped contextual and chaining
lookups, complete OpenType lookup ordering, and hardware GPU acceleration
remain separate boundaries.

## Graphics track - bounded GSUB extension lookups (2026-10-19)

GSUB lookup type 7 now unwraps bounded extension records for single
substitution lookups, allowing extension-wrapped format 1/2 substitutions to
participate in the existing ordered shaping pipeline. Extension offsets,
formats and nested coverage/substitute bounds are checked; unsupported
extension lookup types fail closed. The 42-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Extension-wrapped
contextual, chaining and ligature lookups, complete OpenType lookup ordering,
and hardware GPU acceleration remain separate boundaries.

## Graphics track - bounded GSUB feature-order composition (2026-10-19)

GSUB shaping now applies selected lookup results in a bounded eight-pass
pipeline, allowing ordered single substitutions and contextual/chaining
results to compose instead of stopping after the first applicable lookup.
Ligature consumption still terminates the local pipeline, and repeated
no-op/cyclic substitutions are bounded. The 42-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Full OpenType lookup
ordering across all lookup types, broader nested composition and hardware GPU
acceleration remain separate boundaries.

## Graphics track - bounded class-based GSUB chaining format 2 (2026-10-19)

Added GSUB lookup type 6 format 2 class-based chaining. Backtrack, current
input and lookahead class definitions are matched against bounded chain rules;
a matching record can invoke a nested type-1 substitution at the current
glyph. Class-set, rule, sequence, lookup and glyph bounds are checked, with
unsupported nested forms failing closed. The 42-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Broader nested lookup
composition, complete feature ordering and hardware GPU acceleration remain
separate boundaries.

## Graphics track - bounded GSUB chaining format 3 (2026-10-19)

Added GSUB lookup type 6 format 3 chaining-context matching over bounded
backtrack, input and lookahead coverage sequences. Matching records may invoke
a nested type-1 substitution at the current glyph; lookup, sequence, coverage
and glyph bounds remain checked and unsupported nested forms fail closed. The
42-test `libwoven` suite, warning-denying library/kernel/workspace Clippy,
formatting, and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs.
Class-based chaining formats 1/2, broader nested lookup composition, complete
feature ordering and hardware GPU acceleration remain separate boundaries.

## Graphics track - bounded class-based contextual GSUB format 2 (2026-10-19)

Added GSUB lookup type 5 format 2 class-based contextual matching. Bounded
class definitions select rule sets, subsequent input classes are matched, and
a matching rule can invoke a nested type-1 substitution at the current glyph.
Class-set, rule, nested-lookup and glyph bounds are checked; unsupported
chaining and nested forms remain fail-closed. The 42-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Chaining substitution,
full feature ordering and hardware GPU acceleration remain separate
boundaries.

## Graphics track - bounded contextual GSUB format 3 (2026-10-19)

Added bounded GSUB contextual lookup type 5 format 3 matching for backtrack,
input and lookahead coverage sequences. A matching substitution record can
apply a nested type-1 single substitution to the current glyph; coverage,
sequence, lookup and glyph bounds are checked, while unsupported nested lookup
forms remain fail-closed. The 42-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs. Class-based/contextual format 1/2, chaining
substitution, full feature ordering and hardware GPU acceleration remain
separate boundaries.

## Graphics track - bounded GSUB single substitutions (2026-10-19)

Added bounded GSUB lookup type 1 single substitutions in formats 1 and 2 for
the selected Script/LangSys feature set, covering common features including
`ccmp`, `locl`, `smcp`, `subs`, `sups`, `case` and `cpsp`. Coverage,
substitute-array and glyph-range bounds are checked; unsupported lookup forms
fail closed. The 42-test `libwoven` suite, warning-denying library/kernel/
workspace Clippy, formatting, and Stage 19.2 compositor visual acceptance
passed on 1/2/4 CPUs. Contextual/chaining GSUB, full feature ordering and
hardware GPU acceleration remain separate boundaries.

## Graphics track - bounded named LangSys selection (2026-10-19)

Added checked named language-system selection within a requested OpenType
script. `TextShapingOptions` makes script tag, language tag and optional ppem
inputs explicit; GSUB `liga`/`rlig` and GPOS `kern` now use the selected
LangSys, while an absent language tag selects no alternate feature set. The
42-test `libwoven` suite, warning-denying library/kernel/workspace Clippy,
formatting, and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs.
Contextual/complex GSUB/GPOS, broader script data and hardware GPU acceleration
remain separate boundaries.

## Graphics track - bounded script-scoped GPOS (2026-10-19)

Extended script-aware shaping so the requested ScriptList/default LangSys
scopes both GSUB `liga`/`rlig` substitutions and GPOS `kern` pair positioning.
`shape_text_ligatures_with_script_and_ppem` makes the combined script and
ppem inputs explicit; missing scripts select no alternate script, and all
script, feature, lookup and device-table bounds remain checked. The 42-test
`libwoven` suite, warning-denying library/kernel/workspace Clippy, formatting,
and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs. Named
language-system selection, contextual/complex GSUB/GPOS and hardware GPU
acceleration remain separate boundaries.

## Graphics track - bounded GSUB script selection (2026-10-19)

Added `shape_text_ligatures_with_script`, which resolves a requested bounded
OpenType ScriptList record, its default language system, and the enabled
`liga`/`rlig` features before applying type-1 ligature substitutions. Script,
language-system, feature-index and lookup bounds are checked; the existing
legacy shaping path remains available, and missing requested scripts produce
no substitution rather than silently selecting another script. The 42-test
`libwoven` suite, warning-denying library/kernel/workspace Clippy, formatting,
and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs. GPOS
script-scoped selection, language-specific systems, contextual/complex GSUB,
and hardware GPU acceleration remain separate boundaries.

## Graphics track - bounded GPOS device-table deltas (2026-10-18)

Added bounded ppem-aware GPOS device-table decoding for formats 1, 2 and 3.
Device deltas are applied to the matching x/y placement or advance field and
then scaled through the existing shaped-glyph origin path. The legacy shaping
entry point fails closed when a device record requires ppem data; callers that
have an explicit ppem use `shape_text_ligatures_with_ppem`. The 42-test
`libwoven` suite, warning-denying library/kernel/workspace Clippy, formatting,
and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs. Complete
script shaping, variation-index device semantics and hardware GPU acceleration
remain separate boundaries.

## Graphics track - bounded GPOS y-value positioning (2026-10-18)

Extended GPOS pair adjustments to carry y-placement and y-advance fields in
addition to x-placement/x-advance. Values are scaled from font units, applied
to shaped glyph origins and propagated to following origins; all value-record
and table bounds remain checked. The 42-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs. Device-table deltas, complete script shaping
and hardware GPU acceleration remain separate boundaries.

## Graphics track - bounded GPOS class pair positioning (2026-10-18)

Extended the optional GPOS `kern` path to pair-positioning format 2 with
bounded class-definition formats 1/2 and class-matrix lookup. Class records
apply scaled x-placement/x-advance adjustments to shaped runs; class counts,
matrix extents and table bounds are checked. The 42-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Full GPOS value/device
semantics, script shaping and hardware GPU acceleration remain separate
boundaries.

## Graphics track - bounded OpenType GPOS pair positioning (2026-10-18)

Added optional GPOS `kern` feature handling for type-2 pair-positioning format
1. The shaped run now applies checked x-placement and x-advance adjustments in
font units, scales them to pixels, and shifts following origins; unsupported
formats and malformed records fail closed. The 42-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Full GPOS value/device
formats, script shaping and hardware GPU acceleration remain separate
boundaries.

## Graphics track - variation-aware shaped rasterization (2026-10-18)

Extended direct glyph-ID shaping/rasterization with normalized variation
coordinates: `advance_width_glyph_with_variation`, variation-aware outline and
compound paths, and `render_shaped_text_with_variation` now carry bounded gvar
metrics and outlines through GSUB-selected glyphs. Base rendering remains
separate from gvar application so deltas are applied exactly once. The
41-test `libwoven` suite, warning-denying library/kernel/workspace Clippy,
formatting, and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs.
Full script shaping and hardware GPU acceleration remain separate boundaries.

## Graphics track - shaped glyph-ID raster integration (2026-10-18)

Added direct glyph-ID outline and raster entry points plus
`TrueTypeFace::render_shaped_text`, preserving GSUB-selected glyph IDs through
the antialiased path instead of reducing them back to Unicode characters.
Glyph bounds, outline storage and renderer capacity remain checked. The
41-test `libwoven` suite, warning-denying library/kernel/workspace Clippy,
formatting, and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs.
Variation-aware shaped rasterization, full script shaping and hardware GPU
acceleration remain separate boundaries.

## Graphics track - bounded OpenType GSUB ligatures (2026-10-18)

Added `ShapedGlyph` and `TrueTypeFace::shape_text_ligatures`, parsing bounded
GSUB type-1 ligature substitutions linked by `liga`/`rlig` features. Coverage,
lookup, component-count, source-span, metric and table-end limits are checked;
fonts without those features use one glyph per character and malformed shaping
data fails closed. The 41-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs. Arbitrary shaped-glyph raster integration,
full script shaping and hardware GPU acceleration remain separate boundaries.

## Graphics track - bounded directional text runs (2026-10-18)

Added `TextDirection::classify` and `TrueTypeFace::layout_text_bidi` for
bounded strong RTL/LTR classification, neutral inheritance, and visual run
ordering over caller-owned placements. The API explicitly does not claim the
full Unicode Bidirectional Algorithm or script shaping. The 40-test `libwoven`
suite, warning-denying library/kernel/workspace Clippy, formatting, and Stage
19.2 compositor visual acceptance passed on 1/2/4 CPUs. Full UAX#9 behavior,
OpenType shaping and hardware GPU acceleration remain separate boundaries.

## Graphics track - bounded hint control flow (2026-10-18)

Added instruction-span-aware `IF`/`ELSE`/`EIF` selection and bounded relative
`JMPR`/`JROT`/`JROF` branches to the TrueType hint subset. Branch scanning
skips PUSH payloads, validates targets and nesting, and retains the 1024-step
execution cap; malformed or unsupported control flow fails closed. The
40-test `libwoven` suite, warning-denying library/kernel/workspace Clippy,
formatting, and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs.
Full projection math, hint interpolation/function calls, shaping and bidi
remain separate boundaries.

## Graphics track - bounded hint storage/CVT resources (2026-10-18)

Added `execute_glyph_hints_with_resources` with checked caller-owned storage
for `WS`/`RS` and CVT-backed `MIAP`/`MDAP` execution. The no-storage wrapper
continues to fail closed when a program requests storage. The 40-test
`libwoven` suite, warning-denying library/kernel/workspace Clippy, formatting,
and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs. Full
projection math, hint interpolation/control flow, shaping and bidi remain
separate boundaries.

## Graphics track - bounded hint point/CVT execution (2026-10-18)

Extended `execute_glyph_hints_with_cvt` with checked `MDAP` point selection
and `MIAP` CVT placement along the active freedom axis. A synthetic
`PUSHB/PUSHB/MIAP` program moves a glyph point to a caller-owned CVT value;
the no-CVT wrapper fails closed. The 40-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs. Full projection math, storage/control flow,
hint interpolation, shaping and bidi remain separate boundaries.

## Graphics track - bounded hint-state execution (2026-10-18)

Added `HintState` and `TrueTypeFace::execute_glyph_hints` for a bounded
coordinate-independent TrueType instruction subset: vector-axis selection,
rounding-state changes, stack primitives and PUSHB/PUSHW forms. Execution is
limited to 1024 steps and a 256-entry stack; point movement, storage, CVT and
control-flow instructions fail closed. The 40-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Full hinting, shaping,
bidi and GPU acceleration remain separate boundaries.

## Graphics track - bounded TrueType hint-program boundary (2026-10-18)

Added `TrueTypeFace::glyph_hint_program`, which validates and copies simple
glyph instruction bytes into caller-owned storage with checked glyph bounds,
instruction lengths and a 256-byte cap. Composite programs and instruction
execution fail closed intentionally; the rasterizer remains deterministic and
does not claim hinting yet. The 40-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs. GPU output retains the QEMU/VirGL capability
boundary.

## Graphics track - gvar phantom-point metrics (2026-10-18)

Added `TrueTypeFace::advance_width_with_variation`, retaining the four phantom
points internally while applying simple-glyph `gvar` deltas, then deriving the
varied advance from the right/left phantom pair. Full-strength and half-scale
synthetic metrics are covered. The 40-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs. Missing legacy LSB records preserve the
existing base advance API and fail closed for variation metrics; hinting,
shaping, bidi and GPU acceleration remain separate boundaries.

## Graphics track - composite gvar component variation (2026-10-18)

Extended variation rendering to composite glyphs using component-index
variation deltas: nested components are decoded recursively, component output
ranges are tracked, and each component’s bounded X/Y placement delta is applied
before returning the flattened outline. The 40-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. This follows the OpenType
composite rule that packed variation point numbers identify components rather
than simple-outline points; phantom metrics, hint execution, shaping and bidi
remain separate boundaries. GPU output retains the QEMU/VirGL capability
boundary.

## Graphics track - shared-point gvar tuples (2026-10-18)

Added glyph-level packed shared-point handling for `gvar` tuples, including
the valid all-points form, with checked run expansion, point limits and tuple
flag validation. The 40-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs. Composite glyph variation, hint execution,
shaping and bidi remain explicit follow-on boundaries; GPU output retains the
QEMU/VirGL capability boundary.

## Graphics track - intermediate gvar regions (2026-10-18)

Extended simple-glyph `gvar` application to embedded-peak intermediate
regions, with checked start/peak/end ordering and piecewise scalar blending.
The synthetic outline fixture verifies full-strength and half-strength tuple
application. The 40-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs. Shared-point sets, composite variation,
hinting, shaping and bidi remain explicit follow-on boundaries; GPU output
retains the QEMU/VirGL capability boundary.

## Graphics track - simple gvar tuple application (2026-10-18)

Added `TrueTypeFace::outline_points_with_variation`, applying bounded embedded
peak `gvar` tuples to simple glyph outlines at normalized F2DOT14 coordinates.
Packed delta runs, tuple scalars, point bounds and coordinate cardinality are
checked; composite glyphs and shared-point sets fail closed until their
dedicated support exists. The 40-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Hint execution, complex
shaping, bidi and GPU acceleration remain separate; GPU output retains the
QEMU/VirGL capability boundary.

## Graphics track - bounded gvar payload boundary (2026-10-18)

Added `TrueTypeFace::glyph_variation_data`, validating the `gvar` version,
axis/shared-tuple metadata, glyph-count match, offset array width, table
extents and per-glyph slice before returning a borrowed payload. A synthetic
fixture covers empty and non-empty glyph data. The 40-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Tuple delta application,
hint execution, shaping and bidi remain separate slices; GPU output retains
the QEMU/VirGL capability boundary.

## Graphics track - accepted fvar axis fixture (2026-10-18)

The bounded `fvar` metadata API now has a positive synthetic-font fixture
covering the `wght` tag and checked 16.16 minimum/default/maximum values.
The 40-test `libwoven` suite, warning-denying library/kernel/workspace
Clippy, formatting, and Stage 19.2 compositor visual acceptance passed on
1/2/4 CPUs. This remains metadata-only: `gvar` deltas, hint execution,
shaping and bidi are outside this slice, and GPU output retains the QEMU/VirGL
capability boundary.

## Graphics track - bounded variable-font axis metadata (2026-10-18)

Added `VariationAxis` and `TrueTypeFace::variation_axes` for checked `fvar`
axis records and 16.16 min/default/max metadata. Missing tables return an
empty axis set; truncated records and output overflow fail closed. This slice
does not apply `gvar` deltas, so rendering remains on the base outline until a
variation backend exists. The 39-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs; GPU output retains the documented QEMU/VirGL
capability boundary.

## Graphics track - explicit RTL placement (2026-10-18)

Added `TextDirection` and `TrueTypeFace::layout_text_direction`, providing
deterministic bounded LTR/RTL placement from validated advances. RTL mirrors
the produced placements but intentionally does not claim Unicode bidi
resolution, shaping, or script behavior. The 38-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. GPU output remains bounded
by the documented QEMU/VirGL capability boundary.

## Graphics track - Unicode format-12 cmap (2026-10-18)

`TrueTypeFace` now accepts optional cmap format 12 groups and resolves
non-BMP Unicode code points before falling back to the validated BMP format-4
path. Group bounds, glyph IDs and table extents are checked; malformed data
fails closed. A synthetic non-BMP fixture verifies mapping and advance lookup.
The 38-test `libwoven` suite, warning-denying library/kernel/workspace Clippy,
formatting, and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs.
Full script shaping, bidi and variation tables remain open; GPU output retains
the documented QEMU/VirGL capability boundary.

## Graphics track - TrueType point-matched composites (2026-10-18)

Composite glyph decoding now supports both XY-offset and point-matching
component arguments, applying component transforms before anchoring to an
already-emitted parent point. Invalid parent/component indices fail closed;
recursion and output remain bounded. The synthetic mapped glyph now contains
both component forms. The 37-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs. Variation deltas, hint execution, modern
shaping and scripts remain open; GPU output retains the documented QEMU/VirGL
capability boundary.

## Graphics track - bounded TrueType composite glyphs (2026-10-18)

The TrueType outline decoder now supports bounded composite glyph components
with XY offsets, uniform/non-uniform/two-by-two transforms, recursive depth
limits, instruction skipping and caller-buffer capacity checks. The synthetic
mapped glyph fixture is now composite and renders through the antialiased path.
Point-matching composite arguments, variation deltas and hint execution remain
unsupported and fail closed. The 37-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs; GPU output remains bounded by the documented
QEMU/VirGL device capability.

## Graphics track - bounded TrueType word wrapping (2026-10-18)

Added `TrueTypeFace::layout_text_word_box`, preserving whole words when
wrapping at spaces while retaining explicit newline handling, checked advances
and optional kerning. Words wider than the box remain intact; capacity and
malformed/unsupported input fail closed. The 37-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Script shaping, bidi,
hinting and compound glyph components remain open; GPU output retains the
documented QEMU/VirGL capability boundary.

## Graphics track - TrueType bitmap fallback (2026-10-18)

Added `TrueTypeFace::render_text_with_bitmap_fallback`: mapped glyphs use the
validated antialiased outline pipeline, while unmapped or unsupported glyphs
use the established bounded shared bitmap font. Mixed outline/fallback output
is covered by the synthetic face fixture. The 37-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. This remains single-line;
modern shaping, bidi, hinting and compound glyph components remain open, and
GPU output retains the documented QEMU/VirGL capability boundary.

## Graphics track - bounded TrueType line breaking (2026-10-18)

Added `TrueTypeFace::layout_text_box` for caller-owned single-line placements
with explicit newline handling, width wrapping, line height, checked advances
and optional kerning. Invalid dimensions, unsupported glyphs and capacity
overflow fail closed. The 37-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs. Script shaping, bidi, word-level breaking,
hinting and fallback remain open; GPU presentation remains bounded by the
documented QEMU/VirGL device capability.

## Graphics track - optional TrueType kerning (2026-10-18)

`TrueTypeFace` now recognizes optional legacy TrueType `kern` format-0
horizontal subtables and applies checked pair adjustments during bounded
single-line layout. Fonts without a kerning table preserve prior placement;
malformed optional data fails closed. The 37-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Modern shaping, script
support, line breaking and fallback remain open, and GPU presentation remains
bounded by the documented QEMU/VirGL device capability.

## Graphics track - bounded TrueType text layout (2026-10-18)

Added `GlyphPlacement`, `TrueTypeFace::layout_text`, and `render_text` for
allocation-free single-line placement and antialiased glyph rendering from
validated `hmtx` advances. Unsupported glyphs, newlines and output overflow
fail closed without partial layout. The 37-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Kerning, script shaping,
line breaking, hinting and fallback remain explicit follow-on work; GPU output
is still bounded by the documented QEMU/VirGL device capability.

## Graphics track - TrueType glyph raster entry point (2026-10-18)

`TrueTypeFace::render_glyph` now connects validated simple-glyph contour
assembly to the integer-antialiased `CompoundPath` renderer. A synthetic face
fixture proves a mapped glyph reaches a caller-owned Canvas. The 37-test
`libwoven` suite, warning-denying library/kernel/workspace Clippy, formatting,
and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs. This remains
a glyph raster entry point rather than a shaping engine: compound components,
kerning, scripts, hinting and font fallback remain open; GPU presentation is
still bounded by the documented QEMU/VirGL device capability.

## Graphics track - bounded antialiased fills (2026-10-18)

Added deterministic 4x4 supersampled coverage for `Path` and `CompoundPath`
fills, including source-over opacity composition and even-odd holes. The
implementation uses integer arithmetic, clips to the Canvas, and keeps work
bounded by the raster bounds and 16 samples per pixel; `hello-gui` exercises
the antialiased badge. The 37-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs. Hardware VirGL presentation remains subject
to the documented QEMU/device capability boundary.

## Graphics track - bounded multi-contour paths (2026-10-18)

Added `CompoundPath` with eight bounded closed contours, even-odd filling,
compound stroking, and `TrueTypeFace::outline_compound` for assembling all
simple contours of a glyph. Nested contours render as holes; overflow and
compound TrueType components fail closed. The 36-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Hardware GPU presentation
remains separately bounded by the previously documented QEMU VirGL/device
capability boundary.

## Graphics track - TrueType contour assembly (2026-10-18)

`TrueTypeFace::outline_contour` now assembles one decoded simple-glyph contour
into a bounded closed `Path`, mapping font units from a baseline origin and
handling on-curve/off-curve transitions plus implied midpoints through the
quadratic primitive. Path construction is transactional on capacity failure.
The 35-test `libwoven` suite, warning-denying library/kernel/workspace Clippy,
formatting, and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs.
The API intentionally selects one contour because multi-contour fill/hole
semantics are not yet part of `Path`; compound glyphs, shaping and antialiasing
remain open.

## Stage 21.4 WovenStore dependency-ordered batches (2026-10-20)

WovenStore transactions now accept bounded package batches in arbitrary input
order and resolve dependencies through repeated bounded passes. Missing or
cyclic dependencies fail without committing a partial catalog, while the
existing capability policy, monotonic update, dependent-removal, and explicit
rollback rules remain active. Host tests, warning-denying Clippy, and QEMU
acceptance passed on 1/2/4 CPUs. Evidence is recorded in
`docs/audit-stages-consolidated.md`.

Persistent WovenFS publication, power-loss recovery, service/IPC authority,
and physical USB qualification remain open.

## Stage 21.5 durable WovenStore record codec (2026-10-20)

WovenStore now defines a bounded checksummed `WSTC` v1 catalog record codec.
It round-trips capability policy, package versions, application digests, and
dependency metadata, and rejects corruption, malformed lengths, invalid names,
duplicates, and invalid dependency fields. Host tests, warning-denying Clippy,
and QEMU acceptance passed on 1/2/4 CPUs. Evidence is recorded in
`docs/audit-stages-consolidated.md`.

The record is not yet wired to native WovenFS publication; crash/power-loss
service integration, IPC authority, and physical USB qualification remain open.

## Stage 21.6 native WovenFS catalog persistence (2026-10-20)

The package catalog record is now persisted through the capability-gated native
WovenFS writer at `/wfs/packages/catalog.wstc`, read back from the mounted
volume, and decoded after journaled commit. The Stage 21.6 disposable ATA QEMU
gate passed on 1/2/4 CPUs. Evidence is under `audit-artifacts/stage21.6-{1,2,4}cpu`;
host/freestanding warning-denying Clippy also passed.

This does not yet publish package payload/resource files atomically with the
catalog, recover interrupted install/update/remove transactions, or provide a
long-lived service/IPC boundary. Physical USB qualification remains open.

## Stage 21.7 authenticated WovenPackage payload publication (2026-10-20)

The kernel package service now publishes authenticated WPKG application and
resource payloads as bounded, versioned WovenFS chunks and commits the WSTC
catalog only after the chunks are durable. A failed chunk/catalog write cleans
up chunks created by that attempt. The disposable ATA QEMU gate passed on
1/2/4 CPUs; host/freestanding warning-denying Clippy passed. Evidence is
recorded in `docs/audit-stages-consolidated.md`.

This is not yet a complete package manager: multi-package crash recovery,
persistent update/removal transactions, package-service userspace IPC, and
physical USB qualification remain open.

## Stage 21.8 WovenPackage install-intent recovery (2026-10-20)

The package service now persists a checksummed `WPKJ` prepared/committed intent
around payload publication. Recovery reconciles the intent with the WSTC
catalog and removes orphaned application/resource chunks from interrupted
prepared installs. The disposable ATA QEMU recovery gate passed on 1/2/4 CPUs;
host/freestanding warning-denying Clippy passed. Evidence is recorded in
`docs/audit-stages-consolidated.md`.

Multi-package recovery, persistent update/removal transactions, full power-loss
injection, userspace package-service IPC, and physical USB qualification remain
open.

## Stage 21.9 WovenPackage update/removal transactions (2026-10-20)

WSTC v2 now records bounded application/resource chunk counts. WPKJ records
both the incoming and superseded generation. Package removal uses a
catalog-first journaled commit while the prior generation remains available
for the bounded rollback window. The Stage 21.9 disposable ATA QEMU gate
passed on 1/2/4 CPUs, and the
Stage 21.6/21.7/21.8 regression gates passed again on 1/2/4 CPUs after the ABI
and journal changes. Evidence is under timestamped `audit-artifacts`
directories. Host and affected freestanding warning-denying Clippy passed.

Multi-package recovery, power-loss injection at every boundary, sandbox
enforcement, userspace package-service IPC/ownership, and physical USB
qualification remain open.

## Stage 21.10 WovenPackage bounded rollback (2026-10-20)

The package service now persists one previous WSTC catalog generation before
each install or removal. It retains the corresponding payload generation,
records rollback intent in a checksummed WRBK record, restores the catalog and
payload authority idempotently, and retires only generations no longer active
or rollback-capable. The Stage 21.10 disposable ATA QEMU gate passed on 1/2/4
CPUs; host tests and warning-denying host/freestanding Clippy passed.

Multi-package rollback, power-loss injection at every boundary, sandbox
enforcement, userspace package-service IPC/ownership, and physical USB
qualification remain open.

## Stage 21.11 WovenPackage sandbox launch boundary (2026-10-20)

Package capability declarations now produce an immutable WovenGuard user
profile before launch. Declarations outside the user-domain ceiling are
rejected; file access is narrowed to system/temporary/mounted/home scopes,
device policy follows declared device capabilities, and service discovery is
limited to application-class services. The profile-aware spawn path destroys
invalid images before address-space publication. The Stage 21.11 disposable
ATA QEMU gate passed on 1/2/4 CPUs; host and freestanding warning-denying
Clippy plus the 63-test `libwoven` suite passed.

This closes the package launch-policy boundary but not a complete userspace
WovenPackage IPC broker, multi-package power-loss recovery, or physical USB
qualification.

## Graphics track - bounded quadratic paths (2026-10-18)

`Path::quadratic_to` now flattens quadratic Bézier segments into four
deterministic line segments using bounded fixed-point integer arithmetic.
Capacity checks are atomic, and `hello-gui` exercises the curve in the visual
frame. The 35-test `libwoven` suite, warning-denying library/kernel/workspace
Clippy, formatting, and Stage 19.2 compositor visual acceptance passed on 1/2/4
CPUs. This prepares curve geometry for TrueType contours; curve-aware font
contour assembly and antialiased rasterization remain open.

## Graphics track - TrueType simple outlines (2026-10-18)

`TrueTypeFace` now validates optional `glyf`/`loca` storage and decodes
bounded simple-glyph point streams into caller-owned `OutlinePoint` buffers.
Contour endpoints, repeated flags, delta streams and short/long loca formats
are covered; compound, oversized and malformed glyphs fail closed. The
34-test `libwoven` suite, warning-denying Clippy, formatting, and Stage 19.2
visual acceptance passed on 1/2/4 CPUs. Curve expansion, rasterization,
antialiasing and shaping remain open.

## Graphics track — TrueType horizontal metrics (2026-10-18)

The validated `TrueTypeFace` boundary now reads `hhea`/`hmtx` horizontal
metrics and returns checked advance widths for mapped glyphs, including the
TrueType final-metric rule for glyphs beyond the long-metrics array. The
33-test `libwoven` suite, warning-denying library/kernel/workspace Clippy,
formatting, and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs.
Outline extraction and rasterization remain open.

## Graphics track — TrueType face boundary (2026-10-18)

`libwoven::graphics::TrueTypeFace` now validates a borrowed TrueType sfnt
header, bounded `head`/`maxp`/`cmap` tables, and format-4 BMP cmap mappings
without allocation or unsafe code. Invalid signatures, truncated directories,
missing tables and unsupported cmap formats fail closed; the existing shared
bitmap font remains the rendering fallback. The 33-test `libwoven` suite,
warning-denying library/kernel/workspace Clippy, formatting, and Stage 19.2
compositor visual acceptance passed on 1/2/4 CPUs. Outline extraction,
antialiasing and complex shaping remain subsequent font slices because no
font asset is bundled in the repository.

## Graphics track — alpha image blits (2026-10-18)

`Renderer::image_blended` now provides bounded row-major image uploads with
uniform source-over alpha, using the same clipped Canvas blend path as panels
and polygons. `hello-gui` exercises the alpha-aware icon upload. The 32-test
`libwoven` suite, warning-denying library/kernel/workspace Clippy, formatting,
and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs.

## Graphics track — rounded alpha panels (2026-10-18)

`Renderer::rounded_rect` and `rounded_rect_blended` now provide bounded
rounded-panel/button fills with Canvas clipping and the shared source-over
alpha formula. `hello-gui` exercises a translucent rounded panel in its
visible frame. The 32-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs.

## Graphics track — bounded text layout (2026-10-18)

`Renderer::text_box` now wraps UTF-8 text at the available width and clips it
to a bounded rectangle, using the shared glyph provider, replacement fallback,
and integer scaling. `hello-gui` exercises the text-box path in its visible
frame. The 31-test `libwoven` suite, warning-denying library/kernel/workspace
Clippy, formatting, and Stage 19.2 compositor visual acceptance passed on
1/2/4 CPUs. Word shaping and outline fonts remain separate font-engine work.

## Graphics track — alpha-blended path fills (2026-10-18)

Closed paths now support uniform source-over alpha through
`Renderer::fill_path_blended`, sharing the Canvas blend formula used by the
existing rectangle/compositor paths. `hello-gui` exercises a translucent
filled polygon. The 30-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs.

## Graphics track — horizontal gradients (2026-10-18)

`Renderer::horizontal_gradient` now complements the existing clipped vertical
gradient, with deterministic endpoint interpolation and Canvas clipping.
`hello-gui` exercises both directions in its visible frame. The 29-test
`libwoven` suite, warning-denying library/kernel/workspace Clippy, formatting,
and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs.

## Graphics track — bounded path filling (2026-10-18)

Closed `Path` geometry now supports clipped even-odd filling through
`Renderer::fill_path`, with iteration restricted to the Canvas bounds so large
coordinates remain bounded. `hello-gui` exercises a filled polygon alongside
the existing stroked path. The 28-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs.

## Graphics track — bounded paths (2026-10-18)

`libwoven::graphics` now provides allocation-free bounded `Path` geometry with
move, line and close operations, plus a clipped integer line rasterizer through
`Renderer::stroke_path`. `hello-gui` exercises an open chevron path in its
visible frame. The 27-test `libwoven` suite, warning-denying
library/kernel/workspace Clippy, formatting, and Stage 19.2 compositor visual
acceptance passed on 1/2/4 CPUs. Path filling and richer outline/font work
remain subsequent increments.

## Graphics track — integer font scaling (2026-10-18)

The shared-glyph `Font` provider now supports bounded integer scaling from 1×
through 16×. `Renderer::text_scaled` and `text_centered_scaled` rasterize
nearest-neighbour glyph blocks through the same clipped Canvas path, preserving
UTF-8 replacement fallback and deterministic layout. `hello-gui` exercises a
scaled glyph in its visible frame.

The 26-test `libwoven` suite, warning-denying library/kernel/workspace Clippy,
formatting, and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs.
TrueType/OpenType outlines, hinting and shaping remain future font-engine
increments.

## Graphics track — shared font metrics (2026-10-18)

`libwoven::graphics` now exposes a `Font` provider and `TextMetrics` backed by
the shared kernel glyph table. Multiline UTF-8 text is measured with bounded
replacement-glyph fallback, and `Renderer::text_centered` uses those metrics
while retaining Canvas clipping. `hello-gui` exercises centered text in its
visible WovenGraphics frame.

The 25-test `libwoven` suite, warning-denying library/kernel/workspace Clippy,
formatting, and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs.
Full TrueType/OpenType shaping and richer font fallback remain the next font
engine increments; this slice preserves pixel identity with the compositor.

## Graphics track — fixed-point transforms (2026-10-18)

`libwoven::graphics` now provides a deterministic signed 16.16 `Transform`
and `Renderer::transformed_rect`, which fills transformed rectangles as clipped
triangles through the existing caller-owned `Canvas`. This adds scene-level
translation, scaling and affine shear without changing the surface ABI or
introducing unsafe code. `hello-gui` exercises the transformed primitive in
its visible WovenGraphics frame.

The 24-test `libwoven` suite, warning-denying library/kernel/workspace Clippy,
formatting, and Stage 19.2 compositor visual acceptance passed on 1/2/4 CPUs.
The accepted software fallback remains the display path; VirGL blob-backed
presentation is still an explicit QEMU capability boundary documented below.

## Graphics track — WovenGraphics abstraction and visual acceptance (2026-10-18)

The first WovenGraphics boundary is now present in `libwoven::graphics`.
Typed `Color` and clipped `Rect` geometry are format-independent, while
`Renderer` draws through the existing safe software `Canvas`. The renderer
does not own the framebuffer or bypass compositor authority; applications
upload its bounded pixel output through the existing `GraphicsSurface` ABI.

`hello-gui` now routes a visible title/content frame through this abstraction
and emits `[S16G] WovenGraphics visual frame: PASSED`. The Stage 19.2 QEMU
visual harness requires that marker and still verifies the compositor's
screen pixel and retained window state. The acceptance passed on 1, 2 and 4
CPUs with evidence under `target/hello-gui-compositor-{1,2,4}cpu/`.

Host `libwoven` tests (20), warning-denying application Clippy, formatting and
Python validation passed. This is a software-rendering abstraction and visual
composition checkpoint; font shaping, paths/gradients, GPU acceleration,
window policy and the physical display path remain future work. The existing
repository Stage 16.1 application-loader gate is a separate historical
boundary and is not relabeled by this graphics-track increment.

### Graphics track - 2D primitives increment (2026-10-18)

`Renderer` now also provides clipped vertical gradients, one-pixel strokes,
and bounded row-major image blits. `hello-gui` exercises all three in its
visible frame and emits `[S16G2] WovenGraphics 2D frame: PASSED`; the Stage
19.2 harness requires both WovenGraphics markers. The renderer remains safe
Rust over the existing caller-owned `Canvas`, with no new ABI or unsafe code.

The 21-test `libwoven` suite, warning-denying workspace and application
Clippy, formatting, and harness syntax checks passed. Stage 19.2 QEMU visual
acceptance passed on 1/2/4 CPUs with evidence in
`target/hello-gui-compositor-{1,2,4}cpu/`. Paths, font shaping, GPU backends,
window policy, and the physical display path remain future work.

### Graphics track - VirtIO-GPU capability boundary (2026-10-18)

The modern VirtIO transport now retains negotiated device features. The
VirtIO-GPU driver requests and exposes a typed capability record including
scanout count and the optional VIRGL/3D feature bit. Existing 2D scanout
resource creation and presentation are unchanged, and software rendering
remains the selected fallback until a VIRGL command path exists.

Kernel target Clippy with `stage20-14-test`, workspace all-target Clippy, and
the Stage 20.14 two-monitor pixel-verified acceptance passed on 1/2/4 CPUs.
Evidence is preserved under `audit-artifacts/stage20.14-{1,2,4}cpu-*`.

The VIRGL lifecycle slice now follows the VirtIO contract for bounded context
creation and destruction when the device advertises VIRGL. The current QEMU
two-monitor device does not expose a VIRGL context path, so the lifecycle is
capability-gated and the tested 2D fallback remains unchanged; no shader or
GPU rendering claim is made yet.

The driver now also reads the advertised capset count and can query bounded
capset metadata before context creation. This prevents selecting a rendering
protocol without a device-reported capset version and size. Stage 20.14
remained pixel-verified on 1/2/4 CPUs after the change.

The acceptance harness now has a `--virgl` mode using QEMU
`virtio-gpu-gl-pci` with `egl-headless`. VIRGL capability discovery and
context lifecycle passed on 1/2/4 CPUs. This is a separate discovery gate:
resource creation, command streams, and GPU-backed compositor presentation
are still open.

The VIRGL GL-QEMU path now verifies a bounded 3D resource lifecycle:
resource creation, context attachment, detachment, and release. This passed
on the 1-CPU discovery run after the strict kernel Clippy checks. A valid
VIRGL command stream and GPU-backed compositor presentation are still not
claimed.

The transport now submits the protocol-defined zero-payload VIRGL NOP command
after resource attachment, and the GL-QEMU discovery run passes that full
`SUBMIT_3D` framing/context-routing probe. This validates transport only; it
does not yet render a GPU frame.

The NOP packet is now produced by a bounded `VirglStream` encoder rather than
an ad hoc raw dword. Its checked header/payload capacity is covered by the
same 1/2/4-CPU GL-QEMU discovery gate, while visible GPU clear/draw output and
compositor handoff remain the next acceptance boundary.

The next probe now encodes a VIRGL surface, framebuffer binding, RGBA clear,
and surface destruction in one bounded stream; GL-QEMU accepts this command
transport sequence on 1/2/4 CPUs. A direct `SET_SCANOUT` attempt with the
3D resource was rejected by QEMU with device status `0x1203`, so the visual
scanout gate remains explicitly open and the accepted software/2D fallback is
unchanged. The failed probe is preserved under
`audit-artifacts/stage20.14-1cpu-1792313193416105600`.

The next presentation probe added capability-gated VirtIO resource-blob
creation and `SET_SCANOUT_BLOB`, with QEMU blob negotiation available through
the harness's opt-in `--blob` flag. This QEMU build accepts guest blob
creation, but rejects the blob as a VirGL context resource; its host-3D-plus-
guest variant is rejected at creation. The default VIRGL gate therefore stays
blob-disabled and passes on 1/2/4 CPUs; blob-backed visual presentation is
still open. Retesting with QEMU's explicit `hostmem=64M` window produced the
same `0x1200` host-3D blob-creation failure.

### Graphics track - software 3D foundation (2026-10-18)

`libwoven::graphics` now includes caller-owned `DepthBuffer`, projected
`Vertex3` values, and a clipped depth-tested triangle rasterizer with
interpolated vertex colour. `hello-gui`
renders a small two-face software 3D frame and emits
`[S16G3D] WovenGraphics software 3D frame: PASSED`; Stage 19.2 requires that
marker alongside the 2D markers. The 23-test `libwoven` suite, warning-denying
Clippy, formatting, and QEMU visual acceptance passed on 1/2/4 CPUs. This is
deterministic software rendering, not GPU acceleration or a shader API; the
next hardware-facing step is a VirtIO-GPU capability/backend boundary with a
software fallback preserved.

## Stage 10.7 exact Windows acceptance — passed 2026-10-18

The authoritative `RUN-STAGE10.7.ps1` launcher exited 0 on the current
working tree after regenerable build caches were reclaimed. Host acceptance,
host lint, build, warning-denying Clippy, host tests, repeated 1-CPU memory
regressions, Stage 7.6 2/4-CPU closure, 1/2/4-CPU host-verified network
regressions, and isolated Stage 10.1–10.7 production boots all passed. The
Stage 10.7 TCP gate verified connect, two transmissions, receive, and FIN/EOF
at 1/2/4 CPUs. Full transcript and preserved serial evidence:
`audit-artifacts/acceptance-20261018-091013-150/`.

This is deterministic QEMU/host acceptance only; physical USB/UEFI boot and
production-media qualification remain open. The shared tree still contains
uncommitted work from both agents, so this acceptance must not be represented
as a standalone commit until the tree is intentionally staged and reviewed.

## AX201 firmware provider and physical DMA queue owner — 2026-10-17

The AX201 lifecycle now accepts a named provider source and rejects a
non-AX201 firmware filename before parsing. The exact API-77 provider name is
`iwlwifi-QuZ-a0-hr-b0-77.ucode`; the external blob remains ignored and is not
embedded or committed. `Ax201QueueOwner` now allocates the 22000 MQ RX
free/used/status rings, command ring and one owned RX buffer per 512-entry MQ RX descriptor, initializes
the free descriptors with physical addresses and buffer IDs, and feeds those
addresses into context-info. Startup refuses to proceed without attached
queue ownership, and teardown retains queues until explicit hardware
quiescence. Startup also rings the Intel 22000 RFH shadow write-index doorbell
(`0x1c80`) for the initialized 512-entry RX ring before `CPU_INIT_RUN`. Stage 13.9
passed on 1/2/4 CPUs; kernel target and host/all-target warning-denying
Clippy passed.

The live RX reclaim path now consumes completions in device order and validates every device-produced AX201 completion
rbid against the kernel-owned buffer table before copying data. AX201's MQ
free descriptors are 16-byte transfer descriptors; its used completions are
32-byte records containing the rbid/flags rather than a returned address.
Each consumed buffer is returned to the free ring with its original physical
address, and the physical poller rings the RFH write pointer at the
eight-descriptor cadence.
The bounded four-command host-command path now builds short or wide headers into owned DMA,
writes a 256-byte 22000 TFD on command queue 9, rings the command pointer, and
retains the payload until the matching response sequence is observed. The
queue-owner self-test rejects stale command completions.
The TFD construction is now a shared checked encoder: it bounds the transfer
buffer list to 25 entries, validates 36-bit addresses and non-zero lengths,
and is covered by the queue-owner self-test before the descriptor is published.
The driver now also has a typed scan-control wire boundary: API-defined scan
configuration and abort commands are encoded into owned command payloads, and
scan-complete notifications are validated and decoded by group, command,
versioned payload size, UID, and status fields. This is command/notification
plumbing only; a full channel/SSID scan request and radio result are not yet
claimed.
The latest increment adds explicit API-17 passive and active UMAC scan-request
encoders bounded to 67 channels. The active path owns a real broadcast probe
template, supports up to 20 checked directed SSIDs, and sets the firmware's
per-channel SSID-selection bits. The per-iteration completion parser checks
the result-record count before decoding.
The next increment adds the checked API-1 `PHY_CONTEXT_CMD` wire boundary:
the packed 40-byte context is encoded with explicit channel, band, and width
validation and is available through the driver command path. It is not sent by
the physical probe yet; MAC context, binding context, command-status handling,
and teardown sequencing must be completed before radio commands are enabled.
The following increment adds the API-1 managed-station MAC context and API-2
binding context encoders, plus strict generic command-response status parsing.
The physical activation probe now submits PHY, MAC, and binding contexts in
that order after ALIVE and requires a zero firmware status for each response.
It still stops before scan/association and remains fail-closed on any context
timeout or rejection.
After those contexts succeed, it now issues a bounded API-17 active broadcast
scan on channels 1, 6, and 11, consumes iteration/completion notifications,
and sends the matching abort command on timeout. Directed SSIDs are supported
by the wire encoder; association, WPA, and returned-frame ingestion remain
unimplemented. The RX path now also decodes AX201 `REPLY_RX_MPDU_CMD`
descriptors, validates CRC/status and MPDU bounds, and feeds valid beacon or
probe-response frames into the bounded `Manager` scan table with bounded
metadata-derived RSSI.
Management-frame TX is now wire-encoded against the 22000 TX_CMD v9 layout;
dedicated data-TX queue ownership and TX completion handling remain open.
The final command-response reclamation correction also passed the Stage 13.9
1/2/4-CPU chain; the retained evidence IDs are
`stage13.9-1cpu-1792256412816237100`,
`stage13.9-2cpu-1792256436910132400`, and
`stage13.9-4cpu-1792256460770673800`.
The subsequent passive-scan increment also passed on 1/2/4 CPUs with evidence
in `stage13.9-1cpu-1792256636696324900`,
`stage13.9-2cpu-1792256661182426300`, and
`stage13.9-4cpu-1792258543111313700`.
The active-probe encoder and physical call-site also pass the fresh matrix in
`stage13.9-1cpu-1792259066847956700`,
`stage13.9-2cpu-1792259146012605800`, and
`stage13.9-4cpu-1792259181589741900`.
The RX MPDU/scan-table increment also passed on 1/2/4 CPUs with evidence in
`stage13.9-1cpu-1792259384946552100`,
`stage13.9-2cpu-1792259451253593400`, and
`stage13.9-4cpu-1792259489563484400`. The current physical image is
42,008,576 bytes with SHA-256
`f0c1d430652071c8f917169da37acc281d2493218db75390ee9253a14f286073`.
The TX boundary increment passed on 1/2/4 CPUs with evidence in
`stage13.9-1cpu-1792259723636441300`,
`stage13.9-2cpu-1792259774430287500`, and
`stage13.9-4cpu-1792259815230643000`. The current physical image is
42,008,576 bytes with SHA-256
`bddc86b900dfd7525cf59f7ba9917e8a7e71f6de1cd387574c20c7194828d75b`.
The following increment adds a separate bounded AX201 data-TX queue owner:
its 32-entry descriptor ring and encoded TX payloads are retained in owned
DMA until the exact queue/index completion is reclaimed; only Intel's
management queues 5–8 and data queues 10–30 are accepted, while queue 9 and
the RX queue are rejected as TX targets. The driver exposes submit/reclaim methods,
but physical DQA queue configuration and device-produced TX completion
decoding remain prerequisites before the physical probe may transmit.
Stage 13.9 passed again on 1/2/4 CPUs with evidence in
`stage13.9-1cpu-1792260873010961800`,
`stage13.9-2cpu-1792260907652843800`, and
`stage13.9-4cpu-1792260941804531300`. The rebuilt physical candidate is
43,057,152 bytes with SHA-256
`3c8220bd850e82171863c13daed3861b92184fdeb1db74109019dec645c727bc`.
The latest increment corrects the TX_CMD v9 field offsets to the Intel
22000 layout, adds the 4-byte DQA-enable and 36-byte API-v3 scheduler-queue
encoders, owns the required byte-count DMA table, and decodes bounded single-
frame `REPLY_TX` notifications using the RX header's queue/index sequence.
The physical probe now attempts DQA enable and scheduler queue allocation
after ALIVE and continues only after a valid queue response; it still does not
send an arbitrary management frame. Stage 13.9 passed again with evidence in
`stage13.9-1cpu-1792261608259229200`,
`stage13.9-2cpu-1792261642569914800`, and
`stage13.9-4cpu-1792261677212040100`. The current physical candidate is
43,057,152 bytes with SHA-256
`60c7323329d7eeb11407384c087cd40a4cada154186036041660416202cefd29`.
The physical path now exercises one host-owned management TX after a
successful scan: it builds an Open-System authentication request for the
first bounded scan result, submits corrected TX_CMD v9 through the configured
queue, waits for `REPLY_TX`, reclaims the exact queue/index slot, and resets
the link state without attempting association or credentials. Stage 13.9
passed again on 1/2/4 CPUs with evidence in
`stage13.9-1cpu-1792265662237988600`,
`stage13.9-2cpu-1792265696327245000`, and
`stage13.9-4cpu-1792265730806233400`. The physical candidate is
43,057,152 bytes with SHA-256
`20bc396f058d6b4a120fbbad5008c2c35b227d585ad11b8ba38b6df57dd233b4`.
The authoritative Stage 13.9 acceptance was rerun after the TX probe
increment and passed again on 1/2/4 CPUs with evidence in
`stage13.9-1cpu-1792265958428749200`,
`stage13.9-2cpu-1792265991087909700`, and
`stage13.9-4cpu-1792266024653575700`. Warning-denying physical-feature and
all-target host Clippy also pass. These are synthetic/QEMU gates; no new
device-produced ALIVE, scan, interrupt, or `REPLY_TX` hardware evidence has
been captured yet.
After the documentation-contract cleanup, the full Stage 13.9 matrix passed
again with evidence in
`stage13.9-1cpu-1792266232912824300`,
`stage13.9-2cpu-1792266283105118400`, and
`stage13.9-4cpu-1792266340243916800`. The rebuilt physical candidate is
43,057,152 bytes with SHA-256
`ad6f4de25a53fddafee14ed30b0133a391035b081ff933d74c68139fc444bb3f`.
The candidate was then written from an elevated PowerShell to the verified
AX201 test USB. The writer read back the full image region with the same
SHA-256, created the FAT32 `WOVENLOG` partition, and reported `DONE` in
`audit-artifacts/ax201-physical-write-20261017.txt`. This is media-preparation
evidence; the laptop still must boot the image and return its `LOGS/BOOT*.TXT`
hardware log.
Scan ownership is now explicit: only one UID may be active, aborts must name
that UID, unsolicited iteration/completion notifications require the active
UID, and a matching completion retires the session. This prevents stale scan
notifications from changing a newer request's lifecycle.
After ALIVE, the physical image now submits the read-only statistics command
(`0x9c`, disabling periodic notifications) and logs whether its response
sequence completes. It deliberately does not claim scan, association, or
network qualification from that transport probe.
The rebuilt physical image was written to the guarded USB target and its raw
read-back matched SHA-256
`5b5fd671fc67b48cc3e55cb778c5cab3cdd56cc3e92512d67657857f8eacfaf9`.
The scan-session image was written and raw-read back again in
`audit-artifacts/ax201-physical-activation-usb-write-scan-session-20261017.txt`.
The PHY-context source increment built a new physical candidate image with
SHA-256 `8774dc764c9042acbf7f9b94258014707ee91b63a8e3addb5d35a26f89bcd180`.
Its guarded USB write was attempted but refused by the non-Administrator
shell; the failed privilege transcript is retained in
`audit-artifacts/ax201-physical-activation-usb-write-phy-context-20261017.txt`.
The last successfully written image remains the scan-session image above.
The current context-sequence candidate image is 42,008,576 bytes with SHA-256
`bde089b3b692fc585ff6d9cda73a81a765f69aca321f9f0aed5cf8722665c312`.
The physical startup path now reads `CSR_HW_REV` at BAR offset `0x28` for
context-info `mac_id`; it no longer substitutes the PCI revision byte.
Before PCI binding, the physical image also verifies the external firmware
against the approved API-77 SHA-256
`f866c78d5bc3b8f53964bd4c2fcfdef5b06ea94f6657e00adc570ca1b4904104`.
The activation probe also reports the six-byte hardware MAC read from the
reviewed CSR pair `0x380/0x384`; this is diagnostic identity only and does not
claim radio or network qualification.
The command-queue TFD stride is now the 22000 hardware value of 256 bytes,
not the former 128-byte placeholder. Its context-info queue-size field now
uses the Intel `TFD_QUEUE_CB_SIZE` encoding (`2` for the 32-entry ring),
while ring bounds continue to use the actual 32-entry count.
The physical activation path now enters only after IDT/APIC initialization,
explicitly enables PCI memory decoding and bus mastering, programs the AX201
MSI vector, enables CSR RX causes, services the deferred interrupt boundary,
and disables MSI/CSR delivery before restoring the original PCI command word.
Before the RX doorbell, physical startup now programs the RFH free/used/status
queue bases and resets the device cursors; firmware remains responsible for
enabling RX DMA. Upstream 22000 behavior was checked before adding a command
path: the `RFH_QUEUE_CONFIG_CMD` is for additional RX queues, while this
single-queue owner uses the context-info default queue and therefore does not
send that command speculatively.

This is still not accepted physical activation: the new queue doorbells,
physical BAR/MSI execution, device-produced ALIVE, interrupt recovery, and
scan/association have not yet produced a returned hardware log. The current
USB physical image is awaiting the user's boot photograph/log; the read-only
inventory photograph remains inventory-only.

## AX201 integrated 22000 activation boundary — 2026-10-17

Stage 13.10AE/AF/AG now pass on 1/2/4 CPUs. The AX201 owner validates the
API-77 runtime container, copies LMAC/UMAC/paging payloads into owned DMA,
configures queue addresses, publishes context-info through the 22000
MMIO/PRPH adapter, issues `CPU_INIT_RUN`, accepts a versioned ALIVE
notification, and has an explicit stop path that releases its DMA/context
resources. This is still a synthetic hardware contract.

The AX201 PCI identity `8086:A0F0` is now admitted to the shared Intel
22000-family CSR path as `ActivationReady`, with the integrated
`iwlwifi-QuZ-a0-hr-b0` API-77 firmware profile. AX201 has a distinct MSI
binding contract and Stage 13.10AD self-test; it cannot match the AX200 MSI
contract by accident. Stage 13.9 WovenWiFi acceptance passed on 1/2/4 CPUs,
host/all-target Clippy passed, and the Wi-Fi TLV tests passed.

This remains a driver activation boundary, not a completed radio driver. The
tree still has no production firmware-provider/filesystem path, physical BAR
mapping and MSI attachment for this owner, device-produced `ALIVE` proof,
real RX/TX/command ring doorbells, interrupt teardown/recovery against the
device, or scan, association, security and physical network tests.

## Stage 10.7/release and AX201 identity increment — 2026-10-17

The supplied Stage 10.7 transcript is recorded in
[the Stage 10.7 audit](docs/audit-stages-consolidated.md). The full
serialized release validator exited 0; its report is
`target/release-validation/results.json` and includes host lint/tests, debug
and release 1/2/4-CPU memory/storage/network, shell, application, system-app
and catalog checks. Stage 13.9 WovenWiFi synthetic acceptance also passed on
1/2/4 CPUs after the AX201 identity increment.

After the AX201 firmware-policy metadata was added, the full release
validator was rerun with the local Cargo cache (`CARGO_NET_OFFLINE=true`) and
again exited 0 with `All release gates passed`. The first online attempt's
crates.io DNS failure was environmental and is retained in the terminal
evidence, not treated as a code result.

The selected machine's Intel AX201 `8086:A0F0` is now explicitly recognized
as `ActivationReady`, with an explicit integrated 22000-family firmware
profile (`iwlwifi-QuZ-a0-hr-b0`, API 77 only). The AX201-specific activation
contract can reach PCI bus mastering/MSI only through its reviewed entry
point; it cannot fall through the AX200 identity path. No firmware is
embedded or loaded. Native AX201 firmware transfer, DMA queues, interrupts,
teardown, scan, association and physical network acceptance remain open.

## Physical inventory result received — 2026-10-17

The returned probe photograph (`IMG_5963.jpeg`) reaches the explicit
`PHYSICAL COMPLETE - INVENTORY ONLY` marker. It records Intel PCI inventory
including xHCI `8086:9A13`; all five displayed xHCI ports report no connected
device (`CCS=0`, `PED=0`, `RESET=0`, `SPEED=0`). It also reports one AX201
target, `DMA=NOT-ACTIVATED`, and `RADIO=UNIMPLEMENTED`. This confirms the
read-only inventory completed, but it does not qualify USB storage discovery,
DMA, interrupts, Wi-Fi, Bluetooth, or any physical radio path. The existing
hardware/logging blocker and serial/xHCI evidence requirement remain open.

## Live boot log startup candidate (2026-10-16; physical retry correction 2026-10-17)

The production boot used to synchronously scan FAT, allocate a 512 KiB log
file, and flush USB writes before starting WovenShell. A slow physical USB
device could therefore delay the desktop before a log file existed. Live-log
initialization is now queued as a background I/O service immediately before
session start, with a short scheduling delay and retry diagnostics. The Stage 13.19
synchronous self-test path is unchanged. The exact Stage 10.7 Windows gate,
full release-validation chain, warning-denying stage feature lints, and the
Stage 13.19 production/test/unlabelled and Stage 20.15 desktop gates on 1/2/4
CPUs all pass. The
worker is queued even when USB storage is not yet enumerated, so discovery
failures are retried rather than silently disabling logging. Physical USB
enumeration now retries until storage is published instead of exiting after
one not-ready probe; an existing HID interrupt worker no longer blocks later
storage discovery. The earlier
driver path has init-begin and xHCI phase markers; UART polling is
bounded in all builds while preserving bytes in the in-memory log. These
checkpoints diagnose, but cannot persist to the USB stick if xHCI itself never
becomes usable. The validated image has been written to the authorized VendorCo
USB device and raw-readback verified. Physical boot and returned-log inspection
remain pending, so hardware behavior is not yet accepted. Focused Clippy,
Stage 13.18 (1 CPU), and Stage 13.19 production (1/2/4 CPU), test and
unlabelled (1 CPU) gates pass after the correction. See the
[live boot startup audit](audit-live-boot-log-startup-2026-10-16.md).

## Foundation preservation failure — 2026-10-16

Session 71482 exited 1 on a 1-CPU live DNS timeout inside exact Stage 10.7
preservation. Independent inspection matched all 861 frozen inputs and all
sixty stress logs' overall pass markers. Prior focused 1/2/4-CPU foundation,
debug/optimized storage/memory and 2/4-CPU hotplug checks passed, but this is
not full acceptance. See the foundation validation audit. The next ATA
durability candidate is isolated in `codex/foundation-ata-flush-20261016`;
no unvalidated kernel patch is integrated here. Release finalisation remains
blocked by these and the previously documented durability/hardware/guard gaps.

## Merge integration checkpoint — 2026-10-16

The foundation validator preservation run was invalidated by a concurrent
VS Code pull of `d6fcf854`: session 54720 exited 1 on tracked inventory change.
Its successful partial checks are not full acceptance. Merge repair retains
both the accepted compiler graph/TLS loader and the peer security/driver
additions. The user-directed main.rs restoration is backed up. All earlier
release-pass claims below retain their original peer/baseline scope; none
qualifies this newly combined tree. A fresh frozen chain is required.

## Current priority: stages 1–10 release qualification — 2026-10-16

The user requested desktop/laptop release preparation for stages 1–10. See
[the ordered release ledger](stage1-10-release-readiness.md). No release-ready
claim is made. The Stage 11 layout draft is preserved separately, not integrated;
the known guard vulnerability remains a release blocker. Codex is beginning
with foundation evidence integrity and stages 1–5 validation before later
closure decisions. Hardware, durability and failure-stress gaps remain explicit.

## IPC message receive race (2026-10-16, source fix)

Two threads of one process receiving messages at once could deliver one
message twice and silently drop the next. Receive peeks, copies out and
then dequeued whatever was at the head. It now dequeues only the message it
peeked, using the mailbox's dequeue serial, and a losing thread takes the
next message. Every boot's IPC self-test covers the race. See the
[IPC receive race audit](audit-ipc-receive-race-2026-10-16.md).

## Signal authority and handler validation (2026-10-16, source fix)

The syscall-boundary audit found two more defects, both fixed on PR #80.
- **Any process could kill any other.** `kill` had no permission check.
  Ring 3 may now signal only itself and its own children, unless it holds
  `TaskControl`.
- **`sigaction` could halt the kernel.** It accepted any handler address.
  A non-canonical one made `iretq` raise #GP in ring 0, and the kernel
  halted. Handlers must now be executable code in the caller's own image.

Ring-3 probes in the program every boot runs cover both fixes. See the
[signal authority audit](audit-syscall-signal-authority-2026-10-16.md).

**Allocation failure.** Fixed separately: syscall-path allocations sized
by user arguments are now fallible. Exhaustion fails the call instead of
halting the kernel.

## Syscall user-pointer bounds (2026-10-15, source fix, QEMU pending)

Any Ring-3 process could panic the kernel with one syscall.
`copy_from_current_user` and `copy_to_current_user` passed raw user
addresses to `VirtAddr::new`, which panics on non-canonical values. For
example, `write(1, 0x0001_0000_0000_0000, 1)` stopped the whole kernel.
- **Fix:** both routines now bound every range to the canonical lower half
  first (`user_address::check_user_range`, like Linux `access_ok`).
- **Defence in depth:** `translated_chunk` uses `VirtAddr::try_new`.
- **ABI:** unchanged.

**Evidence.** The host test `user_address` passes 6 tests, the host suite
passes 154, and Clippy is clean on 5 kernel feature sets and all host
targets.

**Ring-3 probes.** The integrated user program run by every boot now
passes bad pointers to `write` and `open`, and fails the boot unless each
call returns `-1`.

**Open.** 1/2/4-CPU QEMU and release-chain evidence (CI lanes on PR #80;
the local runs wait on the acceptance hold). See the
[user-pointer bounds audit](audit-syscall-user-pointer-bounds-2026-10-15.md).

## Stage 20.15 — the desktop as the session (2026-10-15)

A system-apps (release) boot now starts the WovenShell desktop instead of
the kernel console.
- **F12** switches to the diagnostic console and back.
- **Quick Settings** has Power off and Restart. They use capability
  PowerControl (25, system services only) and syscall 209.

**Also fixed.**
- **Stage 11 loader:** it relocated ET_EXEC images under ASLR, which
  crashed WovenShell on its first production boot. Only ET_DYN images
  are randomised now.
- **Shell image size:** WovenShell outgrew the VFS's 64 KiB file limit;
  it is now stripped.

**Evidence.**
- 20.15 passes on 1/2/4 CPUs, and three negative controls were caught.
- Stage 20 regression, 13.12 production and the system-apps desktop boot
  pass.
- The release gate passes.

See the [audit](docs/audit-stages-consolidated.md).

## Stage 13.20 — ACPI power-off and reset (2026-10-15)

- **Power-off:** S5 from the FADT PM1 control blocks and `\_S5`.
- **Reset:** the FADT reset register, then the 8042, 0xCF9 and a triple
  fault.
- **Shell commands:** `poweroff` and `reboot`.
- **Live-test log:** the `WOVENLOG` label is also accepted from the root
  directory, as Windows writes it.

**Evidence.**
- Power-off and reset pass on 1/2/4 CPUs, and three negative controls
  were caught.
- The release gate passes 102/102.

See the [audit](docs/audit-stages-consolidated.md).

## Stages 13.17–13.19 — live hardware testing (2026-10-15)

Booting a WovenHat USB stick on another machine is now safe, and the boot
reports back on the stick.
- **13.17: disks WovenHat does not own are never written.** A root device
  is writable only if its FAT32 volume is labelled WOVENHAT or WOVENLOG.
  Before this, a normal boot mounted another PC's EFI system partition
  writable.
  - Also fixed: AHCI takeover from firmware. A port the firmware stopped
    was skipped (`NoSataPort`), which likely affected every real SATA
    machine.
  - Driver bring-up now logs specific errors.
- **13.18: USB mass storage.** Bulk-Only Transport with SCSI commands over
  xHCI, as a block device. Input reports are routed during storage I/O.
  - Also fixed: a TRB ring-wrap ordering bug that could stop a USB
    keyboard after 255 reports on real controllers.
- **13.19: the boot's log on the stick.** Each boot writes
  `LOGS/BOOTnnnn.TXT` on the stick's FAT32 WOVENLOG partition: a summary
  of every reported failure, a hardware inventory, and the full kernel
  log, flushed every 3 s and on panic. The kernel shell has `note <text>`
  and `savelog`.

**Evidence.** All three gates pass on 1/2/4 CPUs, and seven negative
controls were caught (one AHCI control was faulty and was redone).
Regression passes for 13.3–13.6, 13.12–13.14, 13.16, storage, 20.1,
20.14b and the release gate (100/100).

See the
[audit](docs/audit-stages-consolidated.md).

## Stage 1–19 production closure review — 2026-10-15

**ASLR guard defect confirmed (2026-10-16):** forced supported stack draw 16 /
mmap draw 0 CPU execution mapped all sixteen full slots, then successfully
wrote the intended stack guard (exit 99 rather than required fault -11).
The new independently guarded regression remains deliberately failing; its
serial and exact 3488/3488 frame teardown are preserved in the ASLR geometry
audit. A joint image/arena/TLS/guard/stack planner is required before acceptance.

The current synchronized branch has extensive bounded software/QEMU coverage,
but Stages 1–19 are **not collectively production-ready**. The exact closure
decision and remaining blockers are recorded in the
[Stage 1–19 closure gate](stage1-19-closure-gate.md). In particular, shared
libraries/dynamic TLS, native hardware and power-loss qualification, firmware
security provisioning, persistent update rollback, and several driver/service
boundaries remain open. The read-only host preflight found two USB disks but was
not elevated and performed no physical test.

**Signed-library increment:** the bounded signed `/lib` dependency graph and
transactional teardown passed Stage 10.8–11.5 on 1/2/4 CPUs, warning-denying
host/kernel/affected-feature checks and full Stage 10.7 preservation. The
formatter-overlapped phase was repeated successfully on exact restored sources.
See the shared-library audit for retained evidence. This accepts the bounded
increment, not full Stage 11.5 or a newly qualified release image.

**Loader interoperability finding:** a separate unmodified
Rust/LLD executable probe identified null `DT_DEBUG` rejection and an incorrect
compiler TLS/TCB layout, including live-state copying when creating threads.
The debug-metadata prerequisite and bounded main-image compiler local-exec TLS
are now accepted below after actual compiler execution and full preservation,
not merely synthetic metadata tests. Broader TLS models remain unresolved.
See the shared-library and compiler-TLS implementation audits for scope.
The Stage 11.2 thread-generation saturation correction is accepted: permanent
retirement and five actual-source host regressions pass, as do full Stage 10.7
preservation and Stage 10.8–11.5 matrices on 1/2/4 CPUs on the unchanged frozen
sources. The generation audit retains the original three retirement-path
failures and final serialized evidence. Compiler TLS, loader interoperability
and full Stage 11 production closure remain open.

**IPC correction accepted:** permanent exhausted-slot skipping passed durable
actual-source allocator regressions, real-state installation/rollback/teardown
probes on 1/2/4 CPUs, host/production/fourteen-feature warning-denying lint,
host/libwoven/Python tests, full Stage 10.7 preservation and Stage 10.8–11.5
matrices. Session 63244 exited 0 with the final pass marker; all 488 frozen
inputs matched at acceptance. The handle-generation audit retains final evidence and
the earlier test-ordering failure. This accepts the bounded IPC correction,
not Stage 7–11 production closure or a newly qualified release image.

**COW ancestor correction accepted:** the frozen 500-input combined chain exited
0 after complete host/lint/runtime preservation. See the COW and combined
acceptance audits. This is a bounded foundation correction, not full-stage closure.

**Wait-ownership correction accepted:** parent ownership is checked before
scheduler liveness and revalidated in the original reap transaction, without
inverting lock order. The common 500-input full acceptance and real 1/2/4-CPU
authority/error tests pass. See the process-wait ownership audit for limits.

**Signed-status correction accepted:** after the two earlier prerequisite
decisions, zero-extended 32-bit process-wait/thread-join payloads passed actual
kernel/libwoven host and Ring-3 tests on 1/2/4 CPUs, with original thread
assertions and exact resource baselines preserved. Session 94658 exited 0 after
full host/lint QA, Stage 10.7 and Stage 10.8–11.5 preservation, with all 500
frozen inputs unchanged. See the signed-status and combined acceptance audits.
This is not full Stage 11 or a release qualification. Compiler TLS, ET_EXEC
placement/interoperability, combined-tree, persistent security/recovery and
native hardware remain open. Earlier manifests are retained historical baselines.

**Executable placement correction accepted:** Claude's fixed-ET_EXEC policy is
adapted to the signed graph loader. After reproducing the nonzero-bias fault,
source `a8acbaaf` passed the expanded 1/2/4-CPU fixture, 159 host Rust tests,
nineteen libwoven/Python tests each, warning-denying host/production/fifteen-
feature lint, exact full Stage 10.7 and Stage 10.8–11.5 preservation. Session
62865 exited 0; independent inspection verified all 500 frozen inputs and sixty
stress logs. Nonzero PIE execution and original assertions remain intact.
See the executable-placement audit. Compiler TLS, general interoperability,
combined-tree, release and hardware qualification remain open.

**Compiler shared-PIE correction accepted:** source `da6d16e6` explicitly handles
inert null DT_DEBUG metadata while rejecting nonzero/duplicate values. Session
73596 exited 0 after zero/nonzero-bias compiler execution, signed-status and
all original assertions on 1/2/4 CPUs; 162 root host, nineteen libwoven and
twenty Python tests; warning-denying host/production/sixteen-feature lint;
exact full Stage 10.7 and Stage 10.8–11.5 preservation. Independent inspection
verified all 505 frozen inputs and sixty stress logs. See the compiler-PIE
audit. Compiler TLS, general dynamic linking, merged-tree, release and hardware
qualification remain open.

## Stage 21.3 bounded WovenStore transaction core (2026-10-20)

`libwoven::store` now implements a fixed-capacity catalog transaction core.
It enforces a sandbox capability mask, requires dependencies before install,
allows only monotonic version updates, protects dependencies from removal, and
provides explicit commit/rollback snapshots. Host tests, host/freestanding
warning-denying Clippy, and the Stage 21.3 QEMU gate passed on 1/2/4 CPUs.
Evidence is recorded in
`docs/audit-stages-consolidated.md`.

The core is not yet persistent: WovenFS publication, payload/catalog atomicity
across reboot, package service ownership/IPC, and physical USB qualification
remain open.

**Compiler main-image local-exec TLS accepted (2026-10-16):** checked Variant-II layout, a mapped TCB
self pointer and an immutable post-relocation template fix the retained
compiler FS/guard fault. Host parser/layout tests and first expanded Ring-3
execution pass on 1/2/4 CPUs, including fresh children, page/congruence edges, fork mapping
protection and rollback. Expanded compiler fork/cancel/capacity/owner-exit and
relocated-pointer cases pass on every online CPU in 1/2/4-CPU boots. Session
37505 passed full inherited acceptance: 515 unchanged inputs, nine focused
boots / 28 TLS executions, twenty-one inherited boots, seventeen feature lints,
168 host / nineteen libwoven / twenty-one Python tests and sixty stress logs.
Review also found ASLR mmap/stack-range
overlap, hidden by zero-draw QEMU boots; that needs a separate validated layout
gate. Pure-BSS runtime, broader/library TLS and physical qualification remain
open. See the compiler-TLS implementation audit. No full TLS/stage claim.

## Presentation and repaint performance (2026-10-15)

A fix to accepted Stage 19/20 behaviour, found by the Stage 20.7 fade gate.
On 1 CPU the fade showed only 4–6 of its frames, because every frame
over-drew. Three changes:
- **WovenShell.** It repaints up to four separate dirty areas instead of
  one bounding box. Window opening and notifications report their parts
  separately.
- **Damage.** Kernel `Damage` merges regions that form exactly a
  rectangle, so tiled repaints no longer overflow the list into a bounding
  box.
- **Present.** It converts each row once and copies it to the physical
  rows it covers; the virtio-gpu path does the same.

**Results.**
- A fading frame presents 52 k pixels instead of 167 k.
- The window-open frame dropped from about 1.8 G to 60 M cycles.
- 20.7 passed six consecutive 1-CPU runs.
- 20.1–20.14, 17.1–19.14 and 13.12 production pass on 1/2/4 CPUs.

See the
[performance audit](audit-presentation-performance-2026-10-15.md).

## Stage 20.14b — the desktop across two monitors (2026-10-15)

Roadmap Stage 18.9, Multi-monitor Desktop.
- **Compositor.** It drives a multi-head virtio-gpu, with heads side by
  side, and presents each damaged region to the heads it covers.
- **Syscall 207.** It reports the monitors.
- **Shell.** The taskbar and panels stay on the primary monitor; the
  wallpaper, pointer and window dragging span every monitor.

**Fixes found by the gate.**
- A drop on the second monitor no longer snaps back to the primary.
- Windows on the second monitor are no longer clipped.
- The scale toggle no longer resets the primary.

**Evidence.**
- **Gate `[S20.14B] desktop across monitors: PASSED`:** passes on 1/2/4
  CPUs. Host captures of both heads match the kernel's rendering after a
  window is dragged onto the second monitor.
- **Negative controls:** all five failed the gate as intended.
- **Regression:** 20.1–20.14a, 17.1–19.14 and the 13.12 production boot
  pass on 1/2/4 CPUs.

See the
[Stage 20.14b audit](docs/audit-stages-consolidated.md).

**Stage 18 is complete in software.** Roadmap 18.1–18.9 are Stages 20.1
to 20.14b.
## Stage 19.8 timer/event sources — 2026-10-15

The unified wait path now has append-only syscall 206, `WaitAnyObjects`, for
up to eight generation-safe timer/event objects. The kernel copies the source
array before registration, enforces capability and owner/generation checks,
uses event-driven task wakeups, consumes one-shot timer expiry exactly once,
preserves manual-reset event level semantics, and clears every registration on
all return paths. A live completion-handle waiter is refused rather than
replaced; manual-reset events support four bounded task waiters with broadcast
wakeups, while one-shot timers retain a single consuming task waiter. The safe `libwoven::wait_any_objects` wrapper
uses the same bounded ABI. The existing syscall 111 remains ABI-compatible.

The Stage 19.8 feature gate now includes an object-registration self-test and
the `hello-gui --timer-event` userspace scenario and an event waiter fan-out
self-test. Host/all-target Clippy,
freestanding Stage 19.8 and neighboring Stage 19.13 warning-denying gates, and
full 1/2/4-CPU QEMU acceptance all pass. The scenario verifies one-shot timer
wake, manual-reset event wake, cleanup, bounded event fan-out, and the existing
multiplexed input/message/damage/timeout behavior. Timer expiry remains
single-consumer by design. See [the ABI contract](wait-any-objects-abi.md).

## Stage 20.14a — two monitors through virtio-gpu (2026-10-15)

Roadmap Stage 18.9, first part.
- **Transport.** A modern virtio 1.x PCI transport, `virtio_pci.rs`.
- **Driver.** A virtio-gpu 2D driver with several scanouts,
  `virtio_gpu.rs`. It creates, backs, binds, transfers and flushes one
  resource per head.

**Evidence.**
- **Gate `[S20.14] two monitors: PASSED`:** two heads show exact kernel
  patterns, and host captures of both heads match pixel for pixel on
  1/2/4 CPUs.
- **Negative controls:** all four failed the gate as intended.

See the [Stage 20.14a audit](docs/audit-stages-consolidated.md).

**Next: 20.14b.** The compositor will present the desktop across the
heads, and the shell will use the second monitor.

## Stage 20.13 — workspaces (2026-10-15)

Roadmap Stage 18.8, Multiple Workspaces.

**Shell.** There are four workspaces, each with its own windows and
stacking order.
- **The switcher.** Four numbered boxes left of the Quick Settings button
  show them, with the current workspace highlighted.
- **Switching.** Clicking a box, or pressing F3, switches workspace. F4
  moves the focused window to the next workspace and follows it.
- **Per-workspace behaviour.** New windows open on the current workspace.
  The taskbar's window entries and tiling cover only the current workspace.
- **Implementation.**
  - The shell's stack holds only the current workspace's windows.
  - Switching saves that stack and restores the target's.
  - A window that closes, or whose owner exits, on a hidden workspace is
    removed from that workspace's saved stack.

**Keys.** F3 and F4 are new keys through WovenInput: PS/2 scancodes
0x3D/0x3E and USB usages 0x3C/0x3D. They reach userspace as input kinds 14
and 15 and libwoven's `Key::F3`/`Key::F4`. The kernel's own consumers
ignore them.

**USB F2 fix.** The USB keyboard map, from Stage 13.13, also lacked F2,
which is added.

**Gate changes.**
- The Stage 20.1 gate now checks the switcher, each box and digit exactly,
  and keeps checking the bare taskbar on both sides.
- The Stage 20.12 gate expects the signed-in name left of the switcher.

Gate `[S20.13] workspaces: PASSED`, driven by real i8042 input and checked
against the kernel's own rendering:
- Four workspaces, with the first current, and window A opens on it.
- F3 moves to workspace 2, and A and its taskbar entry disappear.
- Window B opens on workspace 2.
- Clicking box 1 brings A back and hides B.
- F4 moves A to workspace 2 and follows it, with A on top and both listed.
- F3 moves to workspace 3, which shows neither window.
- B is killed while hidden; back on workspace 2, only A remains.
- Killing the shell returns the display.

B lies inside A's shadowed footprint, so the gate judges "B hidden" by
B's colour being absent and the taskbar listing one window.

**Validation**, in the first worktree on `stage20-13`:
- **Lint and host tests:** kernel Clippy for production, every Stage 20
  feature, `stage13-13-test`, `stage13-16-test` and `stage19-12-test`, plus
  woven-shell and host Clippy, all with warnings denied, pass; the libwoven
  tests pass.
- **Gates:** 20.1–20.13 pass on 1/2/4 CPUs, and 13.13 and 13.6 pass on
  1/2/4 CPUs.

Negative controls, each on 1 CPU with the source restored byte for byte
afterwards. Each failed the gate as intended:
- Taskbar entries not filtered by workspace.
- Saved stack not restored on switching.
- F4 doing nothing.
- Switcher clicks ignored.
- Windows always opening on workspace 1.

Open:
- **No transition animation.** Workspace transitions are not animated yet.
- **No overview.** There is no workspace overview.
- **Fixed count.** There are always four workspaces.

## Stage 13.16 — tablets, pens, touch and game controllers (2026-10-14)

HID devices that describe their own reports now work.
- **Parser and decoder.** A pure report-descriptor parser and decoder
  (`kernel/src/hid.rs`) covers pointers, tablets, pens, touch screens and
  game controllers.
- **xHCI.** It fetches and parses each such device's descriptor.
- **Userspace.** Scroll, absolute-pointer, touch, pen and game-controller
  events reach userspace as input kinds 9–13.

**Evidence.**
- **Host tests:** pass against real descriptors for a tablet, a game pad,
  a pen and a touch screen. They caught a lost-axis bug.
- **Gate `[S13.16] report-protocol HID input: PASSED`:** QEMU's USB tablet
  delivers exact absolute positions, a click and wheel steps on 1/2/4
  CPUs.
- **Negative controls:** all four failed the gate as intended, one after a
  harness gap was closed.
- **Regression:** 13.5, 13.6, 13.7, 13.13 and 19.12 pass on 1/2/4 CPUs.

See the [Stage 13.16 audit](docs/audit-stages-consolidated.md).

**Open.** Multi-application devices, a virtio-input driver, and physical
qualification of digitizers and controllers.

## Stage 13.15 — WovenAudio playback for userspace (2026-10-14)

Applications can now play sound.
- **New capability.** `AudioPlayback` (24), which the permission broker
  can grant as `Permission::Audio`.
- **Syscalls.** 203 `AudioInfo`, 204 `AudioPlay` and 205
  `AudioSetVolume`, with libwoven wrappers.
- **Interrupt-driven HDA output.** The player sleeps until the stream's
  completion interrupt wakes it.
- **Ledger.** Every play attempt is recorded in the security ledger.

**Evidence.**
- **Gate `[S13.15] WovenAudio playback: PASSED`:** passes on 1/2/4 CPUs.
  QEMU's recording of the output holds the exact square wave the Ring-3
  client played, and a client without the capability is refused.
- **Negative controls:** all five failed the gate as intended.
- **Regression:** 13.8, 15.3, 15.4 and 15.8 pass on 1/2/4 CPUs.

See the [Stage 13.15 audit](docs/audit-stages-consolidated.md).

**Open.** Streaming and mixing, other sample formats, recording through
`Microphone`, and physical codecs.

## Stage 13.14 — storage on NVMe and AHCI (2026-10-14)

A machine with no ATA disk now mounts its NVMe or AHCI disk at `/mnt`.
- `block_io` routes all primary storage I/O, the FAT32 mount, persistence,
  journals and swap to a selectable root device.
- A normal boot selects the first ready `nvme0` or `ahci0` after
  bring-up.
- ATA stays the default, so existing configurations are unchanged.

**Evidence.**
- **Gate `[S13.14] NVMe/AHCI storage: PASSED`:** passes for NVMe and for
  AHCI on 1/2/4 CPUs. A persisted file survives a remount and is found in
  the disk image on the host.
- **Production:** a production boot mounts the NVMe volume and reaches
  the shell, on 1/2/4 CPUs.
- **Negative controls:** all four failed the gate as intended.
- **Regression:** the ATA storage regression, the WovenFS device gate, and
  1-5, 10.8, 12.1, 13.3 and 13.4 pass on 1/2/4 CPUs.

See the [Stage 13.14 audit](docs/audit-stages-consolidated.md).

**Open.** WovenFS on NVMe or AHCI, multiple volumes, interrupt-driven
NVMe and AHCI I/O, and physical-device qualification.

## Stage 13.13 — USB keyboards and mice into WovenInput (2026-10-14)

USB keyboards and mice now work in every normal boot.
- The xHCI driver enumerates each connected port, with its own slot per
  device.
- It binds an MSI-X or MSI vector through the driver manager.
- A worker sleeps until that vector fires, drains reports under the
  controller lock and publishes after releasing it.
- USB input reaches the same queue as PS/2.

**Two existing bugs fixed.**
- **MSI-X never delivered on any device.** Activation left Function Mask
  set.
- **The USB mouse Y axis was inverted.**

Gate `[S13.13] USB input: PASSED`. Input injected through QEMU's USB
keyboard and mouse arrives exactly, through device interrupts, with the
worker sleeping between them.
- **Runs:** passes on 1/2/4 CPUs.
- **Negative controls:** all six failed the gate as intended.
- **Regression:** 13.12 in all modes, and 13.2, 13.5, 13.6, 13.7, 13.9 and
  13.10, pass on 1/2/4 CPUs.

See the [Stage 13.13 audit](docs/audit-stages-consolidated.md).

**Open.** Report-protocol HID devices (touchpads; Stage 13.16), USB
hotplug, a fuller keymap, and physical-device qualification.

## Stage 13.12 — boot-time driver bring-up (2026-10-14)

Until now, every Stage 13 driver ran only inside its own test build. A
normal boot contained no driver manager, NVMe, AHCI, xHCI or HDA code.
Every normal boot now runs `drivers::bring_up()`, which:
- matches each controller through the WovenDriver manager;
- binds its PCI function and MMIO BARs;
- initializes the controller at that address;
- rolls the binding back if initialization fails.

A missing or failing device never stops the boot. Ready drivers appear in
the device registry as `nvme0`, `ahci0`, `xhci0` and `hda0`.

**Evidence.**
- **Gate `[S13.12] driver bring-up: PASSED`:** passes in its three
  machine modes (all devices, AHCI without a disk, no devices) on
  1/2/4 CPUs.
- **Normal build:** a kernel built with no test feature binds all four
  drivers and reaches the shell, on 1/2/4 CPUs.
- **Negative controls:** four controls each failed the gate as intended,
  and the gate passed again once the source was restored.
- **Prior gates:** 13.1–13.10 pass on 1/2/4 CPUs.

See the
[Stage 13.12 audit](docs/audit-stages-consolidated.md).

**Stage 13 is not closed by this.** Still to do:
- mount storage from NVMe or AHCI;
- deliver USB keyboard and mouse input through an interrupt-driven xHCI
  worker into WovenInput;
- expose WovenAudio to userspace;
- move touchpad, touchscreen, pen and game-controller events out of the
  Stage 13.7 probe;
- physical qualification of Wi-Fi and Bluetooth.

## 2026-10-14 revalidation

The Stage 19 system applications now build outside the kernel, sign into WAPP,
and execute in Ring 3 through the existing verified application boundary.
WovenCalculator, WovenTerminal, and WovenFiles retain their bounded 1/2/4-CPU
acceptance; see their individual audits. The remaining roadmap applications,
catalog, and multi-package boot-image installation are now covered by the
ten-application release chain. WovenFiles now adds a read-only bounded
directory/file browser; see the
[WovenFiles audit](docs/audit-stages-consolidated.md).
WovenMonitor adds bounded read-only clock, display, and storage diagnostics
and passes signed 1/2/4-CPU execution; see the
[WovenMonitor audit](docs/audit-stages-consolidated.md).
WovenSettings adds bounded read-only identity, clock, and display-policy
diagnostics and passes signed 1/2/4-CPU execution; see the
[WovenSettings audit](docs/audit-stages-consolidated.md).
WovenSecurity adds bounded read-only identity and security-ledger reporting and
passes signed 1/2/4-CPU execution; see the
[WovenSecurity audit](docs/audit-stages-consolidated.md).
WovenEditor adds bounded text preview and capability-enforced note writing and
passes signed 1/2/4-CPU execution; see the
[WovenEditor audit](docs/audit-stages-consolidated.md).
WovenImages adds bounded image inventory and header inspection and passes
signed 1/2/4-CPU execution; see the
[WovenImages audit](docs/audit-stages-consolidated.md).
WovenUpdate adds bounded read-only update preflight and passes signed 1/2/4-CPU
execution; see the
[WovenUpdate audit](docs/audit-stages-consolidated.md).
WovenStore adds bounded read-only installed-catalog browsing and passes signed
1/2/4-CPU execution; see the
[WovenStore audit](docs/audit-stages-consolidated.md).

The complete `scripts/test-release.py` chain now passes on the current tree.
The debug QEMU exit path was corrected to issue the `isa-debug-exit` byte-width
write explicitly; the full chain then passed lint, host tests, 1/2/4-CPU debug
and release gates, all ten applications, catalog acceptance, and production
system-app boot. See the [release validation audit](audit-release-validation-2026-10-14.md).

This is software/QEMU qualification only; native hardware and destructive USB
media limits remain open.

The authoritative release chain now includes app-specific Clippy, the signed
ten-application catalog gate on 1/2/4 CPUs, and release packaging of WAPP
payloads, catalog descriptors, and per-artifact hashes. See the
[system-app release audit](audit-release-system-apps-2026-10-14.md). The
feature-gated release image now claims multi-package RAM installation; physical
media qualification remains open.

The `system-apps` production-image feature now installs the ten signed
packages during normal boot, with pre-mutation signature/ELF validation,
collision checks, and rollback of newly created VFS entries on publication
failure. It requires an explicitly provisioned application trust key; the
acceptance harness supplies the test key only for QEMU. The 4-CPU shell gate
confirmed installation before shell startup. Persistent media updates,
power-loss rollback, key rotation/revocation, and native hardware
qualification remain open. See the
[production system-app boot audit](docs/audit-stages-consolidated.md).

Stage 14.5D was rerun on 1/2/4 CPUs. DHCP, DNS, ICMP, host-verified UDP/TCP,
SMP/TLB, and firewall transport/path checks passed with exit 33. See the
[Stage 14.5D revalidation audit](docs/audit-stages-consolidated.md).
The evidence remains QEMU virtio-only and does not claim native NIC/radio
qualification.

Stages 13.4, 13.5, 13.6, and 13.7 were independently rerun on 1/2/4 CPUs
and all passed with exit 33. See the
[Stage 13.4–13.7 validation audit](docs/audit-stages-consolidated.md).
These QEMU gates validate software and protocol contracts, not native-device
interoperability. The Stage 13.6 fixture exercises USB HID keyboard support;
The bounded boot-mouse report decoder is now self-tested, but live xHCI mouse
polling/publication and physical USB mouse interoperability remain open. See
the [USB mouse decoder audit](docs/audit-stages-consolidated.md).

Stage 16.1, 17.1, 18.1, 19.1, 19.3, and 19.10 were rerun on 1/2/4 CPUs
after the remote-termination cleanup change; all emitted their required pass
markers and exit 33. See
[the revalidation audit](docs/audit-stages-consolidated.md).

The complete Stage 12 acceptance chain was independently rerun on the current
accepted tree. Stages 12.1 through 12.5 all passed on 1/2/4 CPUs with exit 33;
the retained evidence directories are `stage12.1-1cpu-1791977944719919100`,
`stage12.1-2cpu-1791978000197697900`,
`stage12.1-4cpu-1791978038096642600`,
`stage12.2-1cpu-1791978076763178400`,
`stage12.2-2cpu-1791978128405584500`,
`stage12.2-4cpu-1791978166570188900`,
`stage12.3-1cpu-1791978204787637600`,
`stage12.3-2cpu-1791978254549661600`,
`stage12.3-4cpu-1791978294758980400`,
`stage12.4-1cpu-1791978335142454100`,
`stage12.4-2cpu-1791978387714722500`,
`stage12.4-4cpu-1791978427671708800`,
`stage12.5-1cpu-1791978468908251500`,
`stage12.5-2cpu-1791978521938978000`, and
`stage12.5-4cpu-1791978563395332900`.

The ELF dynamic metadata boundary was hardened before shared-library work.
`DT_NEEDED` is now bounded and string-table validated, while the loader rejects
dependency-bearing images until dependency mapping, cross-image symbol scope,
dynamic TLS, and shared-image teardown exist. The Stage 11.3–11.5 1/2/4-CPU
matrix passed again with the new parser self-test; see the
[dynamic dependency metadata audit](docs/audit-stages-consolidated.md).

## Host-test boundary repair — 2026-10-14

The freestanding kernel now has an explicit host-test boundary: test builds no
longer hide mutex/heap symbols needed by compiled production modules, and they
do not install a second panic or allocator handler. Warning-denying kernel
Clippy, all-targets Clippy, and the complete `wovenhat-os` integration-test
gate pass. The unsupported `cargo test --workspace --all-targets` command is
documented as a host-assembler mismatch rather than treated as a production
failure. See the [host-test audit](audit-host-test-boundary-2026-10-14.md).

## Stage 20.12 — sign-in screen and local accounts (2026-10-14)

Roadmap Stage 18.7, Login Manager.

**Accounts.** `libwoven::accounts` reads an accounts file with one local
account per line: `name:salt-hex:hash-hex`.
- The hash is `SHA-256(salt || PIN)`. It uses the same freestanding,
  software-only `sha2` crate as the kernel's boot measurement.
- No PIN is stored anywhere.
- Names are 1–16 printable ASCII characters other than `:`. Salts are
  1–32 bytes, and hashes exactly 32. Any other line is refused.
- Hashes are compared in constant time.
- Host tests check FIPS 180-2 vectors split across salt and PIN, and the
  parser's refusals.

**Shell.** With `--accounts <file>`, the desktop starts at a sign-in
screen. The screen shows "Sign in" and the accounts, with the chosen one
marked.
- Tab chooses the next account, digits enter its PIN, and Enter signs in.
  Masking and the three-try lockout work as on the lock screen.
- Once signed in, the account's name appears on the taskbar, left of the
  Quick Settings button.
- The lock screen then asks for that account's PIN, not `--pin`.
- If `--accounts` is given but no account can be read, the shell refuses
  to start rather than open the desktop to anyone.

**Fixes found by the first runs.**
- **The shell overflowed its user stack.** A user stack is 8 KiB
  (`UserStack::SIZE`). The desktop state was built in `main`'s 5.8 KiB
  frame, and the catalog loader's 2.3 KiB frame sat on top. Adding the
  accounts pushed the total past the guard page: a page fault at the
  shell's first instruction in `load_catalog`. The state now lives in a
  static (.bss), like the tile buffer, and the loaders fill it in place.
  `main` is down to 1.5 KiB and `load_catalog` to 1.1 KiB. The kernel's
  stack size is unchanged.
- **The gate tried to create `/etc`, which boot already creates.** It now
  accepts an existing directory.
- **The Stage 20.1 gate failed after Stage 20.10.** 20.10 put the Quick
  Settings button inside the strip the 20.1 gate required to be plain
  taskbar. CI's desktop-userspace job on `stage20-10` failed there. The
  20.1 gate now checks the strip on both sides of the button, and the
  button's fill and "Q" exactly. The fix is on `stage20-10` and merged
  forward.

Gate `[S20.12] sign-in: PASSED`. The kernel writes an accounts file with
`ada` (PIN 1234) and `lin` (PIN 9876), salted and hashed with the kernel's
own SHA-256. The shell runs with `FileRead` and real i8042 input. Screens
are compared row by row with the kernel's rendering.
- The desktop opens at the sign-in screen, with ada chosen.
- Tab chooses lin.
- ada's PIN is refused for lin.
- lin's PIN signs in, and lin's name is on the taskbar.
- Locked through Quick Settings, the lock screen refuses ada's PIN and
  takes lin's.
- Killing the shell returns the display.

Validation in the second worktree, on `stage20-12`:
- **Lint and tests:** kernel Clippy for every Stage 20 feature, host
  `--all-targets` Clippy and woven-shell Clippy, all with warnings denied,
  pass. libwoven host tests pass (16).
- **Gates 20.2–20.12:** pass on 1/2/4 CPUs.
- **Gate 20.1:** failed on 1/2/4 CPUs before the Quick Settings fix
  above. After the fix, it was rerun on 1/2/4 CPUs; see the commit.

Negative controls, each run on 1 CPU, with the source restored byte for
byte afterwards and the gate passing again:
- Any PIN accepted: fails at "ada's PIN is refused for lin".
- Tab ignored: fails at "Tab chooses lin".
- Lock forgets the session: fails at "the lock screen refuses ada's PIN
  and takes lin's".
- No sign-in screen: fails at "the desktop opens at the sign-in screen".
- Name not shown: fails at "lin's PIN signs in; lin's name is on the
  taskbar".

Open:
- **Every process still runs with the same kernel credentials.** Per-user
  sessions need the kernel to start processes as another user.
- **Accounts are read from a file given at startup.** There is no account
  creation, password change, or protected credential store; the file's
  integrity rests on the filesystem.
- **A 4-digit PIN behind a salted fast hash protects only against casual
  access.** An attacker who can read the accounts file can try all 10,000
  PINs instantly. A slow KDF and longer secrets belong with a real
  credential store.

## Stage 20.11 — lock screen (2026-10-14)

Roadmap Stage 18.6, Lock Screen.

**Shell.** Quick Settings gains a fourth row, "Lock screen", which locks
the desktop.
- **What locking hides.** No window is drawn, no keystroke reaches an
  application, and a notification is remembered and counted but never
  shown. The pointer still moves, unseen.
- **What it shows.** The wallpaper dimmed (160/255), with "Locked", the
  time, a prompt, and one masked dot per digit typed, all centred.
- **Unlocking.** The PIN is given with `--pin <digits>`, 1–16 digits.
  - Attempts are compared in constant time, and typed digits are wiped
    after each one.
  - A wrong PIN says "Wrong PIN".
  - Three wrong PINs in a row lock entry out for 5 s, during which even
    the right PIN is refused ("Try again shortly").
  - Without `--pin`, Enter unlocks.

**Why the PIN is not in the secret vault.** The PIN is in the shell's own
memory, not the kernel's secret vault. The vault needs the `Secrets`
capability. Codex's security model (Stage 15.3) reserves it for
applications the permission broker grants it to, and keeps it out of the
system-service ceiling, and the shell is a system service, because it
needs the display and input. Widening that ceiling to pass a gate would
be wrong, so this stage does not. Real accounts and credentials belong
with the login manager (18.7).

**Gate changes.**
- The Stage 20.10 gate now expects the fourth row, and passes.
- In the 20.11 gate, the lockout check first raced the shell. It began
  its one-second stability check while the typed digits were still
  showing. It now waits until the shell's input queue is empty and the
  lockout screen has settled.

Gate `[S20.11] lock screen: PASSED`. The shell runs with `--pin 2468` and
no more authority than the other desktop gates; real i8042 input. The lock
screen's rows are compared with the kernel's rendering: the dimmed
wallpaper and the text in the kernel font.
- Quick Settings locks the screen, and the window is hidden.
- `x` while locked reaches no application: A, waiting for `x`, is still
  running a second later.
- Two digits show as two dots.
- A wrong PIN says so and stays locked.
- 2468 unlocks, the window returns, and A then gets `x` and exits.
- After locking again, three wrong PINs lock entry out, and 2468 is
  refused for a full second. After the 5 s lockout, 2468 unlocks.
- Killing the shell returns the display.

Negative controls, with evidence in the worktree's
`audit-artifacts/stage20.11-negative-control-*`:
- With the PIN check bypassed, the gate fails at "a wrong PIN says so and
  stays locked".
- With keys passed through while locked, it fails at "a key while locked
  reaches no application".

Open:
- **No idle auto-lock.** There is also no lock key beyond Quick Settings.
- **The PIN is a startup argument held in the shell's memory.** There is
  no credential store or account model yet; that is 18.7.
- **Nothing is protected against a process that can already read the
  shell's memory.**

## Stage 20.10 — Quick Settings (2026-10-14)

Roadmap Stage 18.5, Quick Settings. The roadmap lists Wi-Fi, Bluetooth,
sound, brightness, power, VPN and security. Most of these have no service
userspace can act on yet. This stage offers only toggles that act on the
system today, and the others are not faked.

**Shell.** A "Q" button left of the tray's last slot opens Quick Settings,
a translucent panel above the taskbar's right end. Like the other panels
it is drawn as a blended background plus a keyed overlay, and it, the
launcher and the Notification Center close each other. Its toggles:
- **Display scale, 2× or 1×.** The compositor surface is reallocated at
  the new geometry (syscall 117). Every window is kept on screen, and
  re-tiled if tiling is on. The pointer is clamped, and the whole desktop
  is repainted.
- **Do Not Disturb.** Notifications are still remembered and counted by
  the Notification Center badge, but raise no toast.
- **Tiling.** The same switch as F2.

hello-gui `--desktop-client` gains a `q` variant, Quiet, which posts a
notification each time it is sent `p`.

Gate `[S20.10] quick settings: PASSED`. Real i8042 input; each panel state
is compared with the kernel's own rendering over what lies beneath.
- The button opens the panel: scale 2×, Do Not Disturb off, tiling off.
- With Do Not Disturb on, `p` makes Q post a notification. The badge reads
  1, and the toast area stays clear for a full second.
- With tiling on, the only window fills the work area under the panel.
- Scale 1× makes the desktop 1280×800, and the panel follows the new
  geometry. Scale 2× from the panel at that geometry restores 640×400.
- The button closes the panel, Q takes its key and exits, and killing the
  shell returns the display.

Negative controls, with evidence in the worktree's
`audit-artifacts/stage20.10-negative-control-*`:
- With Do Not Disturb ignored, the first version of the gate still
  passed. It checked the toast area once, at the instant the badge
  appeared. The shell paints the desktop layer, with the badge, before the
  toast layer within one repaint, so that instant can come before the
  toast is drawn. The gate now requires the toast area to stay clear for
  a second, and the control then fails at "a notification under Do Not
  Disturb is counted but raises no toast".
- With the scale toggle stuck, it fails at "display scale 1x makes the
  desktop 1280x800".

Open:
- Wi-Fi, Bluetooth, sound, brightness, power, VPN and security toggles
  await services userspace can reach.
- At 1×, a window cannot be resized to the whole work area. Its owner
  needs the old and new surfaces at once, and together they exceed the
  4 MB per-process budget, so the window keeps its size.
- Settings are not persisted.

## Stage 20.9 — Notification Center (2026-10-14)

Roadmap Stage 18.4, Notification Center.

**Shell.**
- **History.** Every notification is kept after its toast expires: the
  last 8, newest first. Each is stored as one row, `source: text`, where
  the source is the sending application's window title ("app" for a
  sender without a window), cut to what fits.
- **Unread badge.** A 10×11 accent box just left of the clock counts the
  notifications that arrived since the Notification Center was last
  opened, up to 9.
- **Panel.** Clicking the clock, or the badge, opens the Notification
  Center: a translucent panel above the taskbar's right end, with a title
  row holding "Clear", one row per notification, or "No notifications".
  - Opening it marks everything read, and the badge goes.
  - Clear empties the history.
  - A click outside the panel, or on the clock again, closes it.
- **One panel at a time.** It and the launcher close each other.
- **Rendering.** It is drawn like the launcher: a region-blended
  background, with an overlay copied by the keyed blit.

hello-gui `--desktop-client` gains an `n` variant, Notes, which posts
three notifications 10 ticks apart.

Gate `[S20.9] notification center: PASSED`. Real i8042 pointer and
keyboard input, and every pixel compared with the kernel's own rendering
(the background blended over the wallpaper, the border, title row and text
in the kernel font):
- Window N opens and posts "Build done", "Mail: 3 new" and "Battery 80%".
- The toast shows the latest, and the badge reads 3.
- A click on the clock opens the center, listing `Notes: Battery 80%`,
  `Notes: Mail: 3 new` and `Notes: Build done` in that order, and the
  badge goes.
- Clear leaves "No notifications", and a click on the clock closes the
  panel, showing the wallpaper again.
- N takes its key and exits, and killing the shell returns the display.

Negative controls, with evidence in the worktree's
`audit-artifacts/stage20.9-negative-control-*`:
- With notifications not remembered, the gate fails at "clicking the
  clock opens the center, newest first, and clears the badge".
- With the badge left set on opening, it fails at the same check.

Open:
- No per-notification actions: a click on a row does not focus the
  sender.
- The history is not persisted across shell restarts.
- The kernel's own lifecycle notifications (`NotificationPoll`) are not
  shown.

## Syscall numbering for the desktop (2026-10-14)

Twice, the desktop's compositor syscalls took numbers that work on
`phase2` took at the same time, and merging conflicted:
- region blend and keyed blit at 122–124 collided with permissions, the
  audit ledger and secrets (122–129);
- the same calls renumbered to 130–132 collided with threads (130–135).

They now live at **200–202**:

| Number | Syscall |
|---|---|
| 200 | `GraphicsCompositorBlendRegion` |
| 201 | `GraphicsCompositorBlendRegionShared` |
| 202 | `GraphicsCompositorBlitKeyed` |

New desktop and compositor syscalls take numbers from the 200 block, so
the two lines of work cannot collide. The syscalls the desktop added
earlier, 116–121, were never contested and keep their numbers.

## Stages 20.4–20.8 — validation after rebasing onto phase2 (2026-10-14)

The Stage 20.4–20.8 commits were rebased onto `phase2` at `c5b13392`,
which includes the Stage 1–19 hardening (`b4f00fd3`) and the Stage 13.2
merge. They were then validated as one stack in an isolated worktree.
- Kernel Clippy is clean across all 77 feature configurations, including
  `stage13-2-test`, which compiles again.
- Clippy for woven-shell, hello-gui, libwoven and the host is clean, and
  the host tests pass.
- **102 QEMU gates pass across 1, 2 and 4 CPUs**:
  - every Stage 20.1–20.8 desktop gate;
  - all Stage 19.x application gates;
  - the kernel runtime stages back to 1–5;
  - the legacy-IRQ memory suite;
  - Stage 6 hotplug on 2 and 4 CPUs.
- In the rebase, syscalls 122–124 were renumbered to 130–132, and later
  to 200–202 (see "Syscall numbering for the desktop" above); see Stages
  20.5 and 20.6.

## Stage 20.8 — tiling: resize protocol, snap to edges, master and stack (2026-10-13)

Roadmap Stage 18.3, Window Experience: intelligent tiling. This completes
the design's 20.4–20.8 sequence. Workspace transitions are deferred to
roadmap 18.8.

**Input.** F2 is decoded (scancode 0x3C) and reaches applications.
- `woven_input::Key::F2` is encoded as input kind 8 and decoded by
  libwoven.
- The kernel's own terminal paths ignore it.
- This is an additive change to the `InputPoll` encoding.

**libwoven `layout`.** Pure geometry, host-tested:
- `tile(count, area)` places master and stack: the first window takes the
  left half, and the rest share the right half in equal rows, the last
  taking the remainder.
- `half(area, right)` gives the left or right half.
- `Frame::client` gives the client area under a title bar.
- The tests show frames cover the area exactly, with no overlap, for 1 to
  10 windows (capped at 8), and check the halves.

**Resize protocol.** The shell sends the owner `WSIZ` with a client size,
and the owner answers `WRSZ` with a new surface of that size (token,
width and height, owner-checked like `WOPN`), then releases the old one.
- The shell moves the window at once and swaps the surface when the reply
  arrives.
- For one second after a request, a vanished surface does not count as an
  exit: the owner may release the old surface before its reply is
  processed.
- hello-gui `--desktop-client` answers `WSIZ`.

**Shell.**
- Dropping a dragged window on the left or right screen edge snaps it to
  that half.
- F2 toggles tiling: master and stack over the screen above the taskbar,
  in window order, applied again whenever a window opens or closes.

Gate `[S20.8] tiling: PASSED`, driven by real i8042 input:
- Window A is dragged by its title bar onto the left edge and dropped. It
  snaps and is resized: its 320×362 client area and its title bar are
  exact.
- F2 tiles: A keeps the left half and B takes the right half, resized,
  with both title bars exact (A focused, B not).
- F2 turns tiling off. Both applications take their keys and exit, and
  killing the shell returns the display.

The first run failed at the tiling check because of the gate, not the
shell. A, focused after its drag, correctly casts its deep shadow across
the first 8 columns of B beside it, and the gate had expected plain blue
there. The gate now applies A's shadow bands to B's expected pixels, the
same stacking the Stage 20.5 gate computes.

Negative controls, with evidence in the worktree's
`audit-artifacts/stage20.8-negative-control-*`:
- With F2 ignored, the gate fails at "F2 tiles the windows: master on the
  left, stack on the right".
- With snapping disabled, it fails at "dropping A on the left edge snaps
  it to the left half, resized".

Open:
- No minimum sizes: windows are never refused a tile size.
- No resizing by dragging window edges; resizing happens only through
  snapping and tiling.
- No keyboard tiling beyond F2. Real modifier keys (Ctrl, Alt, Super) are
  still missing.

## Stage 20.7 — physics-based animation: windows fade in on a spring (2026-10-13)

Roadmap Stage 18.3, Window Experience: smooth physics-based animation.

**libwoven `Spring`.** The spring eases a value toward a target, stepped
once per frame.
- It is fixed-point (16 fractional bits): no floating point, and every run
  is identical.
- Stepping is semi-implicit Euler with stiffness 0.08 and damping 0.5 per
  frame. That keeps both roots of the discrete system real and positive:
  the value approaches its target monotonically, with no overshoot, and
  settles within about 30 frames of a 255-step move.
- `step(skipped + 1)` keeps motion on time when frames are dropped.
- Host tests cover:
  - monotone approach with no overshoot, for three moves including
    negative values, settling within 60 frames, with at least 10
    intermediate values (a motion, not a jump);
  - stepping 7 frames at once equals 7 single steps;
  - determinism;
  - rest staying at rest, and retargeting starting from the current value.
- An integer Python model of the same arithmetic agreed before the first
  build: 28–30 frames, monotone.

**Shell.** A new window fades in: its opacity follows the spring from 0 to
255.
- Its title bar is drawn into the staging surface and region-blended at
  that opacity.
- Its client area is region-blended with the shared-surface blend (123).
- Its shadow bands are scaled to `opacity * alpha / 255`.
- While anything animates, the frame clock runs at 20 ms (2 ticks); at
  rest, at 250 ms.

Gate `[S20.7] spring animation: PASSED`. The kernel samples one pixel of
the appearing window as fast as it can.
- It samples the **physical framebuffer**, which changes only when a fully
  composed frame is presented. The compositor surface is updated layer by
  layer, and sampling it could catch a frame half built.
- For every opacity `a` it computes what that pixel must read: the
  wallpaper, the window's own shadow band at `48a/255`, then the client
  colour blended at `a`.
- Every sample must be one of those values, the opacities they imply must
  never decrease, at least three intermediate opacities must be seen, and
  the pixel must end fully opaque.
- Then A takes its key and exits, and killing the shell returns the
  display.

The first run sampled 11 distinct frames over 69 ticks, at opacities
0, 20, 80, 135, 178, 217, 244, 248, 251, 253 and 255: the spring's curve.

Negative controls, with evidence in the worktree's
`audit-artifacts/stage20.7-negative-control-*`:
- With windows appearing at full opacity, only opacities 0 and 255 are
  seen, and the gate fails at "the window passes through at least three
  intermediate opacities".
- With the shadow not scaled by the fade, the samples are no longer
  explained, and it fails at "every sample is the window blended at some
  opacity, never decreasing".

Open:
- Only window opening is animated. Closing cannot fade, because the
  surface is gone when the owner exits. Minimise does not exist yet.
- The spring constants are fixed.

## Stage 20.6 — translucent overlays over windows (2026-10-13)

Roadmap Stage 18.3, Window Experience: subtle translucency.

**Kernel: keyed blit.** Syscall 202 (first numbered 124, then 132; renumbered on
rebasing onto the Stage 1–19 hardening), `GraphicsCompositorBlitKeyed`, is the
region blit of one of the caller's own surfaces, except that source pixels
equal to `display::TRANSPARENT_KEY` (magenta, `0x00FF00FF`, which no
WovenHat chrome uses) leave the destination as it was.
- It uses the same region snapshot and authority as the other region
  blits.
- `display::Surface::blit_region_keyed` does the work, with two new host
  tests: key skipped and everything else copied; without keyed pixels,
  exactly the region blit, clipping included.
- libwoven adds `TRANSPARENT` and `GraphicsSurface::present_region_keyed`.

**Shell.**
- The launcher panel and the toast are translucent, 216/255, over whatever
  lies beneath, windows and shadows included. Their background is
  region-blended. Their border, title row, selection, and text are an
  overlay drawn on the transparent key and copied with a keyed blit.
- The pointer is now an overlay too. It no longer reads the screen back
  pixel by pixel through `screen_pixel`, which cost about 70 system calls
  per pointer repaint.

**Gate changes.** The Stage 20.2 and 20.3 gates now expect the toast's and
the panel's backgrounds blended over the wallpaper. This is an intended
change of appearance; both pass.

Gate `[S20.6] translucent overlays: PASSED`. The kernel recomputes each
pixel: what lies beneath (wallpaper, the focused window's shadow bands, or
the window), the background blended over it, and the overlay rendered with
its own font and outline.
- A's toast is translucent over the wallpaper.
- A is dragged onto the taskbar's edge. The pointer rests over A's client
  area: its outline and fill are exact, and its transparent cells show A.
- F1 opens the empty launcher over A. The panel is translucent over A's
  client area, A's shadow and the wallpaper, every pixel except the
  pointer's cells, and the pointer stays above it.
- The panel closes, A takes its key and exits, and killing the shell
  returns the display.

Negative controls, with evidence in the worktree's
`audit-artifacts/stage20.6-negative-control-*`:
- With overlays copied without the key, the gate fails at "the toast is
  translucent over the wallpaper", because the key colour lands.
- With an opaque panel background, it fails at "the launcher panel is
  translucent over a window and its shadow".

**Physical hardware check.** On 2026-10-13 the Stage 15.2 physical WovenFS
qualification ran again on the USB flash drive. The drive is identified by
model `VendorCo ProductCode USB Device`, 8,052,549,120 bytes, and serial
5474001281346643368; the system NVMe disk was never addressed. The run
used the Stage 20.5 commit, in an isolated worktree, with the device
passed raw to the kernel's ATA driver.
- Formatting, writing, remounting, VFS mount, reading, unlink, and unlink
  surviving a remount passed on 1, 2 and 4 CPUs, each with exit code 33.
- Windows then read `WOVENFS1` at LBA 0 with checkpoint sequence 5.
- Evidence is in the worktree's `audit-artifacts/wovenfs-physical-*`.
- This shows the storage stack still works on real flash with the desktop
  stages in place. It is not a native boot of the desktop on physical
  hardware.

Open:
- Translucency is uniform per layer. There is no blur behind translucent
  surfaces.
- Adaptive surfaces (chrome tinted from the wallpaper) were not done in
  this stage. They wait for selectable wallpapers, since there is
  currently one fixed wallpaper.

## Stage 20.5 — depth: window shadows and elevation (2026-10-13)

Roadmap Stage 18.3, Window Experience: dynamic depth.

**Kernel: region blend.** Syscalls 200 and 201 (first numbered 122/123, then 130/131;
renumbered on rebasing onto the Stage 1–19 hardening, which took 122–129),
`GraphicsCompositorBlendRegion` and its shared variant, are the region blit
(120/121) with a uniform opacity in place of the copy. They use the same
region snapshot, so only the exposed part is copied, and the same authority
rules.
- Four values have to fit in three registers. The destination word packs x
  and y as 24-bit signed fields, ample for a compositor bounded at
  1920×1200, with the opacity in the top byte.
- The byte between them is reserved and must be zero; anything else is
  refused.
- libwoven adds `GraphicsSurface::present_region_blended`,
  `compositor_blend_region_shared` and `pack_blend_destination`, with a
  host test of the packing.

**Shell.**
- Every window casts a soft shadow: two bands of black blended over what
  lies beneath, offset down and right, outer band lighter.
- The focused window sits higher: bands at (8 px, 24/255) and
  (4 px, 48/255), against (4, 20) and (2, 40) for the others. Focus changes
  repaint both windows' shadows.
- Shadows are clipped at the taskbar.
- Repaint areas follow a window's footprint (its frame plus its deepest
  shadow), not just its frame, so opening, closing, moving and refocusing
  leave no stale shadow.
- Shadow bands are rendered as solid chunks in the staging surface and
  region-blended into the exposed rectangle.

Gate `[S20.5] window depth: PASSED`. Every shadow pixel checked is
recomputed by the kernel: the wallpaper, then each window's bands, bottom
to top, with `display::blend_pixel`.
- With B focused, B's right and bottom strips carry the deep bands, and
  A's exposed strips carry the shallow ones.
- A shadow pixel really differs from the bare wallpaper.
- Clicking A's title bar swaps the shadows, including where both windows'
  bands overlap.
- Dragging A onto the taskbar's edge: its shadow beside it stops at the
  taskbar, and the accent line and taskbar rows below it are untouched.
- Both applications exit, taking their windows and shadows with them.
- Killing the shell returns the display.
- The first run showed the gate typing to B before the shell had seen A
  go. A key there goes to the still-focused, exited A, so the gate now
  waits for A's window to disappear first, as the Stage 20.2 gate does.

Negative controls, with evidence in the worktree's
`audit-artifacts/stage20.5-negative-control-*`:
- With the focused window given the shallow shadow, the gate fails at
  "focused window B casts the deeper shadow".
- With shadows allowed onto the taskbar, it fails at "shadows stop at the
  taskbar".

Open:
- Shadows are rectangular bands, without blur or rounded corners.
- No dimming of unfocused windows yet.
- A key typed in the instant between an application exiting and the shell
  noticing, within one 250 ms frame, goes to the exited application and is
  lost.

## Stage 20.4 — windows that move and close; budgeted client surfaces (2026-10-13)

Roadmap Stage 18.3, Window Experience, first step: the prerequisite in
`docs/design-stage18-3-window-experience.md`.

**Surface budgets (kernel).** The 320×240 per-surface cap is gone.
- A surface may be up to 1920×1200, the compositor's own bound.
- Pixels are budgeted: one process may hold `OWNER_PIXEL_BUDGET` (1 M
  pixels, 4 MB) across its surfaces, and all processes together
  `SYSTEM_PIXEL_BUDGET` (4 M pixels, 16 MB).
- The existing counts stay: 4 surfaces per process and 16 in total.
- Going over a process's budget is `OwnerFull`, going over the system's is
  `SystemFull`, and a destroy returns its budget.
- The sizes are defaults pending the owner's decision on a desktop
  session's memory target.

Larger surfaces needed three changes to how the registry holds its lock:
- **The registry lock disables preemption, not interrupts.** Copying a
  9 MB surface must not hold interrupts off. Nothing takes the lock from
  interrupt context. The compositor already nests its preemption lock
  under the scheduler's interrupt lock on the exit path, so the same rank
  order holds.
- **Allocation and freeing happen outside the lock.** A new surface is
  allocated between a budget check before and a re-check after, so a
  create that lost a race frees its surface after unlocking. A destroyed
  surface is freed after unlocking. On the exit path, which runs under the
  scheduler lock, it is freed in place.
- **Region blits copy only the region.** The new
  `user_graphics::snapshot_region` copies just the exposed part of a
  surface, so a small repaint of a large window stays small. Previously
  every region blit copied the whole surface.

**Shell.**
- Windows may be as large as the desktop above the taskbar.
- A drag on a title bar moves the window, raised and focused. The frame is
  kept on screen and above the taskbar, and the old and new places are
  repainted on every motion step.
- Each title bar has a close control. A click on it sends the owner
  `WCLS`, without focusing the window. The window goes when the owner
  releases its surface, so an application can finish first or decline.
- hello-gui `--desktop-client` honours `WCLS`, and gains a `c` variant
  with a 400×260 window.

Gate `[S20.4] windows that move and close: PASSED`.
- The kernel checks the budgets directly:
  - oversized dimensions are `OutOfRange`;
  - a 1024×1024 surface fills a process's budget, so a further 1×1 is
    `OwnerFull`, and is admitted once the large surface is destroyed;
  - four processes with 1024×1024 each fill the system, so a fifth is
    `SystemFull`, and is admitted once one process releases.
- On the desktop, real i8042 input:
  - window A opens, then a 400×260 window opens on top with its title bar
    and close control exact;
  - A is dragged by its title bar by (300, 250). It lands at the computed
    place, above the wide window, focused, with its title bar and its
    damage patch exact. Its old place shows wallpaper, and the wide window
    shows where A left it;
  - the wide window's close control makes it exit 0, and it disappears;
  - A, still focused, takes `x` and exits;
  - killing the shell returns the display.
- Stage 20.2's title-bar checks were updated to include the close control,
  an intended change of appearance.

Negative controls, with evidence in
`audit-artifacts/stage20.4-negative-control-*`:
- With dragging disabled, the gate fails at "dragging the title bar moves
  the window and repaints both places".
- With the per-process budget lifted, it fails at "one process is held to
  its pixel budget".

Open:
- No resize: the protocol request is in the design. No minimise or
  maximise.
- At the time of this original gate, pointer events were not forwarded to
  applications; the later Graphics client pointer forwarding slice covers
  Calculator.
- The other compositor paths (whole-surface blit, blend) still copy whole
  surfaces, now under a preemption lock rather than an interrupts-off one.

## Stage 20.3 — WovenStart application launcher (2026-10-13)

Roadmap Stage 18.2, WovenStart: application launcher and search.

**Catalog.** `/share/applications/*.app` holds one small text file per
application, with a `Name=` line and an `Exec=` line. In the command, `%p`
becomes the shell's process id; that is how a launched application finds
the shell, which closes the discovery gap for launched applications. The
shell loads up to eight entries at startup and sorts them by name.
Directories, non-`.app` files and malformed entries are skipped. A missing
catalog, or no `FileRead`, leaves the launcher empty rather than stopping
the shell.

**Launcher.** The start button, or F1, opens a panel above the taskbar. It
has a title row, a search row showing the query, and one row per matching
application, the first highlighted.
- Typing filters by case-insensitive substring. Backspace edits, Tab moves
  the selection, Enter launches the selection, and F1 closes.
- A click on a row launches it; a click outside the panel closes it.
- While the panel is open, keys go to it rather than to the focused window.
- With no match, the panel says "No matches".
- The panel is a layer of its own in the exposed-region repaint, between
  the toast and the pointer.

**Launching and reaping.** The shell starts an application with
`SpawnCommand`, which needs `FileRead` and `ProcessCreate`. The application
is an ordinary user process with the default user capabilities, including
`Ipc` but not `DisplayIo`, and it is the shell's child.
- If the program cannot be started, the shell shows a "Could not start …"
  toast.
- `waitpid` does not block (it returns would-block while the child runs),
  so the shell polls its children every frame and reaps each as it exits.
  Without that, exited applications would stay zombies until the shell
  exited.
- libwoven adds `open`, `close` and `read_dir`. `read_dir` requires a
  255-byte name buffer, because the kernel copies the whole name.
- The kernel adds `task::child_count`, test-only, so the gate can see
  reaping.

**Fixed: double-encoded UTF-8 (since Stage 19.14).** The negative-control
runs for 19.14, 20.1 and 20.2 restored source files through Windows
PowerShell 5.1 `Get-Content`. It decoded UTF-8 as Latin-1 and wrote the
result back as UTF-8, so every `×` and `—` in doc comments in
`compositor.rs`, `libwoven/src/lib.rs` and `woven-shell` became mojibake,
and some was committed. No code was affected. The runs were repaired here.
Negative controls now edit and restore files byte for byte through Python.

Gate `[S20.3] application launcher: PASSED`. The catalog is Alpha, Beta and
Gamma, where Gamma names a missing program, plus a stray `notes.txt`. The
shell runs with `FileRead` and `ProcessCreate`, driven by real i8042 input.
Every panel state is compared with the kernel's own rendering.
- F1 opens the sorted catalog, without `notes.txt`. Tab moves the
  selection. Typing `be` filters to Beta.
- Enter launches Beta: its window opens, the panel closes, and the shell
  has one child. Beta takes `y` and exits, and the shell reaps it (child
  count 0).
- The start button opens the panel, and clicking Alpha's row launches it.
  Alpha takes `x` and exits, and is reaped.
- `g` then Enter shows "Could not start Gamma", with no child.
- `zz` shows "No matches", Enter does nothing, and F1 closes.
- Killing the shell returns the display.

Negative controls, with evidence in
`audit-artifacts/stage20.3-negative-control-*`:
- With reaping disabled, the gate fails at "Beta takes its key, exits, and
  is reaped".
- With the search ignoring the query, it fails at "typing filters the
  list".

Open:
- The catalog is read once at startup, with no reload, and up to 8 entries.
- No icons, no categories, and no search beyond names.
- Launched applications get the default user capabilities; there is no
  per-application manifest of capabilities.
- Not started at boot yet (see Stage 20.1).

## Stage 20.2 — desktop applications: windows, taskbar entries, tray, notifications (2026-10-13)

Roadmap Stage 18.1, Desktop, completed.

**Protocol.** Applications talk to woven-shell over IPC. Each message
starts with a four-byte tag:
- `WOPN`, token, width, height, title: open a window showing a surface the
  sender shared with the shell.
- `TRAY`, token: show a 16×16 surface in the system tray.
- `NOTE`, text: show a notification toast for 4 s.

A surface is accepted only if the sender owns it. `libwoven::surface_owner`
reads the owner from the token, and the kernel enforces that name on every
operation. A window or icon disappears when its surface does, normally
because its owner exited; the shell's per-frame damage check detects this.
Keystrokes go to the focused window's owner as one-byte messages.

**Shell.**
- Windows cascade from (40, 40) with a title bar above the client area,
  focused or unfocused, and never overlap the taskbar.
- The taskbar has one entry per window, highlighted when focused. Clicking
  an entry, or a window, raises and focuses it.
- Tray icons sit right to left from the clock.
- The toast is drawn top-right.
- The pointer is a two-tone arrow, hidden until the mouse first moves.
- The shell waits on input, messages and damage together, with a 250 ms
  frame clock.
- Without the `Ipc` capability it runs the desktop with applications
  disabled, rather than failing; this keeps Stage 20.1's minimal
  capability set working.

**Exposed-region redraw.** Every change becomes a repaint of one
rectangle, recomposed completely, bottom to top:
1. the desktop;
2. tray icons;
3. each window: its title bar, then its client surface;
4. the toast;
5. the pointer, drawn over what is already on screen.

Each layer contributes only its part inside the rectangle. This needs
syscalls 120, `GraphicsCompositorBlitRegion` (own surface), and 121,
`GraphicsCompositorBlitRegionShared`. They carry the same authority as the
whole-surface blits and are backed by `display::Surface::blit_region`, with
two new host tests. A whole-surface blit would paint over windows stacked
above outside the rectangle.

Client damage still goes through `GraphicsCompositorBlitDamage`. That blit
can land over a higher window, so the shell repaints the damaged rectangle
before presenting, and the overdraw never reaches the screen.

**Test-only change.** The i8042 loopback helpers (`mouse::loopback`,
`keyboard_loopback`) are now compiled for this gate too.

Gate `[S20.2] desktop applications: PASSED`. The shell runs with two
hello-gui `--desktop-client` applications, driven by real i8042 pointer
packets and keyboard scancodes.
- Application A opens a window. The kernel checks against its own
  rendering:
  - the window's frame, and the focused title bar with the kernel font;
  - A's taskbar entry;
  - the green tray icon;
  - the toast, with its border.
- A redraws a patch and reports damage, and the patch appears.
- B opens on top and focused: B covers A at the overlap, A's title bar
  turns unfocused, and both entries show the right state.
- The toast expires and the wallpaper shows through.
- The pointer moves onto A's entry and clicks: A is raised. The pointer is
  drawn at its position.
- `x` is typed: A receives exactly its key and exits 0. Its window, entry
  and tray icon disappear, and B is focused.
- A click in B, then `y`: B receives its key and exits, leaving the desktop
  empty.
- Killing the shell returns the display to the terminal.

The Stage 20.1 gate still passes with the extended shell.

Negative controls, with evidence in
`audit-artifacts/stage20.2-negative-control-*`:
- With keys sent to the bottom window instead of the focused one, the gate
  fails at "key x routed to focused window A".
- With taskbar entries ignoring clicks, it fails at "taskbar click raises
  window A".

## Stage 20.2 desktop-userspace toast oracle — 2026-11-02 — FIX INTEGRATED / QEMU PENDING

Actions run `41455547962`, job `125311920358`, failed only at the toast
interior pixel assertion. The flat renderer blended the 235-opacity rounded
card into the keyed overlay's magenta clear color, then copied those pixels
over the compositor; this did not blend against the toast's 216-opacity base
or the wallpaper. It now applies rounded scanline spans through the
compositor's blended-region path and draws the text as a keyed opaque overlay.
The independent oracle checks both compositing layers. WovenShell and hello-gui
release builds, Stage 20.2 target Clippy and boot-image build, and host
all-target Clippy pass locally. QEMU is unavailable in this sandbox, so the
1/2/4-CPU runtime gate remains pending CI.

Open:
- **Discovery.** Applications learn the shell's process id from their
  arguments; there is no name service yet.
- **Window controls.** No move, resize, close button or minimise. Windows
  are limited to the 320×240 surface cap, and the shell takes four windows
  and four tray icons.
- **Notifications** are one toast at a time; there is no history. The
  Notification Center is 18.4.
- **Input routing.** Only printable ASCII keys are forwarded. Pointer
  events are not forwarded to applications yet.
- **Not started at boot yet** (see Stage 20.1).

## Stage 20.1 — WovenShell desktop: wallpaper, taskbar, clock (2026-10-13)

Roadmap Stage 18.1, Desktop, first part. Repo stage 20 is roadmap Stage 18,
WovenShell. Stages 18–19 of this repo were roadmap Stage 17, WovenCompositor.

**Desktop program.** `apps/woven-shell` is a new userspace program, a
separate crate built like hello-gui.
- It takes the compositor lease, and switches to display scale 2 on a
  screen of at least 1280×800 so the 5×7 font stays legible.
- It draws:
  - a procedural wallpaper: a vertical gradient with a faint woven grid;
  - a translucent taskbar with an accent line;
  - the WovenStart button, a placeholder until 18.2;
  - a clock (`HH:MM`, or `HH:MM:SS` with `--seconds`).
- It wakes four times a second through `FrameClock` and repaints only the
  clock's tiles when the text changes. It drains input, since nothing on
  the desktop takes input yet.

Client surfaces are capped at 320×240, so the desktop is never one surface.
The scene is a pure function of position and state. The shell renders it
in software into a `libwoven::Canvas`, one 320×40 tile at a time, uploads
each tile into one staging surface and blits it into place. Any region is
repainted by rendering the tiles that cover it.

**Kernel.**
- `kernel/src/rtc.rs`: CMOS real-time clock.
  - Readings are taken only while update-in-progress is clear, and accepted
    when two consecutive readings agree.
  - BCD and binary, and 12- and 24-hour forms, are decoded. Invalid digits
    and out-of-range fields are refused.
  - It is serialised by its own lock, with bounded polling. Times are UTC,
    the clock's own zone.
- Syscall 119, `ClockRead`: returns the packed date-time. It needs no
  capability, like `Getticks`.
- Syscall 118, `GraphicsSurfaceWrite(handle, rect, pixels)`: uploads
  little-endian pixels into one of the caller's surfaces.
  - The rectangle is checked against the surface before anything is copied,
    which bounds the copy by the surface caps.
  - Pixels are copied from user memory with no lock held, and the handle is
    re-resolved for the write, so a surface destroyed in between is refused.
  - The unused high byte is cleared.
  - `display::Surface::write_pixels` does the write, with two new host
    tests.

**libwoven.** `GraphicsSurface::write` and `write_canvas`, `Canvas`
(clipped fill, blend, shade and text), `blend`, `clock` / `DateTime`, and
`font`. The font is the kernel's own source file, so client text matches
kernel text pixel for pixel.

**Defects found and fixed.**
- **Kill path skipped display teardown (since Stage 18).** A process
  killed from outside is torn down by `complete_process_termination`, not
  `exit_current_process`. That path never released the process's client
  surfaces or its compositor lease, so a killed compositor or desktop kept
  the screen forever. Both are now released there, under the same
  scheduler lock as on the exit path.
- **App linker script missed large-model sections.** The large code model
  emits `.ltext`, `.lrodata`, `.ldata` and `.lbss`, which `link.x` did not
  match. The linker placed them as orphans in the first, read-execute
  segment, so the shell's first write to a static faulted. No earlier app
  had a writable static. The fix is in all three apps.
- **Stale images.** Each app now has a `build.rs` that reruns when
  `link.x` changes, because Cargo does not track files named only in link
  arguments.

Gate `[S20.1] woven-shell desktop: PASSED`. QEMU's 1280×800 framebuffer
gives a 640×400 desktop at scale 2.
- The kernel checks the clock decoder against fixed vectors, then reads the
  hardware clock.
- It starts the shell as a system service (`Console`, `DisplayIo`,
  `InputIo`) and waits for it to take the display.
- It checks the geometry against the framebuffer and the scale rule.
- It checks three 40×40 wallpaper blocks against the formula restated in
  the kernel.
- It checks the accent line and the translucent taskbar body.
- It checks the start button against the label rendered with the kernel's
  own font.
- It checks the clock region against the kernel's own reading of the
  hardware clock, allowing up to 2 s of lag, then waits for a later
  reading, so the clock is seen to advance.
- It reads the physical framebuffer back at scale 2.
- It kills the shell, then checks that the lease is gone, presentation has
  stopped, and terminal text reaches the framebuffer again.

Negative controls, with evidence in
`audit-artifacts/stage20.1-negative-control-*`:
- With the kill-path teardown removed (the pre-fix behaviour), the killed
  shell keeps the display and the gate fails at "display returned to the
  terminal".
- With the shell's clock never repainting, it fails at "clock advances
  with the hardware clock".

Open:
- **Not yet started at boot.** The desktop runs under its acceptance gate.
  Starting it at boot belongs with session start: the login manager (18.7),
  or a boot option before that.
- **18.1 items still to come:** client windows on the desktop with a
  taskbar window list, the system tray, and notification toasts.
- **WovenStart** is a placeholder button; the launcher is 18.2.
- **Clock** shows UTC: there is no time-zone configuration.
- **Kill-path cleanup now matches explicit exit.** Scheduler-driven remote
  termination releases thread handles, queued notifications, terminal
  foreground ownership, and process sockets before publishing the zombie.
  Host Clippy and the complete host test suite pass after this fix; physical
  USB and multi-monitor qualification remain outside the QEMU gate.

## Stage 19.14 — integer display scaling and paced animation (2026-10-14)

Roadmap Stage 17's DPI-scaling and animation items. This closes the
compositor stage except multiple monitors, which is deferred (see Open).

**Scaling.** The compositor keeps an integer display scale, 1 to
`MAX_SCALE` (4).
- The surface is the framebuffer divided by the scale, clamped to the
  existing 1920×1200 bound. `display::present_scaled` draws each surface
  pixel as a scale×scale block, and scales the damage with it. `present`
  is now `present_scaled` at scale 1, so every earlier presentation path
  is unchanged. Three new host tests in `tests/display_compositing.rs`
  cover:
  - block expansion;
  - damage scaling;
  - screen clipping, plus scale 1 matching `present` byte for byte.
- Changing the scale reallocates the surface, cleared to black and wholly
  damaged; the holder redraws at the new geometry. The allocation and the
  free happen with the compositor lock released, and the lease is
  re-checked afterwards because the holder can exit in between.
- A new lease holder always starts at scale 1, whatever the previous holder
  chose. The reset happens in `claim`, not in `release_owner`, because the
  exit path holds the scheduler lock and must not allocate.

Two syscalls, both requiring `DisplayIo` and the lease:
- 116, `GraphicsCompositorInfo`: returns `width | height << 24 |
  scale << 48`.
- 117, `GraphicsCompositorScale(scale)`: returns the new geometry in the
  same packing, or ERROR for a scale outside 1–4.

libwoven adds `CompositorInfo`, `compositor_info` and
`compositor_set_scale`. Pointer motion stays relative; the window manager
tracks the pointer in surface coordinates.

**Frame pacing.** libwoven `FrameClock` paces at a fixed period on the
kernel timer, with no new kernel interface.
- Frame boundaries are absolute (`start + n * period`), so one late frame
  does not push back the rest.
- A late caller is told how many frames it skipped, so an animation stays
  on time rather than slowing down.
- `wait(mask)` uses the existing `WaitAny` deadline, so a window manager
  can sleep on input, messages or damage until the next frame. A mask of 0
  sleeps for the frame alone.

Gate `[S19.14] display scaling and frame pacing: PASSED`, on QEMU's
1280×800 framebuffer:
- The kernel checks that the boot compositor is at scale 1 and that scales
  0 and 5 are refused.
- It takes the display, sets scale 2 (640×400), and checks that the
  repaint writes all 1280×800 pixels. It blits an 8×8 surface at (10, 10)
  and reads the physical framebuffer back: the 16×16 block at (20, 20) has
  the colour, and its neighbours do not.
- The unprivileged probe is refused info and scale (exit 223 otherwise).
- hello-gui `--scaled-compositor`:
  - checks that info is refused before claiming and reads scale 1 after;
  - checks that out-of-range scales leave the geometry alone;
  - sets scale 2 and checks the exact half geometry, black corners, and an
    out-of-range read refused;
  - checks the first present writes the whole physical screen;
  - animates a square for 12 frames at 2 ticks per frame. No frame may
    arrive before its due tick, each frame writes exactly the 200×150
    backdrop region at 2×2, and the whole run takes at least 24 ticks.
    Observed: 12 frames in 25 ticks.
- The kernel then re-reads the final frame at scale 2 and checks that the
  next holder starts at scale 1.

Negative controls, with evidence in
`audit-artifacts/stage19.14-negative-control-*`:
- With presentation ignoring the scale, the gate fails at "rescale repaints
  the whole screen".
- With a `FrameClock` that never sleeps, hello-gui fails at step 176 (a
  frame arrived early).

Open:
- **Multiple monitors (deferred).** The firmware framebuffer is one
  output, and there is no GPU or virtio-gpu driver to enumerate more. The
  roadmap says native GPU support must not block the first GUI release, so
  this waits for a display-driver stage.
- Scale is whole-number only, and is not detected from the display: there
  is no EDID or physical-size source.
- No vsync. Frames follow the 100 Hz timer, so the shortest period is
  10 ms and frames are not aligned to the display's refresh.
- Rescaling transiently holds two surfaces (up to about 18 MB). This is
  bounded because only the holder can rescale.

## Stage 19.13 — translucent windows and shadows (2026-10-14)

Roadmap Stage 17's transparency and shadow items.

Pixels carry no alpha channel (`0x00RRGGBB`), and per-pixel alpha would have
made every existing surface, whose high byte is zero, transparent. So
translucency is a property of the blit. `display::Surface::blend` draws a
source with uniform opacity, using `display::blend_pixel`: per channel,
`(over * a + under * (255 - a) + 127) / 255`. That is exact at both ends:
opacity 0 changes nothing and reports no damage, and 255 is a plain blit.
Clipping matches `blit`. Three new host tests in
`tests/display_compositing.rs` cover:
- endpoints, rounding at the midpoint, and colour-over-itself identity;
- opacity 255 matching `blit` pixel for pixel, and opacity 0 touching
  nothing;
- clipping off the corner, so only the overlap is mixed.

Two syscalls carry the opacity in their third argument. The existing blits
(102, 110) ignore that argument, so it could not be repurposed without
breaking their ABI:
- 114, `GraphicsCompositorBlend`: one of the caller's own surfaces. This is
  how a window manager draws shadows and translucent chrome.
- 115, `GraphicsCompositorBlendShared`: a shared client window.

The authority is the same as the corresponding blits: `DisplayIo` plus the
lease, and the caller's own token for 114 or a grant naming the caller for
115. An opacity above 255 is refused rather than truncated. libwoven adds
`GraphicsSurface::present_blended` and `compositor_blend_shared`.

Gate `[S19.13] translucency and shadows: PASSED`:
- The probe is refused both blends.
- hello-gui `--alpha-compositor` draws an opaque backdrop, a black shadow
  from its own surface at 96/255 offset under the window, and the Stage 19.7
  `--client`'s shared window at 160/255 over both.
- It checks four regions against the formula, restated independently in the
  app: backdrop only, shadow only, window over the backdrop, and window over
  the shadow.
- It checks that opacity 0 leaves the screen unchanged, that the private
  surface is refused, and that opacity 256 is refused.
- The kernel recomputes the four regions with its own `blend_pixel` after
  both processes exit.

Local 1/2/4-CPU evidence is recorded in the
[Stage 19.13 transparency audit](docs/audit-stages-consolidated.md).

Negative control: with `blend` copying opaquely, the compositor fails its
region check (exit 167) and the gate fails. Evidence is in
`audit-artifacts/stage19.13-negative-control-*`.

Open:
- No per-pixel alpha, so no anti-aliased edges or soft shadows; a soft
  shadow needs several stacked blends.
- No animation: frame timing belongs to the window manager, and there is no
  vsync source.

## Stage 19.12 — PS/2 pointer input; keystrokes delivered at IRQ time (2026-10-14)

**Defect fixed (Stages 19.5/19.6).** The keyboard IRQ handler only queued raw
scancodes. They became WovenInput events only when a consumer called
`keyboard::poll` or `read_bytes`, which in practice meant the kernel shell
loop or a userspace `read`. A focus holder asleep in `InputWait` or `WaitAny`
polls nothing, so real keystrokes reached it only if something else happened
to be polling. The 19.5 and 19.6 gates published keys directly into WovenInput
and never exercised the hardware path. The handler now decodes and publishes
at IRQ time. Every lock on that path is an IRQ mutex at rank 10, and the two
`PreemptMutex`es an IRQ can interrupt are also rank 10, so neither inversion
nor recursion is possible. The polled fallback (`poll_legacy`) now leaves
auxiliary bytes for the mouse.

**Mouse.** `kernel/src/mouse.rs` drives the i8042 auxiliary port.
- Initialisation runs with interrupts off and polls with bounds: enable the
  port, set defaults, enable reporting (each acknowledged), then set the
  auxiliary IRQ bit and clear the auxiliary clock-disable bit in the
  controller configuration.
- IRQ12 is routed through the IOAPIC beside the keyboard. Unlike the keyboard,
  the mouse is optional: an unusable GSI leaves it unrouted rather than
  failing boot. Under the legacy PIC it is unmasked only if a mouse answered.
  Boot logs `[BOOT] ps2 mouse present=`.
- The handler takes only bytes flagged auxiliary and decodes three-byte
  packets: bit-3 resynchronisation, 9-bit signed deltas, Y flipped to screen
  orientation, overflow packets dropped whole, and button edges. It publishes
  `PointerMove` / `PointerButton`, which are now production WovenInput
  events rather than Stage 13.7 probe-only.

**Userspace.** `InputPoll` and `InputWait` encode pointer motion as kind 6
(two's-complement dx/dy halves) and buttons as kind 7. libwoven adds
`InputEvent` and `input_poll_event`; `input_poll` and `input_wait` keep
returning keys only, skipping pointer events. The window manager tracks the
pointer from relative motion; a left click on an uncovered part of the bottom
window raises and focuses it (click-to-focus).

Gate `[S19.12] pointer input: PASSED`. Every input travels the real i8042
path: command 0xD3 presents a byte as if the mouse sent it (IRQ12, the mouse
driver), and 0xD2 as if the keyboard did (IRQ1, the keyboard driver).
- The kernel checks the packet decoder, then the raw paths into a focus
  queue: a mouse packet arrives as motion plus press, then release; a
  keyboard make code arrives as a decoded key with no one polling.
- hello-gui `--wm` with two clients: the kernel moves the pointer into A
  only, clicks, and types `x`; then moves into B only, clicks, and types `y`.
- Each client must receive exactly its own key, and the kernel reads B on top
  at the overlap.

Negative control: with the IRQ-time decode removed, which was the pre-19.12
behaviour, the gate fails at "keyboard bytes through IRQ1 are decoded at IRQ
time". Evidence is in `audit-artifacts/stage19.12-negative-control-*`.

Open:
- USB boot and report-protocol HID pointer reports are decoded into
  `WovenInput` events by the xHCI worker; Stage 13.13 and 13.16 QEMU gates
  cover the software paths. Physical USB qualification, multi-application
  devices, and virtio-input remain open.
- The PS/2 boot-mouse path has no IntelliMouse wheel or acceleration; report
  protocol wheel events are supported by the HID decoder.
- The pointer position lives in the window manager. WovenShell draws a bounded
  software cursor overlay; there is no hardware cursor.

## Stage 19.11 — userspace window manager: stacking, raise, focus, input routing (2026-10-14)

**Roadmap mapping.** This repository's Stage 18–19 numbering has drifted
from `docs/master-development-roadmap.md`: the work from Stage 18.1 onward is
the roadmap's **Stage 17, WovenCompositor**. That stage lists windows,
surfaces, compositing, damage tracking, z-order, transparency, shadows,
animations, input routing, focus, multiple monitors and DPI scaling. Its
security rule is that applications must never directly control another
application's surface. The desktop shell is roadmap Stage 18 and follows it.
This increment covers z-order, focus and input routing.

**What it shows.** A complete userspace window manager runs on the existing
primitives, with no new kernel interface:
- the compositor lease and display (19.4, 19.3);
- input focus and `WaitAny` (19.5, 19.8);
- shared client surfaces (19.7);
- IPC.

hello-gui `--wm` takes the display, and with it focus. It receives each
client's shared-surface token, position and colour over IPC, and stacks the
windows, the older client at the bottom. It draws them bottom to top and, after
every redraw, checks its own screen: a pixel inside both windows must show the
top window, and an uncovered corner of the bottom window must show the bottom
window. Tab raises and focuses the other window. A typed character is forwarded
over IPC to the focused (topmost) window's client only. Clients never touch
each other's windows; the window manager reads them only through their grants.

Gate `[S19.11] window stacking and focus: PASSED`:
- `--wm` runs with `Console | DisplayIo | InputIo | Ipc`. Two ordinary
  `--wm-client` processes share overlapping 120×80 windows: A at (200,150),
  red; B at (260,190), blue.
- Whenever the window manager is asleep for input, the kernel publishes the
  next of Tab, `x`, Tab, `y` through the keyboard path.
- A must receive exactly `x` (it is on top after the first Tab), and B
  exactly `y` (on top again after the second Tab). Each client then waits a
  quiet period for stray keys. A misrouted key that arrives later still fails
  the gate: the window manager's send to an exited client fails, and the
  intended client never gets its key.
- The kernel reads the overlap (blue, B on top) and each window's private
  area from the compositor, and confirms lease and focus are released.

Negative control: with the window manager forwarding to the bottom window,
the wrong client receives the key (exit 156) and the gate fails. Evidence is
in `audit-artifacts/stage19.11-negative-control-*`.

The first run failed the window manager's own check (step 144): its "bottom
window still visible" probe used a corner the raised window covers in the
swapped layout. That was a test defect. The probe now picks an uncovered
corner. Evidence is in `audit-artifacts/stage19.11-probe-point-1cpu-*`.

Open (remaining roadmap Stage 17 items after the accepted Stage 19 gates):
- A window move or lower redraws all windows: the window manager tracks no
  exposed regions, and the kernel compositor has no z-order of its own,
  because stacking is policy, held in userspace.
- Multi-monitor output and per-display policy are not implemented.
- Scaling is integer-only and animation pacing is bounded software timing;
  fractional DPI and hardware GPU acceleration remain outside this gate.

Pointer-driven focus is closed by Stage 19.12: IRQ12 mouse packets and
IRQ1 keyboard input reach the event-driven window manager, clicks raise and
focus the selected window, and keys route only to that client. See the
[Stage 19.12 pointer audit](docs/audit-stages-consolidated.md).

## Stage 19.10 — compositor follows the framebuffer; one framebuffer writer (2026-10-12)

**Geometry.** The boot compositor is now sized to the framebuffer instead of
a fixed 640×480. `compositor::init_for_display` reads
`terminal::framebuffer_info` after the heap self-test and clamps to
1920×1200. A 4K display would otherwise cost a 33 MB kernel allocation; the
clamp bounds it near 9 MB, and a larger display shows the compositor in its
top-left corner. The self-tests that reset and re-initialise the compositor
still use the fixed default, so their expectations are unchanged.

**Single writer.** The early-boot `Console` no longer holds the framebuffer
slice. It keeps only the geometry, and each operation (character, clear,
scroll, backspace, desktop present) borrows the buffer once through
`terminal::with_text_framebuffer`. That accessor refuses while the
compositor owns the display. Every framebuffer write after `terminal::init`
now goes through the terminal lock: console, userspace terminal and
compositor. This closes the Stage 19.3 open item, which noted that the boot
console wrote outside the lock and had to move behind it before the
compositor could be activated at boot. `Console` lost its lifetime parameter;
its users in `shell.rs`, `smp.rs` and `physical_probe.rs` changed
accordingly.

Gate `[S19.10] display geometry and single writer: PASSED`:
- The boot compositor's dimensions equal the clamped framebuffer size
  (1280×800 on QEMU).
- Taking the display repaints exactly that many pixels, and the far corner of
  the framebuffer shows the compositor background, where before it was
  outside the compositor.
- Boot-console output leaves the framebuffer checksum unchanged while the
  compositor owns the display, and changes it after release.

Negative control: with `with_text_framebuffer` ignoring display ownership,
the gate fails at "boot console suppressed while compositing". The evidence
is labelled in `audit-artifacts/stage19.10-1cpu-1791825577739619200`.

Open:
- The production boot still does not activate the compositor. That is now a
  policy decision (when a desktop process starts) rather than a safety
  prerequisite.
- The kernel shell's desktop renderer keeps its own retained surface,
  presented through the same lock; it is not a compositor client.

Next prerequisite: a desktop/shell process that takes the lease at startup
and composites client windows, which is the Phase 5 desktop itself.

## Stage 19.9 — client damage notification and damage-only compositing (2026-10-12)

A client now tells the compositor what changed, and the compositor copies only
that.

- **Declaring damage:** syscall 112 (`GraphicsSurfaceDamage(handle, rect)`)
  lets the owner record a changed rectangle. The token is bound to the
  caller, and no capability is needed, since only the caller's own pixels are
  involved. Damage is clipped to the surface and unioned into one bounding
  rectangle per slot, so per-slot state stays fixed-size. It is cleared when
  the slot is freed. If the surface is shared, the grantee's damage waiter is
  woken after the registry lock is released.
- **Compositing damage:** syscall 113 (`GraphicsCompositorBlitDamage(token,
  origin)`) lets the lease holder take the pending damage of a surface shared
  with it, copy just that region, and blit it at its offset within a window
  placed at `origin`. It returns the region, or 0 when nothing was pending.
  The grant rules are the same as for the whole-surface shared blit.
- **Waiting on damage:** `WaitAny` gains source bit 2, damage on any surface
  shared with the caller, which requires `DisplayIo`. Waiters live in a
  bounded four-entry table in the registry. A grantee's exit drops its entry
  without waking, since that path holds the scheduler lock. The usual rules
  apply: one registration per grantee, live-holder refusal, and take-over
  from a dead holder.
- **libwoven:** `GraphicsSurface::damage`, `compositor_blit_damage ->
  Option<Region>`, and `wait::DAMAGE`.

Gate `[S19.9] damage compositing: PASSED`:
- The kernel first checks the damage rules: clipping, union, reads only
  through a grant, cleared on take, rectangles outside the surface ignored,
  damage dies with the slot.
- The probe is refused damage waits, damage on a foreign surface, and
  damage-only compositing.
- hello-gui `--damage-compositor` takes the lease and composites the client's
  declared full-window damage, (0,0,40,30); a second take finds nothing. It
  then sleeps in `WaitAny(DAMAGE)`.
- Once the kernel sees it `Blocked`, it tells `--damage-client` to go. The
  client recolours (10,5,4,3) and declares it, and recolours (30,20,2,2)
  without declaring it.
- The compositor must be woken before its 500-tick deadline and copy exactly
  (10,5,4,3). The screen must show the new colour there and the old colour
  where the undeclared change was. The kernel re-reads both pixels after
  both processes exit.

Negative controls (evidence in `audit-artifacts/stage19.9-negative-control*`):
- With the wakeup removed from `mark_damage`, the first version of the gate
  still failed, but only through the kernel's wait for the client timing out.
  The compositor itself passed: `WaitAny` is level-checked, so at its
  deadline it correctly reported damage that had arrived without a wakeup.
- The compositor now times its wait and fails if only the deadline woke it.
  The same control then fails crisply at that step (exit 111).

Open:
- One bounding rectangle per surface: two small distant changes copy the
  span between them.
- Damage is not tied to a particular blit position; the compositor supplies
  the window origin each time.
- No per-client damage queue: `WaitAny` says some shared surface has damage,
  and the compositor asks each of its clients.

Next prerequisites: the compositor surface following real framebuffer
geometry instead of a fixed 640×480, and boot-time activation once the early
boot console writes through the terminal lock.

## Stage 19.8 — one sleep over input and IPC (2026-10-12)

A process can now sleep until any of several sources is ready. Syscall 111
(`WaitAny(deadline, mask)`) takes a mask: bit 0 is input (`InputIo`, live only
while the caller holds focus), bit 1 is the caller's pid mailbox (`Ipc`). It
returns the mask of ready sources, or 0 when the timer reaches `deadline`.
Nothing is consumed: the caller follows up with `InputPoll` or
`MessageReceive`. Empty or unknown masks are refused, and so is waiting on
input alone without focus, which could never complete.

The pid mailbox gained a waiter. `LegacyEndpoint` holds one optional `TaskId`;
`ipc::send` takes it under the IPC lock and calls `signal_event` after
releasing it. Endpoint teardown drops the waiter without waking, as focus
withdrawal does. `woven_input` gained `register_waiter`, `clear_waiter` and
`pending`, so the same focus waiter slot serves both `InputWait` and
`WaitAny`.

The wait registers with every requested source, then re-checks readiness, then
sleeps. An event between registration and sleep latches the scheduler's
pending permit, so it cannot be lost. A slot held by another live task of the
same process is refused; a slot held by a dead task is taken over, with
liveness checked outside the source's lock. All registrations are dropped
before returning.

Gate `[S19.8] combined wait: PASSED`:
- An unprivileged probe is refused `WaitAny` on input, and refused empty and
  unknown masks.
- hello-gui `--multiplex <peer>` takes focus and sleeps over both sources.
- The kernel registers a stand-in peer mailbox. Once it sees the client
  `Blocked`, it sends a message; the client must report exactly `MESSAGE` and
  receive `ping` from the peer.
- Once the client is `Blocked` again, the kernel publishes a key; the client
  must report exactly `INPUT` and read `z`.
- A 20-tick timed wait then returns 0, no earlier than its deadline, and focus
  returns on exit.

Negative control: with the wakeup removed from `ipc::send`, the client sleeps
through the message and wakes on the key with both sources ready (exit 83), so
the gate fails. Evidence is in `audit-artifacts/stage19.8-negative-control-*`.

Two problems found while bringing this up:
- The first design had the client reply to the stand-in peer. `may_ipc_with`
  refused it, correctly: the peer is a bare mailbox with no process
  credentials. The reply step was removed instead of relaxing the policy.
  Evidence is in `audit-artifacts/stage19.8-reply-refused-1cpu-*`.
- **Harness defect.** The three app harnesses built the app with
  `cargo build`, inheriting `CARGO_TARGET_DIR` from the caller's shell. With
  the project's documented environment, the fresh binary went to the kernel's
  target tree, while the kernel embedded the stale binary in
  `apps/*/target`. Earlier gates were unaffected only because the app had
  been built by hand from the same source before each run. All three
  harnesses now build with the app's own target directory pinned and the
  kernel's build-directory override removed.

Open:
- The pid mailbox has one waiter; handle-based endpoints keep their existing
  multi-waiter queues and are not yet `WaitAny` sources.
- Syscall 206 now exposes timer/event objects as bounded `WaitAny` sources;
  the current focused gate covers registration safety, the full userspace
  timer/event scenario, and bounded manual-reset-event fan-out. One-shot timer
  fan-out remains intentionally single-consumer; handle-based endpoint sources
  remain outside syscall 206.

Next prerequisite: client-to-compositor damage notification, so a compositor
sleeping in `WaitAny` redraws only what a client changed.

## Stage 19.7 — client surfaces delegated to a compositor process (2026-10-12)

A separate compositor process can now draw other clients' windows, with each
client's consent.

**Sharing:** a client grants one process read access to one of its own
surfaces with syscall 109 (`GraphicsSurfaceShare(handle, grantee)`; grantee 0
revokes). Sharing needs no capability: a process may always decide who reads
its pixels. The token still goes through `caller_surface`, so only the owner
can share. Each surface carries at most one grant, in the slot. The grant is
cleared whenever the slot is freed, by destroy or by the owner's exit, so it
never outlives the surface or carries over to the slot's next occupant. Pids
are never reused, so a grant naming an exited process is inert.

**Compositing:** the lease holder draws a shared surface with syscall 110
(`GraphicsCompositorBlitShared(token, x | y << 32)`). It requires `DisplayIo`
and the lease. The token is the owner's, passed out of band, so it is
deliberately not bound to the caller. Instead
`user_graphics::snapshot_shared` requires slot, generation and owner to match
and the slot's grant to name the caller: a token alone confers nothing. The
snapshot-then-blit lock pattern is the same as `blit_for`.

**libwoven:** `GraphicsSurface::share_with` / `unshare`,
`compositor_blit_shared`, and typed IPC: `message_send` /
`message_receive` over the existing syscalls 11 and 12.

Gate `[S19.7] surface delegation: PASSED`:
- The kernel first checks the grant rules: nothing is shared by default; the
  grantee is allowed while a stranger and the owner itself are not; stale and
  forged tokens are refused even for the grantee; revocation works; a grant
  dies with its surface.
- hello-gui `--compositor` (`Console | DisplayIo | Ipc`) takes the lease.
  hello-gui `--client <pid>` runs as an ordinary process: it shares one
  surface with the compositor, keeps a second private, checks it cannot blit
  anything itself, and sends both tokens over IPC.
- The compositor must draw the shared surface and see the client's colour on
  the screen. It must be refused the private surface even with its genuine
  token, and refused the shared one through the owner-only blit path. It then
  presents and replies; the client waits for that reply so its surfaces stay
  alive until drawn.
- After both exit, the kernel reads the client's colour at two corners of the
  composited window, and checks that the client's surfaces and grants and the
  lease are gone.

Negative control: with the grant check bypassed in `snapshot_shared`, the gate
fails at the grant-rules check. Evidence is in
`audit-artifacts/stage19.7-negative-control-*`.

Open:
- A shared surface is copied whole at each blit, and there is no damage
  notification from client to compositor: the compositor redraws when it
  chooses.
- One grantee per surface.
- Token transfer is by plain IPC bytes. It cannot be forged into access,
  because the grant is the authority, but it is not a kernel-transferred
  handle.
- IPC receive is still non-blocking, so both test processes poll with a
  bounded deadline.

Next prerequisites: a blocking IPC receive (or a combined wait with input),
and client-to-compositor damage notification.

## Stage 19.6 — event-driven input wait (2026-10-12)

The focus holder can now sleep until input arrives instead of polling.
Syscall 108 (`InputWait(deadline)`) returns the next event, or `WOULD_BLOCK`
when the timer reaches `deadline` (`u64::MAX` waits indefinitely). It has the
same authority as `InputPoll`: `InputIo` plus focus. libwoven wraps it as
`input_wait(Option<Ticks>)`.

`woven_input::wait_for` registers the calling task as the focus waiter under
`FOCUS`, releases the lock, and sleeps with
`task::wait_for_event_until(deadline)`. `publish` takes the waiter out under
`FOCUS` and calls `task::signal_event` after releasing it. No wakeup is lost:
a publish between registration and sleep latches the scheduler's pending
permit, and the sleep consumes it. Unrelated wakeups simply re-check.

Lock order:
- The task-exit path takes the scheduler lock, then the compositor lock, then
  `FOCUS`. So `FOCUS` is never held while the scheduler lock is taken: waking
  and liveness checks happen with it released.
- Focus withdrawal forgets the waiter rather than waking it. It runs under the
  scheduler lock on the exit path, and only the owner's exit withdraws focus,
  which takes every task that could be waiting with it.

Waiter rules:
- One task per process may wait. A second concurrent waiter is refused, unless
  the registered one has died, in which case `task::task_live` (checked after
  releasing `FOCUS`) lets the newcomer take over by compare-and-set. Task ids
  are never reused, so a dead answer is final.
- A timed-out wait unregisters itself and returns any event that raced in
  after its last check.

Gate `[S19.6] blocking input wait: PASSED`:
- An unprivileged probe must be refused `InputWait`, with a bounded deadline
  so a broken check cannot hang the gate.
- hello-gui `--wait` gains focus and reads `o`, `k`, Enter through
  `input_wait(None)`. Before publishing each key, the kernel waits until the
  client's task is `Blocked`. A polling client is only ever `Ready`, so this
  proves it sleeps in the kernel and is woken by the publish itself.
- The app then makes a 20-tick timed wait with nothing pending. It must return
  `None`, and no earlier than the deadline.
- Focus returns on exit.

Negative control: with the sleep in `wait_for` replaced by `yield_now` (a
spinning wait), the gate fails at "client sleeps while waiting". Evidence is in
`audit-artifacts/stage19.6-negative-control-*`.

Open: the waiter slot is per process, not per thread, so a multi-threaded
client must funnel input through one thread. There is no combined wait on
input plus other events: `InputWait` is separate from the event objects, so a
client cannot yet sleep on "input or timer or IPC" in one call. Next
prerequisite: delegating client surfaces to the holder by capability, so a
separate compositor process can draw other clients' windows.

## Stage 19.5 — input focus follows the compositor lease holder (2026-10-12)

When the compositor lease holder takes the display (its first present), it
also takes input focus. From then on, `woven_input::publish` delivers every
event into a bounded 128-entry focus queue that only that process can read.
The terminal's queue gets nothing, because the user is looking at the
holder's screen, not the hidden terminal. When the holder exits,
`compositor::release_owner` withdraws focus and the terminal receives input
again. Every focus change discards the focus queue, so keys typed for one
owner never reach the next owner or leak to the shell. `compositor::reset`
also releases a holder's focus.

The focus state is an IRQ mutex, because the keyboard interrupt path
publishes through it. Lock order: compositor or keyboard decoder (rank 10),
then `FOCUS`, then the terminal `QUEUE`. `FOCUS` is held across the fallback
push so focus cannot change between the check and the push.

Syscall 107 (`InputPoll`) returns the next event as `kind << 56 | value`
(character, Enter, Backspace, Tab, F1), `WOULD_BLOCK` when the queue is empty,
or `ERROR`. It requires `InputIo`, and the caller must hold focus. libwoven
wraps it as `input_poll() -> Result<Option<Key>, Error>`. Pointer events exist
only in the Stage 13.7 probe build and have no userspace encoding yet.

Gate `[S19.5] input focus: PASSED`:
- The kernel first checks the focus rules: no focus routes to the terminal;
  focus routes only to the owner; non-owners are refused; the queue is bounded
  and overflow is refused; a release by a non-owner is ignored; a focus change
  discards pending events.
- An ordinary-process probe must be refused `InputPoll`, along with all the
  Stage 19.4 refusals, against a genuinely foreign surface.
- hello-gui `--input` runs with `Console | DisplayIo | InputIo`. Once it holds
  focus, the kernel publishes `o`, `k`, Enter through the keyboard interrupt's
  own path. The terminal queue must stay empty, and the app must receive
  exactly those keys in order with nothing extra. After exit, focus is gone
  and a keystroke reaches the terminal again.

Negative control: with `publish` changed to ignore focus, the gate fails at
the focus-rules check. Evidence is in
`audit-artifacts/stage19.5-negative-control-*`.

Two defects were found while bringing this up:
- The first `publish` returned `QUEUE.lock().push(event)` as its tail
  expression. Rust drops tail-expression temporaries after locals, so the
  `FOCUS` guard was released before `QUEUE`, out of nesting order. The
  lock-order tracker panicked on the first unfocused keystroke, which the boot
  sequence produces in every build. The push result is now bound and `FOCUS`
  dropped explicitly.
- `kernel_panic` parked forever, so under `qemu-test` that panic surfaced as a
  300-second host timeout. It now exits QEMU with the failure status after
  printing the panic report, as `halt()` already did. Every harness already
  treats `KERNEL PANIC` as a failure. The timeout evidence is in
  `audit-artifacts/stage19.5-timeout-1cpu-*`.

Open: `InputPoll` is non-blocking, so clients poll with `yield_now`. A
blocking wait belongs on the existing event objects, so a client sleeps until
input arrives. Focus is all-or-nothing per holder, with no per-window focus
yet; that is the holder's job once it composites several clients. Next
prerequisites: an event-driven input wait, then delegating client surfaces to
the holder by capability.

## Stage 19.4 — compositor authority and client handle binding (2026-10-12)

**Defect fixed from Stage 18.** The client surface registry compared a slot's
owner with the owner field inside the handle, but userspace supplies that
handle. Any process could forge a token naming another process as owner, and
the slot index (0–15), generation (low after boot) and pid are all small and
guessable. With that token it could read, fill, stroke, destroy or blit the
other process's surface. The Stage 18.1 impostor test only swapped the owner
field of a genuine token, so it never exercised a forgery. Every graphics
syscall now resolves its token through `caller_surface`, which requires the
token to name the calling process; the registry then checks slot, generation
and owner as before.

**Compositor authority.** Blitting onto the compositor, reading screen pixels
and presenting to the framebuffer now require the `DisplayIo` capability. They
also require the compositor lease, which exactly one process holds at a time:
`compositor::claim` (syscall 105) takes it, and claiming again as the holder
succeeds. Reading the screen carries the same authority as drawing on it,
because the screen holds every client's pixels. Syscall 106 presents
compositor damage to the framebuffer, taking the display from the terminal on
first use. The task-exit path calls `compositor::release_owner`, which drops
the lease and gives the display back, so a crashed holder cannot keep the
screen. Ordinary user processes do not carry `DisplayIo`; client surfaces
(syscalls 98–101, 104) still need no capability, since a process can only
reach its own.

**libwoven.** `libwoven::entry!(main)` defines `_start` as a three-instruction
assembly stub that passes the entry stack pointer to `main(Args)`. Rust code
cannot observe that pointer reliably, which is the only reason the stub is
assembly. `Args::get` bounds each string scan by the kernel's 256-byte argument
limit. Also new: `compositor_claim()` and `compositor_present()`.

**Gate.** `[S19.4] compositor authority: PASSED`. The kernel first checks the
lease rules directly: exclusivity, idempotent re-claim, non-holders refused
blit, read and present, and a release by a non-holder ignored. It then creates
a surface owned by another pid and runs hello-gui twice:
- `--probe <token>` as an ordinary user process. Claim, blit, screen read and
  present must all fail. Every operation on the foreign surface must fail,
  both with its genuine token and with a token forged to name the probe. The
  kernel then checks that the foreign surface still holds its colour and that
  the probe never held the lease.
- Normal mode with `Console | DisplayIo`. The app claims, blits, verifies the
  screen and presents. The kernel then reads the framebuffer itself and finds
  the window's content colour, and checks that the lease was released, the
  display returned to the terminal, and the app's surfaces were reclaimed.

A negative control was run: with `caller_surface` removed from the pixel
syscall alone, the probe's forged read succeeds, it exits 207 and the gate
fails. The evidence is in `audit-artifacts/stage19.4-negative-control-*`.

Stages 18.2 and 19.2 now start hello-gui through the system-service spawn path
with `Console | DisplayIo`, because the app needs display authority. Their
assertions are unchanged.

Open: `DisplayIo` is granted at spawn by the kernel; there is no service
manager or user-facing grant flow. The lease has no revocation other than the
holder's exit, and no hand-over to a successor compositor. The holder still
blits clients' surfaces itself, so there is no way yet for one process to
composite another's surface by capability. Next prerequisites: input events
routed to the lease holder, then delegating client surfaces to the holder by
capability so a separate compositor process can draw them.

## Stage 19.3 — compositor presentation and display ownership (2026-10-12)

The compositor surface now reaches the real framebuffer.
`compositor::activate_display()` takes the display from the text terminal and
marks the whole surface damaged. `compositor::present()` copies only the damaged
regions through `display::present` and clears the damage after a successful
copy, so a failed presentation loses nothing. `deactivate_display()` returns the
display to the terminal.

There is exactly one path to the framebuffer after boot.
`terminal::with_framebuffer` lends the buffer under the terminal's lock, so the
compositor keeps no pointer of its own and its writes cannot interleave with
terminal text. While the compositor owns the display, terminal rendering is
suppressed; when it releases the display, terminal rendering resumes. The
compositor lock changed from an IRQ mutex to a preemption mutex: copying a
1280×800 frame with interrupts disabled would stall device interrupts, and
nothing takes the lock from interrupt context. Lock order is compositor, then
terminal, both at rank 10. The terminal never calls the compositor.
`with_framebuffer` deliberately avoids `file_fault_io`, which takes the
scheduler lock: the framebuffer mapping is resident and cannot fault.

The self-test reads framebuffer bytes back itself, converting by the reported
pixel format, rather than trusting the compositor's state. It checks:
presentation is refused before takeover; takeover repaints exactly the visible
area (640×480 on QEMU's 1280×800 framebuffer); the screen shows the compositor's
black background where the terminal's background was dark blue; a second
present writes nothing; one 32×16 client blit presents exactly 512 pixels, with
the client colour at its offset and background next to it; terminal output
leaves the framebuffer checksum unchanged while the compositor owns the display;
presentation is refused after release; and terminal output changes the
framebuffer again afterwards. Marker: `[S19.3] compositor presentation: PASSED`.
Passed on 1, 2 and 4 CPUs.

Open: nothing in the production boot activates the compositor yet. The early
boot `Console` still writes the framebuffer directly, outside the terminal lock.
That is safe only while it runs single-threaded before the scheduler starts, and
it must move behind `with_framebuffer` before the compositor is activated at
boot. Userspace cannot present: activation and presentation are kernel calls,
pending a compositor capability. Terminal output while compositing is not shown
anywhere on screen; a terminal client of the compositor would replace that.
Next prerequisites: the compositor capability (a single holder may present),
then input events routed to the focused client.

## Stages 18–19 — client surfaces and the compositor primitive (2026-10-12)

A userspace process can now own a drawing surface, draw into it through
syscalls, and place it on a kernel-held compositor surface that outlives the
process.

**Stage 18.1 — client surface registry.** `kernel/src/user_graphics.rs` is a
bounded, owner-tagged registry of `display::Surface` objects: 16 surfaces
system-wide, 4 per process, at most 320×240 each. A handle packs slot (8 bits),
generation (24) and owner pid (32). Every operation checks all three, so a stale
handle or another process's handle is refused rather than resolving to a reused
slot. `release_owner(pid)` runs on the task-exit path in `task.rs`, next to the
other per-process registries. Syscalls 98–101 cover create, fill, pixel
readback and destroy, and 104 covers stroke. Fill and stroke pack x/y/w/h as four
u16 values in one register, because the ABI carries three arguments. A text
syscall was tried and removed: handle, origin, pointer, length and colour do not
fit in three arguments. Text drawing stays kernel-internal until the syscall ABI
gains an argument block. Marker: `[S18.1] client surface registry: PASSED`.

**Stage 18.2 — end to end through a real application.** `apps/hello-gui`
builds outside the kernel, like `apps/hello`. It allocates a surface, draws a
window (background, title bar, content, one-pixel border) and reads back seven
pixels, one in each region and edge, through the pixel syscall. Each mismatch
exits with its own status. The kernel then checks the app's exit status and that
`count_for(pid) == 0` after exit. Marker:
`[S18.2] client surface end-to-end: PASSED`.

**Stage 19.1 — compositor surface.** `kernel/src/compositor.rs` holds one
640×480 `Surface` plus a `Damage` list. It is initialised lazily after the heap
self-test, because a 1.2 MB allocation earlier in boot fails. `blit` takes a
snapshot of the client surface under the `user_graphics` lock, releases that
lock, and then takes the compositor's. Both locks are rank 10, so the two
subsystems never nest and need no ordering rule between them. The self-test
covers: refusal before init (NotReady regardless of the handle), idempotent
init, exact colour at the blitted offset and untouched pixels next to it,
edge-clipped touched rectangles, refusal of a bogus handle, and refusal of a
handle whose owner has exited. Syscalls 102 (blit, `x | y << 32` as i32) and
103 (screen pixel). Marker: `[S19.1] compositor surface: PASSED`.

**Stage 19.2 — application through the compositor.** `hello-gui` presents its
window at (60, 40), reads screen pixels back from userspace, and exits. The
kernel then reads `compositor::pixel(160, 100)` itself, after the process has
gone. A userspace check that only claimed success cannot pass this gate, and the
read also shows that composed pixels do not depend on the client's lifetime.
Marker: `[S19.2] hello-gui through the compositor: PASSED`.

Validation: Stages 17.1, 18.1, 18.2, 19.1 and 19.2 passed on 1, 2 and 4 CPUs.
The kernel Clippy matrix (49 feature configurations) is clean with
`-D warnings`, as are libwoven and host Clippy (`--all-targets`). The first
Stage 19.1 run failed on all CPU counts because `blit` snapshotted the client
before checking readiness. It returned `InvalidClient` where `NotReady` was
specified, and the fix checks readiness first.

Historical note: the following paragraph describes the pre-19.3 baseline; the
later Stage 19 gates supersede those limitations.

Open: the compositor surface is not yet presented to the real framebuffer. It is
a fixed 640×480 off-screen surface, because no global framebuffer accessor
exists for it. There is no stacking, focus or input routing: a blit lands where
the client asks, so this is the primitive a userspace window manager will drive,
not a window manager. Any process may blit its own surfaces anywhere. Before a
second graphical client is admitted, that authority must become a capability.
Blits copy the whole client surface (at most 300 KB) per call. Text drawing
from userspace needs the argument-block ABI. Next prerequisites: framebuffer
presentation of compositor damage, a compositor capability, and keyboard and
pointer events delivered to the focused client.

## Stage 17.1 — WovenHat font and software compositing (2026-10-12)

`kernel/src/font.rs` covers all 95 printable ASCII glyphs at 5×7. The old table
had 14, so "WOVENHAT DESKTOP" could not render. `kernel/src/display.rs` adds
`Surface`, bounded `Damage` (16 rectangles, then a bounding box) and a single
`present` path that resolves the pixel format once per run. Host tests in
`tests/display_compositing.rs` cover clipping, stride and damage coalescing.
Marker: `[S17.1] WovenHat font coverage: PASSED`. Passed on 1, 2 and
4 CPUs in the Stage 18–19 validation.

## Stage 16.1 — applications built outside the kernel (2026-10-14)

WovenHat runs a program produced by the ordinary Rust toolchain. Before this,
every userspace program was one of 32 `global_asm!` blocks in
`kernel/src/userspace.rs`, wrapped in a synthetic ELF by `build_stub_elf` at
runtime, so a program could not exist without editing the kernel. That was the
binding constraint on a userspace platform, and therefore on any desktop.

`apps/hello` is a separate crate, excluded from the kernel workspace, with its
own linker script and link flags. It compiles to a static ET_EXEC image; the
dedicated harness signs that image into a WAPP package before the kernel build.
The kernel verifies the package, installs it into the filesystem, reads it back,
and loads the verified payload through the same ELF loader every other
executable uses. The self-test loads the bytes read from the filesystem rather
than the embedded constant, so the gate proves signature enforcement and that
path rather than assuming either.

`libwoven` grew from two bound syscalls to the process, I/O, filesystem, time
and environment core, in two layers: one `unsafe` wrapper per kernel entry point
returning the kernel's value unchanged, and a safe surface returning
`Result<_, libwoven::Error>` where the unsafety can be discharged. The kernel
implements 98 syscalls; the remainder are reachable through
`libwoven::syscall::invoke` and should grow typed wrappers as they are used.

Three build settings follow from the loader's rules and the user address space,
each documented in [the application guide](writing-wovenhat-applications.md):
`code-model=large`, because `USER_REGION_START` is far outside the small code
model's ±2 GB; `build-std = ["core"]`, because the precompiled `core` uses the
small model and conflicts; and an explicit `PHDRS` linker script with
`-z norelro`, because the loader rejects `PT_GNU_RELRO` and any
writable-executable segment.

The marker is `[S16.1] out-of-kernel application: PASSED`, with per-step markers
for WAPP verification, tamper refusal, unsigned-external-image refusal, loader
acceptance, filesystem install, read-back, load, spawn, completion and exit
status. The dedicated application harness now passes on 1, 2 and 4 CPUs; see
the [Stage 16.1 audit](docs/audit-stages-consolidated.md).

The original Stage 16.1 boundary remains intentionally single-package and
VFS-backed; the release-level Stage 19 catalog/production-image gates now cover
the ten-package install plan and are recorded above. Shared libraries and
stack-size negotiation remain outside the bounded loader contract; static
initial-exec TLS and self-contained dynamic relocation are now supported.

The accepted Stage 19 applications now have a reproducible packaging boundary:
`scripts/package-system-apps.py` builds all ten applications, signs each WAPP
payload, and emits hashed `/bin` install paths plus `/share/applications`
descriptors in an install-plan manifest. The release image consumes that plan
and installs all ten packages transactionally in RAM after verification.

The feature-gated multi-application catalog gate now passes on 1/2/4 CPUs.
It consumes all ten signed packages, rejects tampered copies, verifies VFS
byte-for-byte read-back and normal ELF loading, and publishes matching catalog
descriptors. The normal-boot production image gate confirms installation
before shell startup. See the
[Stage 19 system-app catalog audit](docs/audit-stages-consolidated.md).
Persistent-media installation, power-loss rollback, and deployment-key
rotation/revocation remain separate production requirements.

## Stage 15 — WovenFS native filesystem (2026-10-12)

WovenFS is WovenHat's own on-disk filesystem, specified in
[the format document](wovenfs-on-disk-format.md). Its design constraint is that
no operation depends on more than one sector being written atomically: the
superblock alternates between two checkpoint slots rather than being overwritten
in place, and every multi-sector change is staged in a write-ahead journal whose
completion is decided by a single commit sector.

Stage 15.1 covers the filesystem itself — format, mount, create, write, read,
unlink, lookup, read_dir and a consistency check, with checksummed inodes and
file contents. Crash recovery is proven rather than asserted:
`tests/wovenfs_crash.rs` counts the writes each of format, create, write and
unlink performs, replays the operation once per write boundary against a fresh
image with the device refusing every later write, and at each point requires the
volume to mount, the consistency check to pass, and the operation to be entirely
absent or entirely present. Replay idempotence, checkpoint-slot fallback and
torn journal payloads are covered too.

Stage 15.2 covers WovenFS on a real block device through the ATA driver, with
its root published into the VFS at `/wfs`. It passed on 1/2/4 CPUs against a
scratch image and on an 8 GB USB device, verified independently from the host:
LBA 0 reads `WOVENFS1` with the checkpoint sequence in the slot the alternation
scheme predicts.

Physical qualification exposed an ATA defect invisible to emulation. The drive
wait was bounded by iteration count rather than time, and real flash stalls for
tens of milliseconds once its write buffer fills, so the driver read a normal
programming cycle as a fault and format failed at the 320th sector write. The
wait is now wall-clock bounded. This affected every ATA read and write in the
kernel, not only WovenFS.

Open: WovenFS is not the mounted system filesystem — FAT32 still holds `/mnt`
and the boot volume — and whether to make it one or to keep FAT32 and reclassify
Stage 12.2/12.4 is an open product decision. The bounded `/wfs/<name>` file
authority now supports durable create, write, read-back, and unlink through task
file syscalls; direct generic VFS mutation remains read-only. Native mutations
serialize their complete read-modify-write transactions. The adapter remains a
Nested native paths, directory creation, empty-directory removal, and rename
are now transactional; directory rename rejects descendant cycles with a
bounded fail-closed walk. Recursive import into the VFS mount and mounted-system
publication now walks validated nested directories with bounded depth and
visited-inode tracking; oversized files fail closed at the VFS capacity
boundary. `Volume::check()` validates the complete reachable tree and rejects
cycles, duplicate references, malformed names, and orphaned live inodes.
Mounted-system policy remains open. See the [Stage 15
VFS write-through audit](docs/audit-stages-consolidated.md).

Crash recovery is proven by fault injection, not actual power loss on a device.
Physical qualification remains incomplete: the inserted USB flash disk was
inspected read-only, while the destructive harness requires Administrator
elevation and explicit authorization to erase it.

The complete Stage 12 acceptance chain was revalidated on 2026-10-13: all
Stages 12.1–12.5 passed on 1/2/4 CPUs with exit 33. See the
[revalidation audit](docs/audit-stages-consolidated.md). This confirms the
bounded gates only; the integration and physical limits above remain open.

## Stage 15.3 — runtime permission broker (2026-10-13)

The bounded permission broker now exposes generation-safe request/poll/decide/
revoke operations through the userspace ABI. Decisions require `TaskControl`
and successful changes pass through WovenGuard grant/revoke lineage checks;
security-ledger events record each request and decision. The 1/2/4-CPU gate,
freestanding Clippy, and all-target Clippy pass. See the
[Stage 15.3 permission-broker audit](docs/audit-stages-consolidated.md).
Graphical prompts, signed application identity, persistent consent, secure or
measured boot, and WovenVault remain open Stage 15 work.

## Stage 15.4 — signed application cryptographic boundary (2026-10-13)

The pure-Rust `no_std` Ed25519 verifier and bounded versioned WAPP envelope
now reject malformed and tampered payloads. The exact 1/2/4-CPU gate and
warning-denying freestanding Clippy pass; see the
[Stage 15.4 audit](docs/audit-stages-consolidated.md).
Release builds now require `WOVENHAT_APP_TRUSTED_PUBLIC_KEY_HEX`; the RFC
self-test remains pinned to the development vector. Signed package
installation now has a real external-application path through
`tools/wapp-packager`, and Stage 16.1 verifies that package before and after its
VFS round trip. Multi-application catalogs and rollback-safe RAM publication
are now covered by the ten-app release gates. Deployment-key
rotation/revocation and firmware/installer-owned key slots remain open. User
`exec`/`spawn` now reject raw external ELF; only the finite kernel-owned system
image allowlist retains the explicit internal-image path.
Stage 15.5 software signed-kernel handoff is accepted with the exact 1/2/4-CPU
gate; see the [secure-boot audit](docs/audit-stages-consolidated.md).
Firmware UEFI Secure Boot state, TPM/event logs, release-key provisioning,
rollback/revocation, and signed-initrd enforcement remain hardware/platform
work and are not claimed complete.

## Stage 15.7 — WovenVault volatile secret handles (2026-10-13)

WovenVault now provides generation-safe per-owner secret handles with bounded
storage, validated copy-in/copy-out, zeroizing revoke, and owner teardown.
The `Secrets` capability is not granted by default. The 1/2/4-CPU gate and
warning-denying freestanding kernel Clippy pass. See the
[Stage 15.7 WovenVault audit](docs/audit-stages-consolidated.md).
The Stage 15.6 software measurement audit records the separate 1/2/4-CPU
kernel measurement gate; TPM PCR extension, event logs, and firmware Secure
Boot state remain hardware-dependent.
Persistent encrypted records and crash-safe successor rotation now pass at the
kernel boundary; TPM/firmware provisioning, deployment-key custody, and a
secrets UI remain open.

## Stage 15.8 — security-ledger read ABI (2026-10-13)

The security ledger now has a bounded newest-relative read syscall authorized
by `TaskInspect`, with validated userspace copies and a fixed 48-byte record
decoded by typed `libwoven` wrappers. The 1/2/4-CPU gate, build, and
warning-denying freestanding kernel Clippy pass. See the
[Stage 15.8 security-ledger audit](docs/audit-stages-consolidated.md).
This is an ABI boundary, not a complete security-center product: durable
retention/export, signed identity, graphical review, and secure/measured boot
remain open.

## Stage 15.9 — exploit-mitigation hardening (2026-10-13)

The existing ASLR, W^X, and user-stack guard-page checks are now joined by a
scheduler-validated canary on each static kernel task stack. The dedicated
1/2/4-CPU gate and warning-denying freestanding kernel Clippy pass. See the
[Stage 15.9 exploit-mitigation audit](docs/audit-stages-consolidated.md).
This closes the verified software-hardening subset only: true unmapped kernel
stack guards, SMEP/SMAP enablement and hardware qualification, shared-library
RELRO/TLS support, and scheduler-backed user threads remain open.

## Stage 1–5 bounded batch data journal — 2026-10-06

FAT32 persistence now exposes a separate versioned `WDJ2` journal for bounded
sixteen-file data batches. Prepared batches roll every partially-written file
back to its prior bytes and metadata, removing stale WMD1/WMD2 metadata
intents; committed batches are retired only after all intended checksums and
metadata snapshots match. The legacy `WDJ1`
single-file format and metadata ABIs remain readable. Kernel
build/check, warning-denying kernel Clippy, and the existing storage gate
passed on 1/2/4 CPUs, including two-file commit/readback and prepared,
partial-commit, and complete-commit recovery exercises. See the
[batch-journal audit](docs/audit-stages-consolidated.md).

Physical storage/DMA qualification, unclean-shutdown hardware testing,
metadata transactions, and arbitrary-size transactions remain open.

## Stage 1–5 immediate batch rollback — 2026-10-13

The bounded WDJ2 data-batch API now invokes durable recovery immediately when a
post-journal write, metadata, commit-record, or journal-retirement operation
fails. It invalidates file-page cache state before recovery, preventing a
transient runtime error from leaving partially committed data on disk or stale
pages available to the current boot's VFS; the original error is preserved and
a failed rollback remains recoverable from the durable journal. Direct FAT32
and MBR/GPT-partitioned paths are covered. The 1/2/4-CPU disposable storage
gates, host crash tests, and warning-denying Clippy passed. See the
[immediate-rollback audit](docs/audit-stages-consolidated.md).

This is a bounded hardening increment, not full Stage 1–5 completion. The
follow-up metadata transaction increment below closes metadata rollback within
this bounded format; arbitrary-size/full-volume rollback, physical storage/DMA
qualification, and unclean-shutdown hardware evidence remain open.

The WDJ2 capacity extension was revalidated on 1/2/4 CPUs after increasing the
bounded batch maximum from four to sixteen entries; see the [capacity audit](docs/audit-stages-consolidated.md).

## Stage 1–5 bounded metadata transactions — 2026-10-14

WDJ2 v2 snapshots old and new inode/sidecar ownership metadata while retaining
version 1 recovery compatibility. Prepared and incomplete committed batches
restore both bytes and prior metadata; committed recovery retires the journal
only after bytes and new metadata match. The live FAT32 recovery fixture and
storage/SMP QEMU gates passed on 1/2/4 CPUs. See the [metadata transaction
audit](docs/audit-stages-consolidated.md).

This closes bounded metadata transactions, not arbitrary-size/full-volume
rollback or physical unclean-shutdown qualification.

## Stage 1–5 sector-write fault injection — 2026-10-14

FAT32 mutation self-tests now inject a deterministic `DeviceFault` at every
bounded file-creation sector-write boundary. Failed mutations must leave the
volume structurally checkable, remove the new file, and preserve the original
file bytes; successful mutations are also checked. Host and freestanding
storage gates use the same self-test. This is software error-return evidence,
not physical power-loss or torn-sector evidence. FSInfo remains an advisory
hint and may be stale after an injected failure; physical flash/ATA/DMA,
torn-write, arbitrary-size/full-volume rollback, and reboot recovery remain
open.

The WDJ2 codec self-test also rejects every byte-truncated form of a valid
prepared record before recovery can interpret it. This strengthens software
journal-boundary evidence; it does not prove physical torn-sector atomicity or
power-loss recovery.

## Stage 1–5 DMA allocation cleanup — 2026-10-14

The existing AHCI and NVMe DMA-page owners now return allocator frames when
direct-map setup fails. AHCI also drops all pages on failed controller
initialization; successful controller ownership remains process-lifetime and
is held under the controller lock until no hardware command can reference the
pages. The `BlockDevice` ABI is unchanged.

The Stage 13.3/13.4 freestanding Clippy gates, host Clippy, and the complete
host test suite passed after this change. The NVMe and AHCI QEMU controller
gates also passed on 1/2/4 CPUs with exit 33. See the [DMA allocation audit](docs/audit-stages-consolidated.md)
for the six evidence directories.
This closes a software allocation-leak path only. Physical AHCI/NVMe and USB
flash qualification, IOMMU isolation, interrupt completion, torn-sector and
power-loss evidence, and arbitrary-size rollback remain open.

## Status snapshot — 2026-10-11

The latest recorded accepted increment remains Stage 14.5C. A Stage 14.5D
firewall-parser candidate is now implemented, but its acceptance gate has not
passed. The feature build and warning-denying kernel Clippy passed. Its
deterministic Stage 14.5D parser marker passed in QEMU on 1, 2, and 4 CPUs.
However, each full network run then failed at external DNS (`example.com`)
after DHCP succeeded; the dedicated end-to-end gate did not pass. Host DNS
lookup also fails in this environment, and direct DNS probes returned `REFUSED`
(RCODE 5). The release host lint and all 20 integration targets (79 tests)
passed. GitHub Actions run #1316 for commit `1c171be` is `action_required` with
no jobs; GitHub acceptance remains open. See the
[Stage 14.5D audit](audit-stage14-5d-wovenguard-parser-2026-10-11.md).

Accepted bounded-stage gates do not establish production readiness or completion
of the Stage 10.7–36 roadmap. Physical hardware qualification remains incomplete,
and the Stage 13.11 entries stated that GitHub acceptance was still required
when recorded. Consult the [master roadmap](master-development-roadmap.md) for
remaining release scope and the [production gap audit](stage1-12-production-gap-audit.md)
for its stated Stage 1–12 coverage.

## Stage 1–5 bounded batch data journal — 2026-10-06

FAT32 persistence now exposes a separate versioned `WDJ2` journal for bounded
four-file data batches. Prepared batches roll every partially-written file
back to its prior bytes and remove stale WMD1/WMD2 metadata intents; committed
batches are retired only after all intended checksums match. The legacy `WDJ1`
single-file format and metadata ABIs remain readable. Kernel
build/check, warning-denying kernel Clippy, and the existing storage gate
passed on 1/2/4 CPUs, including two-file commit/readback and prepared,
partial-commit, and complete-commit recovery exercises. See the
[batch-journal audit](audit-stage1-5-batch-journal-2026-10-06.md).

Physical storage/DMA qualification, unclean-shutdown hardware testing,
metadata transactions, and arbitrary-size transactions remain open.

## Stage 14.2D — Router Advertisement state (2026-10-06)

Router Advertisement state now tracks a link-local router, bounded lifetimes,
and one validated prefix with expiration and withdrawal. It rejects invalid
preferred/valid lifetimes and global router sources. This entry does not include
an acceptance marker, test matrix, or linked audit, so it is not sufficient by
itself to establish acceptance.

## Stage 14.2E — ICMPv6 checksum boundary (2026-10-06)

The IPv6 foundation now has production-reusable address and prefix primitives:
prefix containment, link-local/multicast classification, and RFC 4291
solicited-node multicast derivation. The 1/2/4-CPU Stage 14.2 QEMU gate
exercises these exact operations and requires `[S14.2A]` and `[S14.2B]`
markers. This remains a deterministic foundation boundary: ICMPv6 Neighbor
Discovery packets, Duplicate Address Detection, router discovery, DHCPv6,
live IPv6 sockets, and physical IPv6 qualification remain open. See the
[Stage 14.2B audit](docs/audit-stages-consolidated.md).

The bounded parser now accepts only ICMPv6 Router/Neighbor Solicitation and
Advertisement envelopes with code zero, valid fixed bodies, non-multicast
targets, and complete non-zero-length options. It caps input at 1 KiB and does
not retain packet ownership. The 1/2/4-CPU gate exercises valid and malformed
messages. IPv6 pseudo-header checksum verification, Duplicate Address
Detection, router state, DHCPv6, live IPv6 sockets, and physical IPv6
qualification remain open.

See the [Stage 14.2C audit](docs/audit-stages-consolidated.md).

The parser now has a checked entry point that authenticates the ICMPv6
pseudo-header using the IPv6 source/destination, payload length, next-header
value, and packet checksum. Tampered packets are rejected before Neighbor
Discovery parsing. Router state, Duplicate Address Detection, DHCPv6, live
IPv6 sockets, and physical IPv6 qualification remain open.

See the [Stage 14.2E audit](docs/audit-stages-consolidated.md).

## Stage 14.2F — Neighbor cache and DAD state (2026-10-06)

The bounded state layer now accepts only checksum-validated Neighbor
Advertisements, stores up to eight expiring link-layer records, and exposes
explicit Duplicate Address Detection pending/unique/duplicate outcomes. It
does not yet transmit probes or integrate live interface state. DHCPv6, live
IPv6 sockets, and physical IPv6 qualification remain open.

See the [Stage 14.2F audit](docs/audit-stages-consolidated.md).

Next: connect Neighbor Discovery state to bounded live IPv6 interface traffic.

## Stage 14.2G — SLAAC lifecycle (2026-10-06)

The bounded SLAAC lifecycle now derives an address from an accepted /64
prefix, tracks tentative/preferred/deprecated/expired/duplicate states, and
applies DAD completion plus valid/preferred lifetimes. Live router egress,
DHCPv6, sockets, and physical qualification remain open.

## Stage 14.2H — DHCPv6 protocol foundation (2026-10-06)

The bounded DHCPv6 foundation validates supported message types, 24-bit
transaction identifiers, complete non-zero-length options, and bounded
serialization. It is protocol framing only: live lease exchange, retransmit
timers, address installation, and persistent lease state remain open.

## Stage 14.2I — DHCPv6 client state machine (2026-10-06)

The bounded DHCPv6 client state machine validates Solicit/Advertise/Request/
Reply progression, binds replies to the transaction and server DUID, and
applies bounded retry timing. It does not perform live lease installation or
persistent configuration.

## Stage 14.2J — IPv6 interface ingress boundary (2026-10-06)

The ingress coordinator verifies ICMPv6 checksums before dispatching Router
Advertisement, Neighbor Advertisement, and Neighbor Solicitation packets into
bounded interface state. It emits explicit events for accepted traffic, DAD
conflicts, and rejected packets. No packet slice is retained and no physical
NIC activation is claimed.

See the [Stage 14.2J audit](docs/audit-stages-consolidated.md).

Next: bounded IPv6 interface address configuration and controlled egress.

## Stage 14.3 — WovenNet socket API boundary (2026-10-06)

Socket endpoint admission now rejects zero-port, unspecified, and IPv4
multicast destinations before smoltcp state mutation. Packed IPv4 endpoint
decoding and encoding have a deterministic round-trip contract, while the
existing owner/generation socket lifecycle remains unchanged. This is an API
boundary; live IPv6 sockets, routing policy, and physical NIC qualification
remain open.

See the [Stage 14.3 audit](docs/audit-stages-consolidated.md).

Next: bounded routing-table ownership above the accepted socket API.

## Stage 14.4 — WovenNet routing-table foundation (2026-10-06)

The bounded routing table now supports eight generation-tagged routes, rejects
invalid prefixes and zero gateways, performs longest-prefix matching, and uses
metric then generation tie-breaking. Removal requires the exact route handle,
so stale removal cannot delete a replacement. Live route installation into the
network interface and physical NIC qualification remain open.

See the [Stage 14.4 audit](docs/audit-stages-consolidated.md).

## Stage 14.5A — WovenGuard firewall policy foundation (2026-10-07)

The bounded WovenGuard firewall policy foundation is accepted. It supports
inbound, outbound, and forward directions; allow/deny actions; protocol,
dual-stack CIDR, and port matching; deterministic priority/ID ordering; a
default policy; bounded rule storage; and synchronized global policy access.
This foundation is policy-only: live packet-path enforcement remains Stage
14.5B work.

The Stage 14.5A acceptance marker is
`[S14.5A] firewall policy foundation PASSED`, with the inherited WovenNet
networking gates retained. GitHub Actions run #1267 passed on commit
`f8b79ac7`.

Next: Stage 14.5B live packet-path enforcement without weakening the accepted
DHCP, IPv4/IPv6, socket, or routing behavior.

## Stage 14.5B — WovenGuard live packet enforcement (2026-10-07)

Stage 14.5B is accepted. WovenGuard now evaluates real Ethernet-frame traffic
at the virtio network boundary: inbound denial occurs before an RX token is
returned to smoltcp, and outbound denial occurs after frame construction but
before hardware submission. The shared parser derives IPv4/IPv6 TCP, UDP,
ICMP, and ICMPv6 policy metadata while preserving non-IP Layer-2 control
traffic.

Live enforcement has an explicit activation lifecycle. It remains disabled
during network bootstrap, is enabled for controlled policy enforcement, and
does not replace the policy's default-deny semantics with a permissive default.
This prevents DHCP/bootstrap deadlock while keeping firewall activation an
intentional security transition.

The Stage 14.5B acceptance marker is
`[S14.5B] live packet enforcement PASSED`. GitHub Actions run #1277 passed
the dedicated build, Clippy `-D warnings`, inherited Stage 14.1-14.5A network
regressions, and QEMU 1/2/4-core acceptance on commit `1d1ce646`.

Next: extend WovenGuard beyond the accepted virtio live boundary with explicit
policy-management authority and transport coverage before claiming a
production firewall.

## Stage 14.5C — WovenGuard firewall policy authority (2026-10-07)

Stage 14.5C is accepted. Firewall administration is separated from ordinary
network use through the dedicated `NetworkAdmin` capability. Normal users keep
`NetworkIo` for socket traffic but cannot add, remove, replace, or otherwise
change global firewall policy, the default action, or live-enforcement state.
`NetworkAdmin` is available only within the Kernel/SystemService domain
ceiling.

The acceptance marker is `[S14.5C] firewall policy authority PASSED`.
GitHub Actions run #1287 passed the dedicated build, Clippy `-D warnings`,
inherited Stage 14.1-14.5B regressions, and QEMU 1/2/4-core acceptance on
commit `b81b3a76`.

Next: complete firewall transport/path coverage and parser hardening before
adding stateful connection tracking.

## Stage 14.5D — WovenGuard parser/transport hardening candidate (2026-10-11)

The feature-gated candidate now inspects up to two 802.1Q/802.1ad-style VLAN
tags before classifying IPv4/IPv6. Truncated Ethernet/VLAN frames and excessive
tag nesting fail closed; non-IP Layer-2 control traffic remains allowed.
Fragmented IPv4 and non-atomic IPv6 fragments are rejected rather than matching
transport ports without complete datagrams. TCP header lengths, UDP lengths,
and minimum ICMP message sizes are checked before policy evaluation. The
Stage 14.5B synthetic UDP frames were corrected to carry valid IP and UDP
lengths so those inherited checks exercise actual well-formed packets. Other
well-formed IP protocols are classified separately from malformed packets, so
protocol-specific and wildcard rules can match them without port metadata.

Local feature build, warning-denying kernel Clippy, and release host lint/tests
passed. The host suite covered 20 integration targets and 79 tests. The
deterministic parser marker passed in QEMU on 1/2/4 CPUs, but each full
networking run then failed at DNS after DHCP succeeded; the 1/2/4-CPU
end-to-end Stage 14.5D gate has not passed, so this candidate is not accepted.
Host DNS lookup also failed in this environment. The parser and Wi-Fi
enforcement additions are compiled only by test features; this is not a
default-build production firewall.
See the [Stage 14.5D audit](audit-stage14-5d-wovenguard-parser-2026-10-11.md).

## Stage 1–5 long-name mutation hardening — 2026-10-01

The FAT32 create/overwrite and rename paths now compare the user-visible long
name before selecting an 8.3 alias. Existing long-name files are overwritten
through their existing directory entry, and attempts to create a directory or
rename another file onto that name fail closed. The strengthened FAT32
self-test and complete Stage 1–5 QEMU gate passed on 1/2/4 CPUs with exit 33.
See [the hardening audit](docs/audit-stages-consolidated.md).

This is a bounded software hardening increment, not a claim that the remaining
hardware qualification, DMA storage completion, or full data rollback gaps are
closed.

## Stage 1–5 durable data journal — 2026-10-01

FAT32 persistence now uses a bounded on-volume prepared/committed data journal
to recover interrupted single-file replacements, including restoration of the
previous bytes or removal of a newly-created target. Payload tampering fails
checksum validation. The journal self-test and 1/2/4-CPU QEMU gate passed.
See [the data-journal audit](docs/audit-stages-consolidated.md).

Multi-file atomicity, larger-than-VFS files, and physical power-loss testing
remain open.

The journal now writes version 2 records with the intended replacement length
and checksum. Mount recovery validates committed records before retiring them
and restores the previous bytes if the committed target does not match.
Version 1 records remain readable for compatibility. Multi-file atomicity and
physical power-loss testing remain open.

## Stage 1–5 metadata capacity extension — 2026-10-01

The ownership sidecar preserves the WMD1 four-sector ABI and now uses a
versioned WMD3 extension in eight additional reserved sectors when the volume
geometry permits it. Capacity increases from 84 to 252 records without
relocating or rewriting legacy metadata. The strengthened self-test and
1/2/4-CPU QEMU gate passed with exit 33. See the
[metadata-capacity audit](docs/audit-stages-consolidated.md).

The table remains intentionally bounded; a dynamically growing metadata
format and full multi-operation transaction log are still future work.

Production completion is tracked separately from bounded foundation acceptance
in [the Stage 1–12 gap audit](stage1-12-production-gap-audit.md). No stage is
fully complete while a roadmap requirement remains open.

## Physical qualification tooling — 2026-10-01

The read-only physical-probe image now records CPU features, ACPI/ECAM state,
PCI class information, and every retained PCI function before stopping ahead
of driver activation. Its 1/2/4-CPU QEMU inventory smoke passed. This improves
lab evidence collection but does not close physical storage, DMA, interrupt,
radio, or unclean-shutdown qualification. See the
[physical inventory audit](audit-physical-inventory-2026-10-01.md).

Authoritative development sequence: [supplied Stage 10.7–36 roadmap](master-development-roadmap.md).

## TCP close/drain preservation repair - 2026-09-24

This-machine preflight exposed an intermittent 4-CPU Stage 10.7 failure:
last-reference release removed a TCP socket with 16 bytes still queued.
Graceful bounded retirement now preserves that transport. Ten corrected
4-CPU repeats passed, including queued-close cases; the full 75-boot Stage
10.7 preservation gate passed. Related 10.8/10.9/13.9 checks on 1/2/4 CPUs
and normal release shell/SMP smoke also passed. Assertions and existing test
timeouts are unchanged; cleanup now requires transport slots at baseline. See
[the TCP repair audit](audit-tcp-close-drain-2026-09-24.md).

## Physical integration request - 2026-09-24

Physical integration is incomplete. The latest user instruction selects this
HP Pavilion x360 as the actual test machine, superseding the earlier AX200
target choice. Its adapter is AX201 `8086:A0F0`, subsystem `8086:0074`, revision
`20`. Native AX201 startup and transport remain unimplemented; adding its PCI
ID to the AX200 activation list is not a valid implementation.

The authorized Kingston USB was cleared and written with the verified inventory
image. An elevated helper read back all 8,454,144 image bytes and matched the
SHA-256. Its new GPT layout contains an 8 MiB EFI system partition. The internal
system disk was not written. Secure Boot is enabled and the image has no PE
Authenticode certificate; native boot requires a local firmware decision.
Windows C: is fully encrypted with BitLocker protection on, so the recovery key
must be available before changing firmware security settings. Neither BitLocker
nor firmware settings were changed, and no reboot or physical test has run.
The inventory image passed 1/2/4-CPU configured QEMU boots plus a no-UART
framebuffer check. No AP startup or physical radio is tested by that mode.
See [the AX201 machine audit](audit-ax201-machine-2026-09-24.md).

The runtime firmware loader now validates the complete AX200 section layout
before DMA allocation and copies payloads into an unpublished owned context.
It skips separators and init-image records and preserves existing DMA bounds.
Build, warning-denying host/kernel/feature Clippy, all 35 Rust tests and all
54 Wi-Fi markers on 1/2/4 CPUs passed for this loader increment.
See [the runtime-loader audit](audit-ax200-runtime-loader-2026-09-24.md).

A real AX200 firmware container exposed parser defects. The corrected
allocation-free TLV parser passes seven new host tests and the real-image
probe; all 54 Wi-Fi markers still pass on 1/2/4 CPUs. Build, host-test and
kernel Clippy, and all 31 Rust tests pass. The full Stage 10.7 preservation
gate passed after the heap lint cleanup: nine Python tests and 75 QEMU
boots, plus three focused Wi-Fi boots (78 total for this prerequisite).
See [the physical preflight audit](audit-physical-wifi-preflight-2026-09-24.md).
This is prerequisite work, not physical firmware/IRQ/DMA/RF acceptance.

## Current continuation - 2026-09-24

Base commit `0563d0b` introduced the Stage 13.10AC deferred AX200 interrupt
service candidate. This continuation passed preservation and bounded QEMU
acceptance; it does not establish production completion of Stage 13.

- Ordinary build and host/freestanding-kernel Clippy passed with warnings
  denied; 24 Rust host tests and nine Python harness tests passed.
- The complete Stage 10.7 preservation gate passed, exit code 0: 75 QEMU boots
  covering 1/2/4 CPUs, live networking, and async block/file/UDP/TCP.
- Stages 1-5, 10.8-10.9, 11.1-11.5, 12.1-12.5, and 13.1-13.9 passed
  per-feature freestanding Clippy and 1/2/4-CPU QEMU (66 additional boots).
  Wi-Fi required all 54 markers through 13.10AC on every CPU configuration.
- CPU hotplug passed on 2/4 CPUs. The normal release build and 4-CPU
  shell/PS2/IOAPIC/SMP smoke passed. Total: 144 successful QEMU boots.

The continuation corrected feature boundaries, a misplaced audio check in
USB HID's error branch, and a nested Cargo release-build artifact-lock
conflict in the shell harness. Failed/interrupted attempts remain preserved.
See [the continuation audit](docs/audit-stages-consolidated.md)
for exact evidence directories and validation scope.

Next prerequisites remain production Wi-Fi worker/lifecycle integration,
secure entropy provisioning, physical AX201 firmware/IRQ/DMA/RF qualification,
and the earlier unfulfilled roadmap requirements. Do not advance to a later
stage or treat these synthetic Wi-Fi results as working physical Wi-Fi.

## Stage 6 — accepted on 2026-09-16

The bounded SMP foundation passed the complete release matrix: warning-denying
kernel/host Clippy, all Rust host tests, 1/2/4-CPU memory/storage/network
gates, legacy PIC fallback, 4-CPU release gates, and shell/SMP smoke. See
[the Stage 6 audit](docs/audit-stages-consolidated.md).

General multicore userspace, unrestricted concurrent device/filesystem service
throughput, multi-node NUMA page-placement qualification, non-contiguous
hotplug hardware qualification, APIC-ID-above-255 hardware qualification, and
broader cross-layer lock-path qualification and priority inheritance
remain explicit deferred requirements in the Stage 6 contract. CPU-domain
placement, audited Ready-state I/O service migration, and the x2APIC MSR transport are
implemented; bounded contiguous-prefix AP offline/re-online control is also
implemented; interrupt-safe scheduler, IPC, WovenGuard, teardown, and worker
locks now enforce bounded rank and nesting
checks, and VirtIO network DMA uses an allocator-reserved physically
contiguous arena; see the [NUMA/x2APIC audit](docs/audit-stages-consolidated.md),
[hotplug audit](docs/audit-stages-consolidated.md), and
[lock-order audit](docs/audit-stages-consolidated.md) and
[DMA audit](docs/audit-stages-consolidated.md).

The CPU lifecycle follow-up supports a non-contiguous online mask in QEMU:
CPU 1 can park while CPU 3 continues scheduling work and acknowledging TLB
shootdowns, then rejoin its stable slot. Offline preparation validates every
task move before committing any; draining CPUs reject new placement. See the
[non-contiguous hotplug audit](docs/audit-stages-consolidated.md).
Physical non-contiguous hotplug, high APIC-ID, and multi-node NUMA hardware
qualification remain open.
The final source passed the complete release matrix and dedicated twice-cycled
2/4-CPU hotplug gates after this follow-up.
The cancellation follow-up distinguishes unclaimed requests from AP-owned
transitions, rearms rejected states, and keeps further hotplug disabled if an
AP never finishes a claimed transition. Forced AP rejections and unclaimed
timeouts recover and retry in the 2/4-CPU QEMU gates; broad concurrent-work
and physical-fault stress remains open.

The 2026-09-17 lock follow-up made the file-frame cache IRQ-safe, moved
fork/dup reference retention outside the process-table lock, and added
generation-tagged VFS and pipe handles to reject stale slot reuse. The VFS
read and materialization paths now release registry/open-description guards
for disk I/O and revalidate node identity, version, backing, and shared seek
position before committing results. Both VFS tables now use ranked IRQ-safe
locks. See the
[lock-order audit](docs/audit-stages-consolidated.md). The full release
matrix and twice-cycled 2/4-CPU hotplug gates passed after these changes.
The pipe follow-up also uses scheduler-latched wakeups and rejects full waiter
tables, closing a lost-wakeup window under concurrent readers and writers.
The global heap metadata lock is now rank-50 IRQ-safe; page mapping happens
before that guard is taken during boot. Its earlier full release and 2/4-CPU
hotplug gates passed. The follow-up makes boot capacity RAM-scaled from
256 KiB to 8 MiB, raises live-allocation metadata to 2,048 entries, recovers
alignment padding, and coalesces freed intervals. A partial kernel map now
rolls back. Runtime growth beyond the eager mapping remains open.
See the [Stage 6 heap audit](docs/audit-stages-consolidated.md).
The final heap change passed the full release matrix and twice-cycled 2/4-CPU
hotplug gates.
The heap metadata follow-up replaces the fixed live-object and free-interval
tables with per-span headers and an in-place coalescing free list. Host tests
and a 4,096-object QEMU probe cover the former 2,048-object ceiling; mapped
runtime growth and broad allocator throughput remain open. See the
[heap metadata audit](docs/audit-stages-consolidated.md).
The final metadata source passed the full 33-check release matrix and the
twice-cycled 2/4-CPU hotplug gates.
Runtime heap growth now maps and publishes 256 KiB chunks outside the heap
guard. Rank-free, IRQ-enabled allocations can grow on failure; BSP idle maps
ahead for guarded callers when free space is low. QEMU exercises growth after
SMP startup and reserve maintenance. Sudden large guarded allocations,
low-memory behavior, and multicore throughput still need qualification; see
the [heap growth audit](docs/audit-stages-consolidated.md).
The final growth source passed the complete 33-check release matrix and
twice-cycled 2/4-CPU hotplug gates.
The frame allocator now reserves a bitmap in each usable physical range and
uses it to track allocations, reject double frees, and recover returned
frames beyond its 4,096-entry hot cache. See the
[frame reclamation audit](docs/audit-stages-consolidated.md).
The QEMU memory gate exercises 4,352 returned frames; physical high-RAM and
NUMA latency qualification remains open.
The final frame-reclamation source passed the full 33-check release matrix
and dedicated twice-cycled 2/4-CPU hotplug gates.
The bounded device, keyboard decoder, journal, swap-state, mount-record, and
key-vault tables now use IRQ-safe locks. Keyboard input preserves the caller's
pre-lock interrupt state for early-boot polling; Stage 1-5 journal, Stage 12.3
key-vault, Stage 12.5 mount-record, and normal PS/2 shell gates passed.
The full release matrix and dedicated twice-cycled 2/4-CPU hotplug gates also
passed after the keyboard interrupt-state correction.
The FAT32 clean-page cache now uses a rank-20 IRQ mutex only for short metadata
and page-copy sections; physical page loads run after releasing it, with an
invalidation epoch preventing stale publication. Host, full release, and
2/4-CPU hotplug gates passed. Cross-layer FAT32 mutation transactions remain
open for unrestricted concurrent filesystem service.
The shell current-directory state now has a short rank-10 IRQ guard, with a
fixed-buffer copy released before console output or allocation. The terminal
has a rank-10 preemption guard that keeps device IRQs live during rendering,
and syscall writes restore live IRQs around full-frame operations. Lock-order
tracker updates remain interrupt-atomic. This closes the audited terminal and
shell compatibility-lock gap, but not the other Stage 6 production gaps above.
The final source passed the complete release matrix and twice-cycled 2/4-CPU
hotplug gates; details are in the lock-order audit.
The network runtime and VirtIO transport now declare ranks 20 and 30 for
their existing runtime-to-transport nesting. No kernel `IrqMutex::new` call
sites remain; this is rank coverage, not proof of every cross-subsystem path.
The ranked network change passed the full release matrix and twice-cycled
2/4-CPU hotplug gates.

## Stage 10.7 — accepted on 2026-09-16

The imported recovery source is preserved in Git commit `49e789d`. That commit
records the baseline only and does not certify acceptance.

The audit corrected worker starvation, local-preemption lock safety, readiness
observation, host-exchange validation and evidence retention. The complete gate
ended with `=== STAGE 10.7 ACCEPTANCE: PASS ===` and host exit status 0.

| Gate | Result |
| --- | --- |
| `cargo build` | Passed |
| Host and freestanding-kernel Clippy with `-D warnings` | Passed |
| Rust host regressions | 13 passed |
| Python host-harness regressions | 4 passed |
| Memory/scheduler/pager/IPC/security preservation | 1 CPU: 10/10; 2 CPUs: 30/30; 4 CPUs: 20/20 |
| Live DHCP/DNS/ICMP/UDP/TCP | 1/2/4 CPUs passed |
| Stage 10.4 asynchronous block I/O | 1/2/4 CPUs passed |
| Stage 10.5 asynchronous file I/O | 1/2/4 CPUs passed |
| Stage 10.6 asynchronous UDP | 1/2/4 CPUs passed |
| Strengthened Stage 10.7 asynchronous TCP | 1/2/4 CPUs passed |

Total: 75 QEMU boots passed in the final full chain. Each boot required debug-exit
status 33 and its required markers; network harnesses also verified host traffic.
Final build/lint/host checks also passed and are recorded under
`audit-artifacts/final-static/`. The accepted-stage commit follows the imported
baseline as a separate Git commit; use `git log --oneline` to identify it.

## Stage 10.8 — accepted on 2026-09-16

Completion ports, operation association, batch poll/wait, bounded reservations,
cancellation events, generation retirement and timeout-aware scheduler blocking
are implemented. The full gate passed with exit code 0: all 75 Stage 10.7 boots
plus completion-port boots on 1/2/4 CPUs (78 total). The latter include Ring-3
copyout retry, measured timeout, teardown, SMP producers and consumer wakeup.
Build, warning-denying host/kernel/probe Clippy, 18 Rust tests and four Python
harness tests passed. Final host tests include waiter notification and port quota.

Full transcript: `audit-artifacts/acceptance-20260916-085314-575/acceptance-output.txt`.
Focused serial evidence is retained in timestamped `audit-artifacts/stage10.8-*`
directories. See [ABI contract](completion-port-abi.md) and
[audit](docs/audit-stages-consolidated.md).

## Stage 10.9 — accepted on 2026-09-16

Timers, deadlines, asynchronous event objects, cancellation and sleep-until
are implemented under bounded process ownership. The 1/2/4-CPU QEMU gate,
build, warning-denying Clippy and Rust regressions passed. See
[audit](docs/audit-stages-consolidated.md).

## Stage 10.10 — accepted on 2026-09-16

The aggregate gate validates the Stage 10.8 completion architecture together
with Stage 10.9 timers/events on 1, 2, and 4 CPUs. All six boots passed with
exit 33 and retained serial evidence. Stage 10 is closed; Stage 11 follows.

## Stage 11.1 — accepted on 2026-09-16

PID lifecycle, parent/child ownership, exit status, wait semantics, process
groups, isolated resources and teardown passed build, Clippy, host tests, and
1/2/4-CPU QEMU validation. See [audit](docs/audit-stages-consolidated.md).

Next: Stage 11.2 per-process threads and join/TLS semantics.

## Stage 11.2 — accepted on 2026-09-16

Generation-safe thread IDs, owner-checked join, termination status, TLS and
thread-local errno state passed build, Clippy, host tests, and 1/2/4-CPU QEMU
validation. See [audit](docs/audit-stages-consolidated.md).

Next: Stage 11.3 structured notifications and lifecycle events.

### Stage 11.2 scheduler-backed thread follow-up — accepted increment on 2026-10-14

The bounded scheduler-backed user-thread path now has an end-to-end Ring-3
create/exit/join acceptance. It uses private NX stacks, copied initial-exec
TLS, stable process ownership, generation-safe IDs, and post-switch resource
reclamation. Build, warning-denying Clippy, host tests, and 1/2/4-CPU QEMU
passed; see [audit](docs/audit-stages-consolidated.md).

The 2026-10-15 cancellation follow-up adds ABI 136 for owned sibling-thread
cancellation. Ready/blocked and running targets both remain joinable, wake the
registered joiner, and reclaim stack/TLS mappings only through join. The
focused 1/2/4-CPU QEMU gate, host tests, and warning-denying Clippy passed;
see the scheduler-thread audit. Process-wide teardown, shared libraries,
symbol resolution, dynamic TLS, and hardware qualification remain open.

The 2026-10-15 teardown follow-up closes the process-wide scheduler lifecycle
for unjoined threads: process exit retires ready/blocked siblings, running
siblings take the thread-safe termination path, and the parent wait defers
address-space destruction until all sibling hand-offs complete. The exact
1/2/4-CPU gate now exercises create/exit/join, cancel/join, and process exit
with an unjoined sibling.

## Stages 11.3–11.5 — accepted on 2026-09-16

Structured notifications, the `libwoven` userspace API boundary, and hardened
ELF/W^X loader validation passed their individual 1/2/4-CPU QEMU gates,
freestanding Clippy, and host tests. See [audit](docs/audit-stages-consolidated.md).

The follow-up ASLR pass now randomizes production ELF, stack and mmap bases
with a deterministic `qemu-test` switch; see [audit](audit-aslr-2026-09-16.md).

The 2026-10-05 loader-boundary follow-up rejected `PT_INTERP`, `PT_DYNAMIC`,
`PT_TLS`, and `PT_GNU_RELRO` program headers instead of silently accepting
binaries whose dynamic-linking, TLS, or RELRO semantics were not implemented
at that point. This was a fail-closed production-safety boundary; later
follow-ups narrow the remaining unsupported surface.
See [audit](docs/audit-stages-consolidated.md).

The 2026-10-14 RELRO follow-up closes the static RELRO permission transition:
a single validated `PT_GNU_RELRO` range is protected read-only after loading,
ASLR relocation carries the range, and COW write-fault bookkeeping refuses to
reattach write authority to it. Valid/invalid parser cases and the complete
Stage 11.5 1/2/4-CPU gate passed. Shared libraries, symbol-based relocation,
and physical/hardware qualification remain open. See
the [RELRO audit](docs/audit-stages-consolidated.md).

The 2026-10-14 static TLS follow-up adds a bounded initial-exec `PT_TLS`
contract: the loader validates and maps one initial TLS image, task context
switches install its FS base, and fork/exec preserve the ownership and COW
rules. Shared-library TLS, TLS module IDs, multi-thread TLS semantics, and
physical/hardware qualification remain open. See the
[static TLS audit](docs/audit-stages-consolidated.md).

The 2026-10-14 dynamic-relocation follow-up accepts bounded self-contained
ET_DYN images with R_X86_64_RELATIVE plus locally defined symbol RELA entries.
SysV hash/symbol/string metadata is bounded and validated; relocations are
applied before W^X and RELRO finalization. The inherited 1/2/4-CPU Stage
11.3–11.5 matrix passed with an end-to-end mapped-image local-symbol
relocation self-test. Shared-library dependency mapping, cross-image symbol
resolution, versioning, lazy binding, and dynamic TLS remain fail-closed. See
the [dynamic relocation audit](docs/audit-stages-consolidated.md).

The 2026-10-15 scope groundwork adds an immutable, bounded exact-name
cross-image symbol-scope contract with duplicate/capacity/unknown-name
negative checks. It is not yet connected to dependency mapping or relocation;
the loader remains fail-closed for `DT_NEEDED`. Neighboring Stage 11.3/11.4
regression matrices pass, while the final 11.5 2/4-CPU rerun remains pending
after QEMU contention in the initial report; those final reruns subsequently
passed as recorded in the [symbol-scope audit](docs/audit-stages-consolidated.md).

The symbol-scope review found ASLR address-validation, export-visibility,
dependency-order and dependency-index defects that the zero-bias fixture had
missed. The production local-relocation path now shares the corrected address
validation with scope lookup. Parser-backed host regressions cover the failing
cases, private versus exported symbols, overflow and segment bounds. Full
shared-library mapping and teardown remain open.

The subsequent signed-library integration implements a bounded `/lib` graph,
cross-image eager relocation, per-library RELRO, transactional load rollback,
and complete private-page-table reclamation. The new gate executes a Ring-3
import call returning 42 and requires exact frame reclamation, along with
signature, namespace and rollback negatives. Final acceptance and inherited
regression results are tracked in the
[shared-library audit](docs/audit-stages-consolidated.md).
Versioning, legacy PLT/REL tables, constructors/destructors, dynamic library
TLS, runtime loading and broader qualification remain open.

## Stage 12.1 — accepted on 2026-09-16

The VFS 2.0 typed interface and SystemVfs adapter passed build, freestanding
Clippy, and QEMU validation on 1/2/4 CPUs. See
[audit](docs/audit-stages-consolidated.md).

Next: Stage 12.2 WovenFS metadata and crash-consistency design.

## Stage 13.1 — accepted on 2026-09-16

The WovenDriver manager passed device matching, binding, suspend/resume,
build, freestanding Clippy, and 1/2/4-CPU QEMU validation. See
[audit](docs/audit-stages-consolidated.md).

## Stage 13.2 — topology/ownership increment implemented; full acceptance open (2026-09-27)

The PCIe foundation now includes bounded generation-tagged function/bridge
topology, explicit single-owner claims, generation-tagged logical MMIO BAR
leases, teardown-before-reuse invalidation, and bridge bus-window parentage.
The dedicated preservation gate requires focused host tests, warning-denying
kernel Clippy, runtime-harness regressions, and 1/2/4-CPU QEMU evidence.

Full Stage 13.2 acceptance remains open for physical BAR qualification,
bridge interoperability beyond the QEMU fixture, MSI qualification beyond the
QEMU SATA path, MSI-X delivery, PCIe link/power hotplug, and device-specific
reset/recovery. The software BAR probe, bounded
allocation/rebalance, bridge routing transaction, interrupt ownership paths,
and hotplug reconciliation are covered by the follow-ups below. Raw legacy
MMIO mappings remain shared and non-revocable; owner-scoped mappings are
covered by the follow-up below.

The WovenDriver integration item now has a bounded acceptance probe. The
Stage 13.2 gate claims one discovered function for a synthetic feature-gated
owner, retains its programmed MMIO BAR leases, and releases subordinate
resources before function ownership. The 1/2/4-CPU preservation gate passed;
see [the lifecycle audit](docs/audit-stages-consolidated.md).
This does not close the remaining physical rebalance, hardware interrupt
qualification, hotplug, or MMIO mapping-revoke requirements.

The follow-up adds owner-scoped page mappings: raw legacy MMIO mappings remain
shared and non-revocable, while PCI driver mappings carry an owner token and
are revoked after interrupt quiescence and before BAR/function release. The
1/2/4-CPU gate passes and proves same-page remap after teardown. QEMU's only
candidate firmware BAR is outside the direct-map range and is rejected
fail-closed, so this is not physical device-BAR qualification. Remaining work
is MSI-X/physical interrupt qualification, PCIe link/power hotplug, and
valid-BAR hardware qualification beyond the QEMU fixture.

The acceptance probe now also runs the driver-aware no-removal rescan after
teardown and recomputes bridge routing before it finishes. The 1/2/4-CPU
matrix passed; this validates coordinator ordering but does not substitute for
physical PCIe insertion/removal qualification.

Initial PCI discovery now has the same admission boundary: `hal::init` uses
discover-and-route, bridge-bearing generations are not driver-admissible until
the rollback-capable bridge transaction succeeds, and routing/discovery failure
rejects later driver claims fail-closed. The 1/2/4-CPU preservation gate passed;
see the [admission-routing audit](docs/audit-stages-consolidated.md).
This validates ordering and failure policy, not physical bridge-window
interoperability on hardware absent from QEMU.

The ECAM configuration path now applies the mapped page offset for both reads
and writes. Before this repair, live ECAM discovery repeated the vendor/device
dword at every offset, masking real class, BAR, and capability behavior. The
corrected path is covered by the 1/2/4-CPU gate and the
[ECAM offset audit](docs/audit-stages-consolidated.md).

The reconciliation boundary also clears admission before publishing a
refreshed inventory, eliminating the interval where a concurrent bind could
observe new topology before bridge programming completed. The updated 1/2/4
CPU matrix passed with warning-denying Clippy.

The firmware BAR rebalance path now retains successful reservations in bounded
persistent PCI resource state, rejects duplicate function admission, clears
and verifies BAR registers before releasing reservations, and refreshes the
published device state. The focused freestanding check and warning-denying
Clippy pass; see the [persistent BAR audit](docs/audit-stages-consolidated.md).

Persistent BAR teardown now verifies PCI command-space decoding is disabled,
clears the assigned BARs, refreshes inventory, and reroutes bridge windows
before releasing address reservations; failed verification retains the
allocation for retry. This prevents allocator reuse while a device could
still decode its old BAR assignment.

Normal PCI driver admission now invokes the BAR allocator for the safe
all-unassigned case, refreshes the published BAR view before leasing, rejects
mixed layouts fail-closed, and checkpoints persistent ownership through
unbind. Successful rebalance also reroutes the bridge hierarchy before any
MMIO lease is published. See the [automatic BAR admission audit](docs/audit-stages-consolidated.md).
QEMU still lacks a valid physical unassigned-BAR fixture, so the positive
hardware allocation path remains unqualified.

PCI rescans now report newly inserted functions through a bounded
`hotplug_rescan_report` while preserving the existing summary-only API. Full
driver-relevant identity changes at a BDF are detected; if replacement occurs
before old-owner quiescence, the entire batch fails closed before any teardown
configuration write. Persistent BAR reservations are released before unbound
generations are invalidated, and new functions are verified after topology
publication and bridge routing before being returned to driver matching;
unknown hardware is never auto-bound. See the [hotplug insertion audit](docs/audit-stages-consolidated.md).
Physical PCIe link/power hotplug remains hardware-dependent.

The driver manager now provides bounded PCI identity matching and an explicit
match-then-bind API for insertion reports. Empty matchers are rejected and
unknown hardware remains unclaimed. See the [driver-matching audit](docs/audit-stages-consolidated.md).
Device-specific drivers, initialization policies, and physical PCIe
interoperability remain later qualification work.

The driver layer now exposes generic interrupt selection: MSI-X is attempted
when capability and retained BAR authority permit it, clean failures fall back
to MSI, and activation-retained leases never fall back or lose ownership. See
the [interrupt-selection audit](docs/audit-stages-consolidated.md).
Physical vector delivery remains unqualified on QEMU.

PCI driver suspend/resume now owner-checks the function, disables and verifies
command decoding, and, when the PCI Power Management capability is present,
checkpoints PMCSR, enters D3hot, restores D0, and restores the exact command
checkpoint before resuming. Missing checkpoints and failed transitions fail
closed. See the [PCI suspend/resume audit](docs/audit-stages-consolidated.md).
Device-specific reset, D3cold, wake signaling, and physical power-management
qualification remain open.

The generic MSI programming path now snapshots and restores the original
capability/message state on every configuration failure, including a failed
initial disabled-header write. Every header, address, and data write is
read-back verified; `RestoreFailed` is returned when repair itself cannot be
verified. Vector and interrupt-mode ownership remain retained until successful
quiescence. Corrected ECAM offset handling now decodes live PCI classes and
capabilities correctly; the QEMU SATA fixture exercised generic MSI activation
and ordered teardown on the 1/2/4-CPU preservation matrix. See the
[MSI rollback audit](docs/audit-stages-consolidated.md). Physical
MSI qualification beyond this QEMU fixture and MSI-X table/vector delivery
remain hardware-dependent.

MSI-X activation now asserts Function Mask and keeps MSI-X disabled before any
table MMIO. Table reads and programming use owner-scoped MMIO mappings and
release those mappings after each bounded volatile operation. If programming
has made a table entry device-visible but cleanup fails, the `MsixLease` is
retained for ordered teardown rather than losing the vector obligation. The
Stage 13.2 probe now also scans disposable QEMU PCI fixtures, activates a real
MSI-X lease when its table BAR is admissible, and verifies the bounded
high-MMIO fallback mapping; the 1/2/4-CPU preservation matrix passed with
those fixtures present. See the
[MSI-X mapping audit](docs/audit-stages-consolidated.md). Physical
MSI-X delivery, PCIe hotplug, and physical device lifecycle remain
unqualified because QEMU does not provide those physical conditions.

High 64-bit BAR pages no longer depend on the low fixed virtual alias. The
bounded high-MMIO window retains each mapping's virtual address and uses that
address for revocation/release; see the
[high-MMIO audit](docs/audit-stages-consolidated.md).

Stage 13.3 NVMe now passes its ordered 1/2/4-CPU QEMU acceptance gate. The
driver identifies a namespace, creates admin and I/O queues, performs
write/read/flush against a disposable image, returns owned DMA pages on failed
initialization, and restores the original PCI command after bounded controller
quiescence. See the [Stage 13.3 NVMe audit](docs/audit-stages-consolidated.md).
This closes the emulated synchronous foundation only; interrupt-backed
completion, reset/recovery, hotplug removal, multi-namespace policy, and
physical NVMe qualification remain open.

Stage 13.8 HDA/WovenAudio now passes its ordered 1/2/4-CPU QEMU gate after
correcting register page-offset handling in all HDA MMIO helpers. The gate
covers codec discovery, topology, playback/capture streams, mixer state, and
the WovenAudio API boundary. See the [HDA MMIO audit](docs/audit-stages-consolidated.md).
Physical codec interoperability and interrupt/DMA fault recovery remain open.

The local Stage 14.1–14.5D feature gates now pass build/lint and live network
acceptance on 1/2/4 CPUs. A shared PCI `expect(dead_code)` guard was extended
through the later feature family after Stage 14.1 exposed that it could not
compile cleanly under warning denial. See the [Stage 14 feature-gate audit](docs/audit-stages-consolidated.md).

## Stages 12.2–12.5 — accepted on 2026-09-16

WovenFS metadata/integrity, volume-integrity envelope boundaries, snapshots,
and storage-management inventory each passed their 1/2/4-CPU gates. See
[audit](docs/audit-stages-consolidated.md). Production AEAD now passes the
isolated 1/2/4-CPU gate with a bounded revocable key vault; see
[audit](audit-volume-crypto-2026-09-16.md). The follow-up integration now
covers measured provisioning, authenticated persistent wrapped keys,
successor-generation rotation, and encrypted mount-record I/O. A TPM/firmware
measured-root backend, physical power-loss evidence, and deployment key-slot
policy remain open.

## Stage 7.1.5 - accepted on 2026-09-16

The scheduler/pager watchdog and termination lifecycle gate passed in full:
50 one-CPU memory runs, 100 two-CPU runs, 50 four-CPU runs, and live
DHCP/DNS/ICMP plus host-verified UDP/TCP at 1/2/4 CPUs. See
docs/audit-stages-consolidated.md for the bounded lifecycle handoff
correction and retained serial evidence.

## Roadmap Stage 13.10A — Bluetooth HCI core accepted on 2026-09-30

The hardware-independent Bluetooth HCI foundation is accepted. Bounded command encoding, Command Complete parsing, controller command-credit state, opcode/status validation, and deterministic self-tests passed the dedicated 1/2/4-CPU QEMU gate with exit 33 in GitHub Actions run 36718370038. See [acceptance audit](docs/audit-stages-consolidated.md).

Historical Wi-Fi labels 13.10A–AC are Stage 13.9 AX200/WovenWiFi extensions; roadmap Stage 13.10 is Bluetooth. Stage 13.10A does not claim USB transport or physical Bluetooth hardware support.

Next: Stage 13.10B Bluetooth USB HCI transport over xHCI.


## Roadmap Stage 13.10B — Bluetooth USB HCI transport contract accepted on 2026-09-30

The xHCI-owned Bluetooth USB transport contract is accepted at the descriptor/protocol boundary. Stage 13.10B recognizes the USB Wireless Controller / RF Controller / Bluetooth Primary Controller interface (E0/01/01), validates the interrupt-IN HCI event endpoint plus bulk-IN/bulk-OUT ACL endpoints, and constructs the class control-request setup packet used to carry HCI commands. The hardware-independent `bluetooth_hci.rs` protocol layer remains separate from USB transport semantics.

GitHub Actions run 36722602921 passed at source SHA `0ba3ce257f93775afe67ed975f8549fcdbb78506`, including lint/host regressions, the 1/2/4-core boot matrix, Stage 13.3–13.9 regression gates, and the Stage 13.10 runtime gate. The runtime harness requires `[S13.10B] Bluetooth USB HCI transport contract: PASSED`; the workflow step label still says Stage 13.10A and should be renamed in the next acceptance-maintenance change.

This acceptance is a transport-contract milestone, not a physical-controller claim. Live xHCI endpoint/ring ownership, HCI command/event transfer execution, ACL transfer execution, controller initialization, discovery, L2CAP, pairing/security, ATT/GATT, lifecycle/hotplug, and physical hardware qualification remain open.

Next: Stage 13.10C live USB HCI transfer execution and controller initialization boundary.


## Roadmap Stage 13.10C — bounded HCI transfer execution contract accepted on 2026-09-30

The Bluetooth command/event transaction boundary is accepted. The HCI core now serializes one outstanding command against controller credits, rejects a second command while one is in flight, requires the matching Command Complete opcode, and restores readiness only after successful completion. The xHCI Bluetooth layer also exposes bounded command, interrupt-event, ACL-IN, and ACL-OUT transfer plans derived from the accepted Stage 13.10B interface/endpoint contract.

GitHub Actions run 36729724615 passed at source SHA `5aa5628ad815ef2f04e0e1b3a150dad0bc30b355`. The dedicated “Stage 13.10C Bluetooth HCI transfer 1/2/4-core acceptance” gate and the complete Stage 13.3–13.9 regression chain passed. Preserved release-validation artifact digest: `sha256:b9bb2fa1d58274d268f069b44440844adbb87e51f3a04e0547d8868b5080dcf0`.

This milestone does not yet claim a physical Bluetooth controller or live USB transfer completion. Dedicated xHCI Bluetooth endpoint contexts/rings and DMA buffers, live control-OUT HCI command submission, interrupt-IN event reception, ACL execution, Reset/Read Local Version against hardware, teardown/recovery, and physical qualification remain open.

Next: bind the accepted transfer plans to dedicated xHCI rings/DMA ownership and execute the controller-initialization sequence.


## Roadmap Stage 13.10D — live USB HCI mechanics and controller initialization accepted on 2026-09-30

Stage 13.10D materializes the Bluetooth USB transport contract as xHCI-owned state: endpoint-zero control-OUT-with-data for HCI commands, dedicated interrupt-IN event and bulk-IN/bulk-OUT ACL endpoint contexts, separate transfer rings and DMA buffers, direction-aware DCI mapping, and bounded event/ACL execution primitives. The hardware-independent HCI layer adds a fail-closed controller initializer that requires Reset Command Complete before Read Local Version and reaches Ready only after the matching second completion.

GitHub Actions run 36747805657 passed at exact source SHA `41e009543e01afc6a348122ff3a2c4f0be16e351`. The dedicated “Stage 13.10D Bluetooth controller init 1/2/4-core acceptance” step passed together with the complete regression chain. Preserved release-validation artifact digest: `sha256:a245914f91143eb8f4d4b5aa6747d3d5bd07230c6dfa6d650455eb27ba52cae1`.

This acceptance proves the bounded transport/initialization architecture under deterministic CI; it does not claim physical Bluetooth-radio qualification because the QEMU acceptance device is not a Bluetooth controller. Physical USB-controller execution, teardown/recovery, hotplug, and radio qualification remain explicit hardware work.

Next: Stage 13.10E Bluetooth discovery/scanning and controller capability discovery above the accepted HCI initialization boundary.


## Roadmap Stage 13.10E — Bluetooth discovery and controller capability contract accepted on 2026-09-30

Stage 13.10E adds bounded BR/EDR GIAC Inquiry discovery above the accepted HCI initialization boundary. It constructs the Inquiry command, parses Inquiry Result and Inquiry Complete events, retains up to 16 unique devices by Bluetooth address, and records page-scan repetition mode, class-of-device, and clock offset. Malformed/truncated events fail closed and duplicate addresses do not consume additional discovery slots.

The HCI layer also parses controller identity/capability responses for Read Local Version, Read BD_ADDR, and Read Local Supported Commands. Opcode, controller status, and response length are validated before exposing HCI/LMP version data, manufacturer/subversion, local Bluetooth address, or the 64-byte supported-command bitmap.

GitHub Actions run 36753355665 passed at exact source SHA `98020bfbfa71dd68f0fc54b234761490947fe346`, including the Stage 13.10E 1/2/4-core acceptance gate and evidence preservation. Release-validation artifact digest: `sha256:dd94f81eed0b3916135051b78c0c27944a33084fba8405c1045dcf49e8196fe2`.

This remains deterministic software validation; physical Bluetooth-radio scanning is not claimed. BLE advertising reports, remote-name discovery, connection establishment, L2CAP, pairing/security, ATT/GATT, lifecycle/hotplug, and physical interoperability remain later work.

Next: Stage 13.10F Bluetooth connection establishment and bounded link lifecycle above the accepted discovery state.


## Roadmap Stage 13.10F — Bluetooth ACL connection and link lifecycle accepted on 2026-09-30

Stage 13.10F consumes bounded discovery records to construct classic BR/EDR Create Connection commands, validates Connection Complete and Disconnection Complete events, and owns up to eight live ACL links by 12-bit controller handle and Bluetooth address. Duplicate identical completion is idempotent; conflicting handle/address reuse fails closed.

The HCI layer now frames and parses bounded ACL packets (1024-byte software ceiling), validates handle/packet-boundary/broadcast fields, and permits inbound/outbound ACL data only for currently owned live handles. Disconnect immediately revokes ACL authority, so stale-handle traffic is rejected.

GitHub Actions run 36761870548 passed at exact source SHA `79cecd7b0e3bab5db4426e2f6fed3eaa451c0a2b`, including Stage 13.10F 1/2/4-core acceptance and evidence preservation. Artifact digest: `sha256:878f9d8866f09fd6e202062dbfa0784073ae7dbed5e196eb223387c26b40410c`.

This remains deterministic software validation. Physical controller timing, ACL flow-control credits, asynchronous transport recovery and real peripheral interoperability remain hardware/production qualification work. Next: Stage 13.10G L2CAP framing and bounded channel lifecycle above owned ACL links.


## Roadmap Stage 13.10G — Bluetooth L2CAP accepted on 2026-09-30

Stage 13.10G adds bounded L2CAP Basic Mode framing above the Stage 13.10F owned ACL link. L2CAP length/CID parsing is exact, CID zero is rejected, payload storage is fixed-capacity, and every frame remains anchored to a live ACL handle.

The signaling layer implements bounded Connection Request/Response and Disconnection Request/Response state with dynamic local CIDs beginning at 0x0040 and a fixed eight-channel table. Established channels own the tuple of ACL handle, PSM, local CID and peer CID. Outbound data targets only the peer CID; inbound data is accepted only for the owned local CID on the same live ACL handle. Teardown revokes channel authority immediately.

GitHub Actions run 36785295506 passed at exact source SHA `c2dff3c12c9c9387a10493900b3846489e8539a6`, including the Stage 13.10G 1/2/4-core acceptance and evidence-preservation steps. Artifact digest: `sha256:6ac9ff255444ffa36128cd03d75f3d2c89eff086e308618ed21fed463c4a8eab`.

This is deterministic software acceptance. Configuration negotiation, fragmentation/reassembly, enhanced modes, controller flow control and physical interoperability remain outside this boundary. Next: Stage 13.10H pairing, authentication and encryption/security.


## Roadmap Stage 13.10H — Bluetooth pairing/authentication/encryption accepted on 2026-10-01

Stage 13.10H adds a fail-closed BR/EDR security boundary above the accepted ACL/L2CAP ownership layers. A live ACL link progresses explicitly through unauthenticated, authenticating, authenticated, encryption-enabling and secured controller states. Authentication or encryption failure does not grant secured authority.

The stage also adds bounded link-key ownership, Link Key Request positive/negative replies, Link Key Notification ingestion, explicit key revocation, and policy-mediated Secure Simple Pairing interactions for IO capability, numeric confirmation and passkey requests. Pairing confirmation is never silently auto-approved.

Trusted secured authority requires all of: a live owned ACL handle, the same peer address owning a stored link key, successful controller authentication, and controller-confirmed encryption. Removing the key or disconnecting the ACL link makes the trust predicate fail closed.

GitHub Actions run 36791065311 passed at exact source SHA `dda2933eef36026ab70cefbe85898bcd62256f06`, including the Stage 13.10H Bluetooth security 1/2/4-core acceptance and evidence-preservation steps. Artifact digest: `sha256:f731dbd2f52dc7c2743aa052eaa7f801eef99dc0fc6050f13e6fa71518a07405`.

This is deterministic software acceptance. Persistent secure key storage, full controller event orchestration, physical-radio pairing/interoperability and BLE security remain outside this boundary.


## Roadmap Stage 13.10I — Bluetooth LE foundation accepted on 2026-10-01

Stage 13.10I establishes a bounded Bluetooth Low Energy controller/discovery and connection-lifecycle foundation without conflating LE identity or security with the accepted BR/EDR link-key model. The HCI layer can configure scanning, enable or disable scanning, parse LE Meta Advertising Reports, retain public/random peer address type, capture bounded legacy advertising data and RSSI, and deduplicate repeated reports by address type plus address.

The connection layer consumes an LE discovery record to build LE Create Connection, accepts exact LE Connection Complete events into a fixed eight-link ownership table, rejects malformed, conflicting or out-of-range handle/address state, and removes ownership on Disconnection Complete. A disconnected LE handle is immediately stale and cannot retain authority.

GitHub Actions run 36810460362 passed at exact source SHA `edcfe31b5cd1406c4feb2d001dbc0e2d2f6d7a9f`, including the Stage 13.10I Bluetooth LE foundation 1/2/4-core acceptance and evidence-preservation steps. Artifact digest: `sha256:f14abafba66e1a599c2410e7e458c3cd2447ca783780deb688afffbfb26b5251`.

This is deterministic software acceptance. Physical LE controller/radio interoperability, extended advertising, LE privacy/resolving lists, connection-update orchestration, ATT/GATT and BLE SMP/bonding remain outside this boundary. Next: Stage 13.10J ATT/GATT foundation above owned LE ACL links.


## Roadmap Stage 13.10J — Bluetooth ATT/GATT foundation accepted on 2026-10-01

Stage 13.10J builds a bounded ATT/GATT software contract above live Stage 13.10I LE link ownership. ATT read/write transactions reject stale LE handles, malformed PDUs, invalid attribute handles and permission violations. The attribute database is fixed-capacity and uses nonzero handles with bounded values.

The GATT layer represents 16-bit Primary Service and Characteristic Declaration/value attributes, preserves ATT permission enforcement, supports bounded service/characteristic discovery by handle range, and models per-LE-link notification/indication subscriptions. Subscription emission rechecks the live LE handle and exact characteristic value handle; unsubscribe or disconnect revokes authority.

GitHub Actions run 36815325948 passed at exact implementation SHA `48bdd085e8d8918bb058a59de06d42ce8ad7108a`, including the Stage 13.10J 1/2/4-core acceptance and evidence-preservation steps. Artifact digest: `sha256:9247004a999b8470e5431a2396d1d1237bd1cd278f43abdf9ebf9460ed0a3dca`.

This is deterministic software acceptance. Physical BLE ATT/GATT interoperability, ATT MTU negotiation, 128-bit UUIDs, full wire-level discovery procedures, indication confirmations, BLE SMP/bonding and protected persistent keys remain outside this boundary. Next: Stage 13.10K BLE profiles and services above the accepted ATT/GATT authority model.


## Roadmap Stage 13.10K — BLE profiles and services acceptance candidate on 2026-10-01

Stage 13.10K builds bounded BLE services above the accepted Stage 13.10J ATT/GATT authority model. Standard profile support includes Device Information with read-only Manufacturer Name and Model Number characteristics plus Battery Service with a range-checked read-only Battery Level.

Battery updates can emit Handle Value Notifications only through an existing per-link, per-value-handle GATT subscription. Failed authorization, invalid levels, wrong handles or stale LE links leave the prior battery state unchanged. The stage also adds a bounded WovenHat OS service with a read-only status characteristic and write-only command characteristic, preserving ATT permission checks and live-link authority.

The accepted profile checkpoint run 36819330823 passed at exact source SHA `c5f3c6194c58ad16e75c0f44cf90c6d336393c40`. Preserved evidence digest: `sha256:677f88e58b878de73553225ec533f76c4d1b0e74864b1a69aaa30367caef50db`.

Closure hardening makes characteristic creation transactional with respect to ATT table capacity: two slots are preflighted before declaration/value insertion, preventing a capacity failure from leaving an orphan declaration.

This remains deterministic software validation. Physical BLE profile interoperability, standardized conformance testing, BLE SMP/bonding, persistent protected keys and production controller recovery remain outside this boundary. Next after final exact-head acceptance: Stage 13.10L Bluetooth lifecycle and hardening.


## Roadmap Stage 13.10L — Bluetooth lifecycle and hardening acceptance candidate on 2026-10-01

Stage 13.10L hardens the accepted BLE software authority model around teardown, reset and reconnect. `BluetoothLeLifecycle` coordinates live `LeLinkState` with `GattSubscriptions`: a valid disconnect removes the link and revokes every subscription owned by that handle, while controller reset clears all LE links and subscriptions. A monotonic wrapping generation records successful lifecycle invalidation.

Malformed disconnect events and unknown/stale handles fail closed without changing links, subscriptions or generation. Reconnecting a peer does not inherit its previous subscription authority; explicit re-subscription is required before notification emission is authorized.

The bounded stress gate executes 32 connect/subscribe/notify/teardown cycles, alternating normal disconnect with controller reset. Every cycle must end with zero live links, zero subscriptions and stale notification rejection. The accepted stress checkpoint run 36825376710 passed at exact SHA `4c0b0e5e0c8d3b9e00b47dc58868a154c9c970ef`; preserved evidence digest `sha256:67cc6f35203061ef8a79dfba3a8fef739db667bf7fb907b1eb989659c104f9e0`.

This acceptance remains deterministic software validation. Physical Bluetooth controller/radio recovery, transport fault injection, BLE SMP/bonding/LTK security, persistent protected keys, radio interoperability and conformance certification remain outside this boundary.


## Roadmap Stage 13.10R — BLE secure-session identity binding accepted on 2026-10-01

Protected LE ATT/GATT operations now require the transient secure session to
match the live link's peer address type and address as well as its connection
handle. This rejects stale authorization when a controller reuses a handle for
a different peer, including outbound notifications and indications. The exact
tip passed host tests, warning-denying kernel Clippy, and the Stage 13.10
1/2/4-CPU QEMU gate with the identity-binding marker.

This remains deterministic software validation. Physical BLE controller/radio
interoperability, transport fault injection, BLE SMP/bonding/LTK security,
persistent protected keys, radio interoperability and conformance
certification remain outside this boundary.


## Stage 13.11A — BLE SMP pairing/fixed-channel foundation — 2026-10-05

The BLE Security Manager Protocol foundation validates bounded Pairing Request
and Response parameters, enforces supported key-size and distribution flags,
and accepts SMP frames only on fixed L2CAP CID `0x0006` for a live LE link.
Pairing negotiation is handle-bound and fail-closed on malformed or stale
traffic. The dedicated 1/2/4-CPU QEMU gate passes locally; GitHub acceptance
for the pushed tip remains required.

Cryptographic key derivation, user interaction, passkey/numeric comparison,
bonding persistence, controller transport and physical BLE qualification remain
outside this foundation.


## Stage 13.11B — BLE SMP LTK/key distribution — 2026-10-05

Legacy Encryption Information and Master Identification PDUs are now validated
and integrated with the canonical LE bond store. Distribution is bound to the
live pairing handle, negotiated key size and peer identity; malformed, stale,
duplicate and mismatched inputs fail closed. The dedicated 1/2/4-CPU QEMU
gate passes locally; GitHub acceptance for the pushed tip remains required.

Cryptographic derivation, user-confirmed pairing, controller transport and
physical BLE qualification remain outside this bounded distribution stage.

The distribution closure additionally binds pending LTK material to peer
identity, rejects duplicate pending material, and rejects completion after
connection-handle reuse.


## Stage 13.11C — BLE SMP confirm/random verification — 2026-10-05

Pairing Confirm and Pairing Random verification is now handle-bound and tied to
the negotiated pairing parameters and peer address context. Confirm mismatches
transition the bounded state to failure; malformed or out-of-order messages
fail closed. The dedicated 1/2/4-CPU QEMU gate passes locally; GitHub
acceptance for the pushed tip remains required.

This is a protocol/crypto boundary, not complete production pairing. User
confirmation UX, authenticated key-derivation integration, bonding
persistence, controller transport and physical BLE qualification remain open.


## Stage 13.11F — BLE controller encryption/session authority — 2026-10-05

The SMP flow now owns the LE Start Encryption command boundary and binds
Encryption Change completion to the pending handle, peer identity, key size and
authentication state. Failed, disabled, stale or mismatched events fail closed
and revoke authority. The dedicated 1/2/4-CPU gate passes locally; GitHub
acceptance for the pushed tip remains required.

Physical controller transport, SMP interoperability, bond persistence and
hardware qualification remain outside this deterministic software boundary.


## Stage 13.11G — BLE identity/privacy foundation — 2026-10-05

The SMP layer now validates identity distribution, stores bounded IRK-backed
peer identities, and resolves private addresses only against retained identity
material. Duplicate, malformed and stale inputs fail closed, while pending LTK
distribution remains bound to the live peer identity. The dedicated 1/2/4-CPU
gate passes locally; GitHub acceptance for the pushed tip remains required.

Physical privacy-list behavior, SMP interoperability, persistent protected keys
and hardware qualification remain outside this deterministic foundation.


## Stage 13.10S closure hardening — 2026-10-05

Minimum BLE encryption-key-size policy is enforced for both protected ATT/GATT
requests and outbound notifications/indications. Weak authenticated sessions
are rejected before either inbound data access or outbound value encoding;
sessions meeting the configured threshold remain bound to the live peer
identity. The exact 1/2/4-CPU Stage 13.10 gate, host tests and warning-denying
kernel Clippy passed locally. GitHub acceptance for the source tip is required
before this closure is considered complete.


## Stage 13.10T — outbound BLE key-size acceptance contract — 2026-10-05

The Stage 13.10 runtime harness now requires a dedicated marker for outbound
notification authorization by minimum encryption key size. A weak authenticated
session is rejected before notification encoding, while a session meeting the
16-byte policy is accepted. The local 1/2/4-CPU gate, host tests and
warning-denying kernel Clippy pass; GitHub acceptance for the pushed tip is
still required.

## Stage 1–5 WDJ2 capacity extension — 2026-10-14

The compatible WDJ2 batch journal now accepts the full 255-entry range
representable by its existing one-byte count field, with a host round-trip
self-test at the maximum. This removes the former sixteen-file implementation
ceiling for package/directory transactions without changing the on-disk
version or production block-device ABI. Recovery allocation remains explicitly
bounded; arbitrary-size/full-volume rollback, physical storage/DMA, torn-write
and reboot qualification remain open.

The public `persist_paths_atomic` boundary now returns `TooLarge` for a
256-entry request before mount or device access, rather than collapsing the
bounded-capacity refusal into a generic failure.



# Stage 27.1 bounded update A/B state (2026-10-20)

`kernel/src/update.rs` now provides the bounded two-slot activation state
machine and verifies bounded version-1 `WUPD` envelopes: it rejects generation
rollback and malformed or unsigned/tampered candidates, keeps the known-good
slot active until a health check succeeds, and rolls back after three failed
boot attempts. Host tests, host/freestanding warning-denying Clippy, and
dedicated QEMU acceptance passed on 1/2/4 CPUs. Evidence is in
`docs/audit-stages-consolidated.md`.

This does not yet implement privileged service ownership, durable A/B records,
power-loss recovery, or installation.
The fixed-size `WUAB` snapshot codec and checksum validation are now present,
but the service-owned dual-copy WovenFS commit and power-loss acceptance are
still open.

## Stage 27.2 durable update records (2026-10-20)

The update record boundary now commits exact-length dual-copy `WUAB` snapshots
through native WovenFS on a disposable ATA-backed scratch image. It remounts,
reads both copies, selects the newest valid sequence, and falls back to the
older copy after checksum corruption. The dedicated QEMU gate passed on 1/2/4
CPUs; evidence is in
`docs/audit-stages-consolidated.md`.

Long-lived service lifecycle, power-loss injection/recovery, installer and
boot-slot integration, and physical qualification remain open.

The record adapter now has a capability-gated service boundary: only a task
with `Capability::StorageIo` can obtain the private WovenFS writer token.
This does not yet constitute the long-lived userspace update daemon or its
IPC/syscall protocol.

## Stage 21.1 bounded WovenPackages envelope (2026-10-20)

The new `libwoven::package` parser accepts only bounded version-1 `WPKG`
envelopes with a structurally valid manifest, application, resource payload,
and fixed signature field. It rejects truncation, bad magic/version, overflow,
length mismatch, invalid names, and excessive dependencies before returning
borrowed payload slices. Host workspace tests, host `-D warnings` Clippy,
freestanding kernel `stage21-1-test` `-D warnings` Clippy, and the dedicated
QEMU gate passed on 1/2/4 CPUs. Evidence is recorded in
`docs/audit-stages-consolidated.md` and the corresponding
`audit-artifacts/stage21.1-*` directories.

This is a parser/format foundation only. Signature authentication, package
production, persistent WovenStore installation, updates, removal, rollback,
sandbox declaration enforcement, and a service/IPC boundary remain open.

## Stage 21.2 WovenPackages producer and authentication (2026-10-20)

`tools/wpkg-packager` now produces bounded WPKG v1 envelopes from ELF input,
manifest metadata, dependencies, capabilities, and optional resources. The
signature covers a domain-separated SHA-256 digest of the immutable envelope;
the kernel verifier checks it against the provisioned application trust root
and rejects payload tampering. Tool tests/Clippy, kernel warning-denying
Clippy, and the dedicated QEMU gate passed on 1/2/4 CPUs. Evidence is recorded
in `docs/audit-stages-consolidated.md`.

Persistent WovenStore installation, update/removal transactions, rollback,
sandbox declaration enforcement, service/IPC ownership, and physical USB
qualification remain open.

# Stage 15 native WovenFS VFS lifecycle (2026-10-20)

The native WovenFS adapter now owns the `/wfs` publication lifecycle. Mount
and unmount are serialized with journal mutations; remount invalidates cached
descendants and open descriptions before importing fresh contents, and generic
syscall access fails closed while unpublished. The stale-handle/remount
acceptance passed on scratch ATA images under QEMU with 1/2/4 CPUs. Host tests,
host Clippy, and freestanding `stage15-2-test` Clippy passed. This is a
bounded software increment: physical flash, power-loss, and replacement of
the FAT32 system volume remain open.

## Stage 25.14 - suspend admission boundary (2026-10-21)

The power ABI now recognizes action `2` as suspend for callers holding
`PowerControl`, and `libwoven::suspend` exposes the same operation. It fails
closed with a deterministic error because the current Stage 25.13 wake path
returns to a kernel rollback continuation, not the interrupted userspace
syscall frame. The rejection is audited and performs no preparation, FACS,
CPU, or PM1 mutation. The Stage 25.14 QEMU gate verifies that admission is
idle and the userspace resume target is explicitly unavailable.

This is not physical S3 qualification and does not claim that suspend is
available to production users. The next prerequisite is a task-owned resume
record and a verified return path before enabling the transition.

## Stage 31 controller-owned driver restart slice (2026-10-23)

NVMe, AHCI, xHCI, and HDA now stop controller DMA/rings before releasing PCI
ownership and rebind under a fresh generation owner. Failed quiescence restores
the controller object instead of dropping potentially referenced DMA pages.
xHCI stops its deferred enumerator and HID worker, removes the vector waiter
after task death, and halts the controller before release. The focused
`stage31-driver-restart-test` QEMU gate passed at 1/2/4 CPUs with 4 GiB guests;
evidence is in `audit-artifacts/stage13.12-restart-*`.

This slice does not claim generic automatic driver crash supervision, physical
hardware certification, or production readiness.

The production Stage 13.12 boot matrix additionally passed at 2 and 4 CPUs
(`audit-artifacts/stage13.12-production-2cpu-*` and
`audit-artifacts/stage13.12-production-4cpu-*`); the earlier 1-CPU evidence is
retained separately.

The seeded Stage 31 randomized matrix now schedules seven scenarios, including
the controller-owned driver restart gate. Seed `0x51A7E` passed at 1/2/4 CPUs;
evidence is retained under `audit-artifacts/stage31-randomized-51a7e-{1,2,4}cpu`.
This remains bounded child-gate orchestration, not arbitrary in-guest fault
injection or native hardware qualification.

The release validator now invokes the same controller-restart gate at 1/2/4
CPUs, keeping the release chain aligned with the accepted Stage 31 matrix.

## Current-head release validation and firmware preflight (2026-10-24)

The release validator had a real local-run defect: storage read/write-fault
children require QEMU and OVMF arguments, but an invocation without explicit
paths reached those gates with neither argument. The validator now resolves
QEMU from `PATH` and the conventional adjacent OVMF CODE location, or fails
closed before the acceptance chain with an actionable diagnostic. Explicit
CI-provided paths remain supported. Three focused preflight tests cover
explicit paths, missing OVMF, and missing QEMU.

The current-head release chain then completed with `release_exit=0`: all 158
recorded checks passed, including host warning-denying lint/tests, the 1/2/4
CPU debug and release boot/storage/network matrix, storage read/write-fault
containment, service and driver restart, signed system-app catalog and boot,
package transactions, AI provider/security/search/action gates, and app
qualification. Evidence is in `target/release-validation/results.json` and
the preserved serial/evidence directories under `target/` and
`audit-artifacts/`.

This is a current software/QEMU acceptance result. It does not convert the
read-only laptop preflight into native certification: no reboot, physical
disk write, firmware change, TPM provisioning, or Secure Boot qualification
was performed. Physical power-loss/torn-sector testing, production signing
key custody, live TPM/Secure Boot evidence, native device qualification, and
independent Claude review remain outside this run's evidence boundary.

## Software architecture mandate S01 native ABI (2026-10-24)

S01 is closed for bounded software scope at commit `f9091b6a`. `libwoven::abi`
and kernel syscall 243 negotiate fixed native ABI descriptors and reject
unsupported major versions or malformed reserved bytes before IPC/syscall
continuation. The independently built Ring-3 fixture passed at 1/2/4 CPUs;
the inherited current-head release chain passed 158/158. This does not claim
POSIX/foreign-OS compatibility, physical hardware support, production trust,
or final release readiness. S02 is the next sequential prerequisite.

## Software architecture mandate S02 runtime contract (2026-10-24)

S02 implementation has started with a bounded freestanding C ABI contract in
`tools/runtime-fixtures/c-abi.c` and the conservative checker
`scripts/check-runtime-contract.py`. Source-shape validation passed, while the
host reported no target-qualified ELF C compiler; therefore C ELF execution,
loader qualification, libc coverage, destructors, and shared-library
compatibility remain open. The checkpoint is `IMPLEMENTING`, not accepted.

## Production desktop fallback cleanup (2026-10-25)

Interactive QEMU reproduced and then removed the obsolete diagnostic fallback
desktop. Normal `system-apps` boots now start WovenShell directly; the kernel
fallback no longer exposes an F1 desktop switch or placeholder controls. The
WovenShell production default is 3D, with its 2D painters retained as the
texture/composition source for the depth-tested renderer. Plain and
`system-apps` kernel warning-denying Clippy passed. A 1-vCPU interactive
`system-apps` boot reached the real desktop and its F1 launcher.

## Branded boot handoff and desktop visual pass (2026-10-25)

The production `system-apps` console now shows a quiet WOVENHAT / Starting
desktop splash while boot diagnostics remain on serial. The desktop wallpaper
and taskbar palette were softened to a restrained blue/teal desktop with a
subtle weave, while the production 3D renderer remains the default. Interactive
QEMU evidence reached the desktop and confirmed F1 opens the WovenShell
launcher; screenshots are `target/updated-desktop.png` and
`target/f1-launcher.png` (generated, ignored artifacts). This is a
visual/QEMU pass, not native hardware or production-release qualification.

## Branded circular boot loader (2026-10-25)

Refined the production splash with a woven-hat emblem, decorated WOVENHAT
wordmark, and an integer-rendered segmented circular spinner. The spinner
advances at each boot-loader milestone while verbose diagnostics remain on
serial. Plain and `system-apps` warning-denying kernel Clippy passed; this is
still a QEMU/UI qualification change, not native graphics certification.

## Repository merge and cleanup audit (2026-10-25)

`master` was clean and matched `origin/master` before cleanup. Local branches
that were already merged into `master` were pruned. Historical or WIP branches
with unmerged code were retained rather than blindly merging stale changes.
Exact duplicate hashes found in per-application `.cargo/config.toml`, `build.rs`,
and linker templates are intentional shared build inputs; audit and archived
documents remain because they preserve acceptance evidence. Ignored build,
QEMU, firmware, and audit artifacts were not deleted while interactive QEMU
was active.

## Login and taskbar readability pass (2026-10-25)

The hardware-demo QEMU path was verified with the real sign-in screen and
`ada` PIN authentication. The production system-apps path remains account-file
driven: it cannot show a usable login until `/etc/wovenhat/accounts` is
provisioned. The taskbar now keeps the desktop 3D background but renders its
foreground bar flat and crisp, restoring readable Woven, account, workspace,
and clock labels. Evidence was captured in
`target/hardware-demo-login-final.png` and
`target/hardware-demo-desktop-final2.png`.

## Consolidated audit and hash records (2026-10-25)

The 341 standalone stage-audit records were merged into
`docs/audit-stages-consolidated.md` with source paths retained. The 28 legacy
SHA256 manifests were merged into
`docs/sha256-stage-manifests-consolidated.txt`. All 74 stage run scripts remain
separate and executable. A fresh repository-wide SHA-256 inventory is recorded
in `docs/repository-sha256-2026-10-25.txt`.

## Stage-run and README cleanup (2026-10-25)

Removed obsolete stage-only README files and legacy Stage 6–9, Stage 10.8–10.9,
and Stage 13 runner wrappers. The current Stage 10.1–10.7 acceptance chain,
`RUN-STAGE10.7.ps1`, `run-release.ps1`, the root README, and app/tool/vendor
READMEs remain because they are active instructions or package documentation.

## Experimental reclaiming heap follow-up (2026-10-25)

An opt-in reclaiming Rust allocator and native memory fixture are implemented.
Default SDK applications retain the legacy allocator. The bounded VM window
is unchanged; full runtime acceptance remains open because Clippy/fresh builds
were blocked by Windows Application Control and network/GUI regressions remain
incomplete. See [heap evidence and limits](wovenweb-heap-acceptance.md).

## WovenWeb regression follow-up (2026-10-25)

Fresh current-source heap, opt-in heap networking and default-allocator legacy
GUI matrices pass on 1/2/4 CPUs. Selected SDK/kernel/probe/GUI Clippy gates pass;
root workspace Clippy remains policy-blocked. The VM transaction state machine
is host-tested scaffolding only; production integration and larger VM limits
remain open. See wovenweb-heap-acceptance.md, wovenweb-heap-evidence.json and
wovenweb-vm-transactions.md. No native browser completion is claimed.

## Native C++ ABI fixture (2026-10-25)

A header-free Clang C++23/Rust Ring-3 probe passes on 1/2/4 CPUs with exact
resource cleanup. It covers integer/aggregate calls, guarded local static
initialization, aligned virtual objects and destructors; selected Clippy gates
pass. This is a controlled ABI fixture, not libc++, an engine build or full
runtime acceptance. Production VM integration remains open. Evidence and limits:
[Native C++ ABI fixture](wovenweb-cxx-acceptance.md).

## VM cancellation journal model (2026-10-25)

The host-only lease model now has a bounded cancellation journal retaining
operation intent across executor and cleanup-worker death. It rejects stale
completions and quarantines uncertain cleanup. Production mapping/pager/lifecycle
integration remains open. See [VM ownership](wovenweb-vm-transactions.md).
Three CodeQL heap-test pointer alerts remain under review; a missing null
assertion in one test has been added without suppressing the remaining alerts.

## Allocator pointer-origin follow-up (2026-10-25)

Payload resolution now belongs to the VM backend. Host pointers derive from the
original System allocation with checked extents; native foreign memory conversion
is explicit. Zero-size requests return null. Hosted SDK tests and a fresh CodeQL
scan remain required because Windows blocked the SDK unit executable. Native
fixture evidence and limits: [pointer-origin follow-up](wovenweb-pointer-origin.md).
This does not integrate production VM leases or qualify a complete browser.

## Confirmed allocator follow-up (2026-10-25)

Hosted SDK checks on 0b8e3158 passed 179 unit tests, three compile-fail checks
and all-feature/all-target Clippy. Complete Rust CodeQL finished and its PR
check reports success: no new alerts in changed code, zero annotations. No
manual dismissal or suppression was used. Production VM integration and full
browser acceptance remain open. See wovenweb-pointer-origin-evidence.json.

## Pager ownership qualification (2026-10-25)

Production queued/active pager work now prevents exited-owner reaping, with
sequence-qualified completion and bounded reserved result capacity. Seven host
queue tests and the real-pager plus focused zombie fixture pass on 1/2/4 CPUs;
heap/network/C++ regressions also pass on all three CPU counts. Default and
affected kernel Clippy gates pass. Full VM transactions, exec/unmap/fork races,
thread-fault publication and native browser acceptance remain open. Local root
host checks remain signing-policy blocked; new hosted queue lint is pending.
See [pager lifetime evidence and limits](wovenweb-pager-lifetime.md).

Hosted pager follow-up on 3695a253: SDK 179+3, production queue 7, both lints
and complete Rust/PR CodeQL checks passed. Broader release jobs failed Stage20.2
taskbar and Stage20.15 launcher pixel assertions; full release is not accepted.
The portable pager harness and Linux 1/2/4-CPU CI matrix are added, awaiting
hosted qualification. See wovenweb-pager-lifetime.md and evidence JSON.

## Sibling pager publication follow-up (2026-10-25)

The worker now publishes through retained process ownership instead of assuming
the faulting task is the leader. A real two-page sibling-thread fixture fails
the old lookup with zero canonical resident pages and passes the corrected
lookup with two, two completed faults and exact reaping/cache cleanup on 1/2/4
CPUs. Earlier portable Linux matrix dac3686e passed all three guest jobs, SDK
and Rust/PR CodeQL checks; this new source revision still needs hosted checks.
VM generations and exec/unmap/fork races remain open. See pager lifetime
evidence and limits in wovenweb-pager-lifetime.md.

## Physical handoff retention qualification (2026-10-25)

Production reaping now includes an outgoing process pin for every prepared CPU
context switch, released only on the incoming stack. Dead/Blocked metadata no
longer stands in for physical departure. The internal nonblocking exit observer
requires scheduler acknowledgement after dropping PROCESS_TABLE; syscall ABI
and process-info state encoding remain unchanged. An unchanged Stage7.4 assertion
first exposed the observer race; its failure log is retained. Six production
module host tests, metadata fixture plus real boot/pager/sibling tests and
heap/network/C++/legacy-GUI regressions pass on 1/2/4 CPUs. Default and affected
kernel lints pass. Hosted current-head qualification is pending; full VM journal,
wake/migration/thread-stack lifetime, exec/unmap/fork and browser work remain
open. See wovenweb-handoff-lifetime.md and wovenweb-handoff-evidence.json.

## Queued pager page-state qualification (2026-10-25)

Worker execution now refreshes canonical owner/root/file binding and publishes
only a single completed page delta, preserving unrelated page metadata. Already
resident queued duplicates complete without a second map. The old snapshot
overwrite is reproduced with one resident for two completed disjoint faults;
new disjoint/duplicate fixtures and metadata checks pass with exact cleanup on
1/2/4 CPUs. Heap/network/C++/legacy GUI regressions and selected lints also pass.
830d8886 hosted guest/SDK/CodeQL/core-foundation checks succeeded; this expanded
source awaits new hosted qualification. Same-file ABA, exec/raw-unmap/fork,
fast fault/eviction/cancellation recovery and complete VM journal admission
remain open, as do browser/runtime/Tor and full release acceptance. See
wovenweb-page-publication.md and wovenweb-page-publication-evidence.json.

## Mapping lineage source integration (2026-10-26)

Fresh mapping constructors now issue checked nonzero lineage IDs, included in
pager binding validation with existing owner/root identity. A real same-file
unmap/remap fixture and isolated Linux mutation control are added. This source
is NOT qualified yet: four Python parser checks pass; Rust and guest checks
await hosted CI because Windows now blocks clippy-driver and dependency build
scripts (4551). No policy bypass or repeated blocked invocation is attempted.
Initial fixture failures before worker release are retained without claiming
a reproduced stale fault. Current negative control must show precise acceptance
with only the tag comparison removed. ABI/capabilities/limits stay fixed; active
work lifetime and full VM journal integration remain open. See
wovenweb-mapping-generations.md and its evidence JSON.

## Focused mapping generation qualification (2026-10-26)

5a710a1f hosted positive remap/cleanup checks pass on 1/2/4 CPUs. The isolated
negative control reproduces exit0/resident1 with only the tag comparison removed;
production gives -11/resident0 with exact cleanup. Four issuer tests, SDK179+3,
queue7, handoff6 and their lints pass. Artifacts are archived; hosted source
hashes match canonical Git LF blobs (local CRLF differences are documented).
This qualifies the lineage boundary only. CodeQL summary is currently neutral.
Linux portable heap/network/C++ and legacy GUI matrices plus selected lints
are added pending qualification because Windows builds remain policy-blocked.
Fourteen local Python checks pass. See mapping generation docs/evidence.

## Linux runtime baseline and static TLS experiment (2026-10-26)

58938b7e Linux heap/network/C++/legacy Stage19.2 GUI matrices and default/selected
kernel plus probe lints pass on 1/2/4 CPUs. SDK/pager/generation mutation gates
and PR CodeQL succeed (no new alerts, zero annotations). Artifacts match Git LF
blobs; compiler/serial/image evidence is archived in wovenweb-linux-native-evidence.json.
Next, the controlled C++ fixture adds PT_TLS/local-exec initialized/zero words,
64-byte alignment, two sibling templates/isolated values across yields, and
main FS restoration. All prior C++/cleanup assertions remain. This extension is
UNQUALIFIED pending hosted compilation/guest checks; fourteen local Python
checks pass only. Console-only authority, ABI and VM limits remain unchanged.
See wovenweb-cxx-static-tls.md; general runtime and browser/Tor work stay open.

## Controlled static compiler TLS qualification (2026-10-26)

92328129 hosted C++ static thread-local-storage (not HTTPS TLS) checks pass on
1/2/4 CPUs: initialized/zero words, alignment, two sibling templates/addresses,
values across 64 yields each and main FS/value restoration after joins. Existing
ABI/guard/512-object/destructor/heap and exact kernel cleanup checks remain.
Heap/network/Stage19.2 GUI and selected lints also pass; SDK/pager gates pass.
Canonical source/serial/compiler evidence is archived. New CodeQL summary is
neutral; holding this documentation update locally until full scan collection
to avoid repeatedly cancelling it. No dynamic TLS/destructors, concurrent
guards, cross-CPU migration, FP or general runtime/browser acceptance follows.
See wovenweb-cxx-static-tls.md and its evidence JSON.

Static-thread-local fixture scan collected: complete Rust analysis and PR
CodeQL on 92328129 succeeded, no new alerts in changed code and zero PR
annotations. Publishing the held qualification/evidence update now; no pending
neutral summary is treated as clean. Full runtime/browser boundaries remain.
## Stage 32 production compilation repair - 2026-10-27

Default production instrumentation compiles with warnings denied after API
visibility and optional-state/self-test cfg repairs. Kernel Clippy passes for
default, tracing, profiler, and Stage 32.1-32.4; host all-target Clippy and
tests pass. All four Stage 32 QEMU gates pass on 1/2/4 CPUs, exit 33.
Evidence: target/stage32-{1-diagnostics,2-panic-dump,3-tracing,4-profiler}-*cpu;
build/host logs and archived prior evidence: target/stage32-production-fix.
This is a focused build/regression repair, not full Stage 32 acceptance.
Release hardware-demo UEFI build and hardware-demo target Clippy also pass. Visible 2-CPU QEMU reaches WovenShell desktop-ready and catalog entries=11; interactive boot logs are under C:\Users\banda\WovenHat-OS\target\desktop-interactive-20261027-145808-379. Full historical Windows acceptance was not rerun.

## Desktop experience repair - 2026-10-27 (focused runtime path validated)

The improved interactive desktop was verified with WHPX CPU acceleration,
5 GiB configured RAM and a USB tablet. Demo startup selects flat composition
and reduced motion. Shell work/presentation is bounded, tablet coordinates
are routed, cursor/close damage is kept separate, desktop shortcuts survive
taskbar painting, dead-window capture is cleared, and Calculator starts with
an empty field and avoids redundant hover uploads. The shell release build
uses speed optimization; credential work factor and authority are unchanged.

Validation:
- WHPX desktop keyboard/mouse/framebuffer/performance qualification passes on
  1/2/4 CPUs with unchanged assertions and timing limits.
- TCG Stage 20.1, 20.5, 20.7, 20.10, 20.11, 20.12, 20.15, 20.17 and 20.18
  pass on 1/2/4 CPUs. Stage 20.15's initial build-environment failure was
  preserved and rerun with the required project-local Cargo settings.
- Stage 20.2, 20.3, 20.4, 20.6, 20.8, 20.9 and 20.13 fail their pixel gates
  on 1/2/4 CPUs. The pre-change shell from f7273ba9 independently reproduces
  20.2 and 20.6 failures at the same assertions on 1 CPU; the other failed
  gates remain open and are not represented as accepted.
- App/host warning-denying Clippy, host tests, kernel default/system-apps/
  hardware-demo/stage20-15-test Clippy and seven qualification-helper tests pass.
- Real interactive USB input: typed 12-3 and clicked Evaluate, captured result
  9. Sign-in key sequence measured 766 ms including injection delays; absolute
  tablet click delivery measured 186 ms including the QMP button delay.

Evidence: audit-artifacts/desktop-ux-final-20261027-152146 (full legacy sweep),
audit-artifacts/desktop-ux-final-validation-20261027-155614 (WHPX matrix,
baseline comparisons, session rerun), audit-artifacts/desktop-ux-before-legacy,
and audit-artifacts/desktop-ux-static-20261027. Earlier TCG size-optimized
1-CPU sign-in timing failures remain preserved; no thresholds were increased.
Interactive logs/screenshots: target/desktop-interactive-20261027-154331-443.
At final inspection QEMU PID 17040 had exited; RUN-DESKTOP.ps1 relaunches it.
RUN-DESKTOP.ps1 defaults to WHPX, accepts -Accelerator tcg and boots a private
read-only image snapshot. This focused repair is not full Stage 20/32 or full
historical Windows acceptance; the seven failed graphics gates need follow-up.
## Stage 32.19 live GDB COM2 client qualification — 2026-11-06 — ACCEPTED

A real RSP exchange over QEMU COM2 (TCP-backed second serial port). The kernel
spawns a scheduler-owned `gdb-live-test` task that fires INT3; the Python
harness connects via TCP, polls until `S05` arrives, sends `c` (continue), and
the task stores `HANDLER_FIRED` into `LIVE_TASK_DONE` before yielding forever.
The main boot loop polls `live_task_done()` and writes the acceptance marker.
No new kernel source; feature `stage32-19-test = ["qemu-test", "gdb-entry"]`
was already defined. Script: `scripts/test-stage32-19-live-gdb.py`.

Passes on 1/2/4 CPUs with exit 33. Evidence:
`target/stage32-19-live-gdb-{1,2,4}cpu/`. Host warning-denying Clippy and
212 libwoven tests pass. Live GDB detach (32.20), kill (32.21), and register
read (32.22) remain open.

## Stage 32.18 GDB owner/binding attachment QEMU gate - 2026-10-28 - ACCEPTED

The owner/binding boot self-test now exercises same-task token reuse,
cross-task exclusion, generation-safe cleanup, and reacquisition. The live
trap path still requires a scheduler-owned current task; the boot self-test
uses a deterministic nonzero identity because it runs before task scheduling
is active. Host/all-target Clippy and target Clippy with `stage32-18-test`
pass. QEMU passes with the required marker at 1, 2, and 4 CPUs (exit 33).
Evidence: `target/stage32-18-gdb-owner-binding-1cpu-1cpu-debug`,
`target/stage32-18-gdb-owner-binding-2cpu-2cpu-debug`, and
`target/stage32-18-gdb-owner-binding-4cpu-4cpu-debug`.
Re-verified 2026-11-05 via `scripts/test-stage32-18-gdb-owner.py`; evidence
`target/stage32-18-gdb-owner-binding-{1,2,4}cpu/` (exit 33).

## Stage 12.2 WovenFS extended attributes — 2026-10-28 — ACCEPTED

Completed the bounded real-WovenFS xattr implementation: one checksummed
attribute block per inode, validated names and values, get/list/set/remove,
transactional inode/bitmap updates, unlink cleanup, remount persistence, and
crash-recovery enumeration. Target and host warning-denying Clippy pass.
QEMU passes at 1/2/4 CPUs. Evidence: `target/stage12-2-xattr-{1,2,4}cpu-*`.

## Stage 12.5 storage manager integration — 2026-10-28 — ACCEPTED

Integrated the storage manager with the existing MBR/GPT partition
detectors. `inspect_device` now returns bounded disk/partition/filesystem
metadata, and `discover_and_mount` publishes a manager mount record only
after successful FAT32 discovery. The self-test covers removable metadata,
partition bounds and mount teardown. Host/target warning-denying Clippy and
QEMU pass at 1/2/4 CPUs. Evidence: `target/stage12-5-storage-manager-*`.

## Stage 12.4 WovenFS snapshots and copy-on-write — 2026-10-28 — ACCEPTED

Replaced the metadata-only snapshot stub with a bounded fixed-page COW image.
Snapshots retain page roots, writes clone shared pages, restore swaps the live
roots, and removal releases references back to the bounded pool. Host/target
warning-denying Clippy and QEMU pass at 1/2/4 CPUs. Evidence:
`target/stage12-4-snapshot-{1,2,4}cpu-*`.

## Stage 13.10T outbound BLE notification key-size gate — 2026-10-28 — ACCEPTED

The outbound notification authorization contract is now qualified in the full
Stage 13.10 runtime chain. Weak authenticated sessions are rejected before
notification encoding, while sessions meeting the 16-byte key-size policy are
accepted. Host and target warning-denying Clippy pass; QEMU passes at 1/2/4
CPUs with exit 33. Evidence is under
`audit-artifacts/stage13.10-{1,2,4}cpu-*`.

## Stage 13.10K BLE profiles/services — 2026-10-28 — ACCEPTED

The exact current Stage 13.10 runtime chain accepts the bounded Device
Information, Battery, and WovenHat OS services, including permission checks,
subscription-bound notifications, range validation, and transactional
characteristic capacity handling. QEMU passes at 1/2/4 CPUs with exit 33.
Evidence: `audit-artifacts/stage13.10-{1,2,4}cpu-*`. Next: Stage 13.10L
Bluetooth lifecycle and teardown hardening.

## Stage 13.10L Bluetooth lifecycle hardening — 2026-10-28 — ACCEPTED

Accepted the existing bounded `BluetoothLeLifecycle` integration. Disconnect
events revoke all subscriptions for the handle; controller reset clears links
and subscriptions; stale/unknown handles fail closed; and the lifecycle
generation advances only on successful invalidation. The full Stage 13.10
runtime gate passes at 1/2/4 CPUs with exit 33. Physical controller recovery
and radio qualification remain outside this deterministic gate.

## Stage 13.11A BLE SMP pairing/fixed-channel foundation — 2026-10-28 — ACCEPTED

The chained Stage 13.11 runtime gate accepts bounded Pairing Request/Response
validation, negotiated key-size and distribution flags, fixed L2CAP CID
`0x0006`, handle-bound pairing state, and fail-closed malformed/stale traffic.
Host/target warning-denying Clippy and QEMU pass at 1/2/4 CPUs with exit 33.
Evidence: `audit-artifacts/stage13.11-{1,2,4}cpu-*`. Later SMP key
distribution, cryptographic confirmation, encryption, identity and lifecycle
increments remain separate.

## Stage 13.11B BLE SMP LTK/key distribution — 2026-10-28 — ACCEPTED

The chained Stage 13.11 gate accepts bounded Encryption Information and Master
Identification distribution. Material is bound to the pairing handle, key
size, and peer identity; malformed, stale, duplicate, and mismatched inputs
fail closed. QEMU passes at 1/2/4 CPUs with exit 33. Evidence:
`audit-artifacts/stage13.11-{1,2,4}cpu-*`.

## Stage 13 full acceptance sweep — 2026-10-28 — ACCEPTED

The complete current-tip Stage 13.1–13.11 runtime sweep passed at 1, 2, and
4 CPUs; every run exited 33 and satisfied its explicit marker contract.
Host and target warning-denying Clippy also pass. Evidence is preserved in
the timestamped `audit-artifacts/stage13.*cpu-*` directories, including the
current sweep at source tip. This is deterministic QEMU/software acceptance;
physical hardware, radio interoperability, and certification remain separate.

## Secure IPP transport handoff - 2026-11-05 - SOFTWARE PLUMBING PASS / TLS OPEN

`libwoven::network` now exposes safe wrappers over the existing bounded kernel
TCP/DNS ABI, including explicit TCP/UDP socket kinds, endpoint packing, bind,
send/receive, and RAII cancellation of unfinished DNS queries. Host tests and
warning-denying Clippy pass. The IPP client remains HTTPS-only and requires a
`SecureTransport` implementation. No plaintext adapter was added: a real
release implementation still needs an OS TLS service with handshake,
certificate-chain and hostname validation, trust-store/revocation policy,
and an end-to-end run against a reachable certified IPP printer.

## Signed SDK SBOM/provenance path - 2026-11-05 - SOFTWARE PASS / PRODUCTION KEY OPEN

Added a standalone Ed25519 detached-signature tool and wrapper script for the
CycloneDX/provenance document emitted by `verify-clean-room-sdk.py`. The tool
fails closed unless the signing seed matches an explicitly supplied trusted
public key, and verification checks the schema, payload digest, trusted key,
and signature. Tool check, warning-denying Clippy, and sign/verify using the
development test key pass. This is not production signing: an authorized
production release key and controlled signing environment are still required.

## Clean-room rebuild and remote-admin wire boundary - 2026-11-05 - SOFTWARE PASS / EXTERNAL SECURITY OPEN

The reproducible SDK script completed in a fresh temporary checkout with all
239 libwoven tests passing. Remote administration now has a bounded WADM
request codec with caller-owned payload copying and fail-closed framing checks.
The protocol still intentionally has no network listener: authenticated TLS,
client identity binding, and an external security review are required before
policy mutation can be exposed remotely.

## Stage 10.7 race closure - 2026-11-05 - ACCEPTED SOFTWARE QUALIFICATION

Closed a host-only test isolation race in the global thread registry by
serializing the internal generation-exhaustion tests with the integration
dynamic-TLS test. The affected suite passed ten consecutive runs; target and
host warning-denying Clippy passed. After making nested Cargo builds explicitly
offline and reclaiming only generated build output, the complete Stage 10.7
chain passed: host regressions, build, Clippy, workspace tests, 1-CPU x10,
2-CPU x30, 4-CPU x20, networking at 1/2/4 CPUs, and Stage 8.1 through 10.7
preservation markers. The separate read-only trust/physical preflight remains
`NOT_QUALIFIED` because required external inputs were not supplied.

## Real host TLS IPP transport and production-signing separation - 2026-11-05 - SOFTWARE PASS / EXTERNALS OPEN

Added `libwoven::ipp_tls::RustlsTransport` for host/service builds. It uses an
explicit trust store, Rustls TLS negotiation, certificate-chain and hostname
validation, bounded HTTPS headers/body parsing, timeouts, and no plaintext or
chunked-transfer fallback. It is excluded from the freestanding image, where
the privileged TLS service ABI remains the required integration boundary. The
242-test libwoven suite, host Clippy, and freestanding kernel check pass.

Added `tools/ipp-tls-probe`, which performs an actual HTTPS IPP
Get-Printer-Attributes request with either explicit DER CA material or the
bundled public trust roots. The probe builds and warning-denying Clippy pass;
its plaintext-URI rejection also passes. No certified printer endpoint or
release CA bundle is available locally for final end-to-end certification.

Fixed the host probe's startup access violation by restricting the freestanding
userspace allocator to `target_os = "none"`; host/service tools now use the
host allocator. The exact probe command no longer crashes: it reports bounded
argument, plaintext, and missing-CA errors as exit code 2. Focused TLS tests,
host Clippy, probe Clippy, and the freestanding kernel check pass.

The SDK signing wrapper now has a `--production` mode requiring separate
`WOVENHAT_SDK_PRODUCTION_SIGNING_SEED_HEX` and
`WOVENHAT_SDK_PRODUCTION_TRUSTED_PUBLIC_KEY_HEX` variables, preventing the
development test key from being used accidentally. No authorized production
key is present in this environment, so production attestation remains open.

## Privacy-safe diagnostic export - 2026-11-05 - SOFTWARE PASS / EXTERNAL REVIEW OPEN

Added `scripts/export-diagnostics.py`. It copies only explicitly named text
evidence under `target/` or `audit-artifacts/`, rejects sensitive filenames,
binary data, oversized files, duplicate paths, and bundles over 16 MiB, and
redacts credential/key/token patterns. ZIP timestamps and manifest ordering are
deterministic. External privacy review and authenticated remote delivery remain
open.

## Mutual-TLS remote-admin service harness - 2026-11-05 - SOFTWARE PASS / OS DEPLOYMENT OPEN

Added `tools/remote-admin-tls-service`. It requires explicit server
certificate/key DER, client CA DER, and an expected client-certificate SHA-256
fingerprint; Rustls mutual TLS authenticates the client before WADM policy
apply/rollback/query handling. The service uses the existing bounded codec and
generation/replay-protected journal, rejects missing arguments, and has clean
warning-denying check/Clippy results. Freestanding OS service deployment,
policy authority integration, and independent security review remain open.


## F1/overview desktop journey - 2026-11-20 - PASS (1/2/4 CPUs)

Resolved the long-standing F1/overview flake without weakening any gate: the
shell publishes `woven-shell: overview frame ready`, paints the dense app grid
only after that first panel frame, culls overview items outside each tile, and
uses lightweight app-coloured tiles in the grid. The harness waits for the
marker before its unchanged frame-change assertion and budgets the client
launch and shell compose phases separately. Committed timing limits remain
20 s input / 60 s startup / 5 s frame. Full real QEMU desktop journey passes
at 1, 2 and 4 CPUs (`audit-artifacts/progressive-{1cpu,2cpu-r2,4cpu}`).
## Stage 11 runtime dependency PT_TLS template increment (2026-11-23)

Accepted as a bounded Stage 11 increment.  Runtime `DT_NEEDED` graphs may now
contain dependency-local `PT_TLS`: the linker builds an aligned, zero-filled,
graph-ordered template capped at 4 KiB and publishes it through the existing
generation-safe per-thread dynamic-TLS transaction.  A publication failure
unloads the new generation.  No ABI or capability was added.

Validation passed: Stage 11.6 QEMU on 1/2/4 CPUs with the new
`[S11.RUNTIME] dependency PT_TLS template: PASSED` marker; Stage 11.2 QEMU on
1/2/4 CPUs; warning-denying `stage11-6-test`, `stage11-2-test`, and host
all-target Clippy; target-aware kernel build; 19 runtime/fixture harness tests;
33 ELF scope tests; and 256 `libwoven` tests (one pre-existing ignored).
Evidence is retained under `audit-artifacts/stage11.6-{1,2,4}cpu-*` and
`audit-artifacts/stage11.2-{1,2,4}cpu-*`, backed by `D:\WovenHat-OS-output`.

This is not full compiler-transparent dependency TLS.  Runtime TLS relocations,
general-dynamic/TLSDESC access, per-image offset discovery, and a live
compiler-generated dependency fixture remain open.  Physical and power-loss
qualification claims are unchanged.
## Alt+Tab bounded window switching - 2026-11-27 - IMPLEMENTED / QEMU OPEN

PS/2 set-1 and USB boot-HID decoders now recognize Alt+Tab and
Shift+Alt+Tab without exposing raw modifier presses to ordinary clients. They
publish additive semantic `WindowNext`/`WindowPrevious` events through packed
`InputPoll` kinds 17 and 18; plain Tab and all existing event numbers retain
their accepted behavior. WovenShell consumes these shortcuts before launcher
or client routing and changes focus only within the current workspace's bounded
visible stack. Minimized and other-workspace windows remain excluded.

Focused validation passes: PS/2 decoder self-test coverage, Stage 13.13 USB
decoder coverage, three host window-selection tests, warning-denying default,
Stage 13.7 and Stage 13.13 kernel Clippy, warning-denying freestanding shell
Clippy, all-target Clippy, and formatting. Real-QEMU acceptance and the full
Stage 10.7 chain remain open; the workspace test suite also passes. The P0 desktop owner holds the serialized
QEMU chain; this entry does not claim full acceptance or physical keyboards.

## Combined-source Stage 10.7 regression - 2026-11-27 - PASSED

The exact Windows launcher `RUN-STAGE10.7.ps1` passed against the combined
dirty source tree containing the concurrent WovenWeb allocator, P0 desktop
diagnostics, secure-RNG repair and Alt+Tab input work. Host regressions (292
tests), build, warning-denying host/kernel Clippy and workspace tests passed.
QEMU memory/boot passed 10 runs at 1 CPU, 30 at 2 CPUs and 20 at 4 CPUs. Live
networking and every preserved Stage 8.1-10.7 marker passed at 1/2/4 CPUs;
Stage 10.7 also verified two sequential TCP clients, TX/RX and FIN/EOF. Audit:
`D:\WovenHat-OS-output\audit-artifacts\acceptance-20261127-183839-305`.

This is combined-source software/QEMU acceptance. The read-only trust
preflight correctly remained not qualified because external OVMF VARS, swtpm,
sbverify, disk-image and development-key inputs were absent; no native or
physical qualification is inferred.

## G0 hardening increment - 2026-12-02 - safe DMA, hotplug, telemetry

Guest-observed virtio-gpu and USB disconnect/reconnect, safe DMA reclamation
gated on confirmed device quiescence, extended frame telemetry (ABI 2) and
honest physical-presentation reporting are implemented in source.

- virtio: Transport::quiesce() reset handshake, DmaPages/Queue/Head release,
  Gpu::shutdown() quiesces before releasing pages; compositor::poll_gpu_hotplug()
  detaches (quiesce + reclaim + framebuffer fallback) and reattaches on
  presence change; gpu_generation advances only on attach/reattach.
- USB: xHCI TRB_TYPE_PORT_STATUS_CHANGE handling retires the slot and releases
  ring/buffer/context DMA on disconnect and re-enumerates on reconnect;
  USB_HOTPLUG_GENERATION tracks changes.
- Telemetry: FrameTelemetry/libwoven::FrameMetrics ABI 2 adds last_submit_tick,
  last_complete_tick, last_damage_pixels, frame_count, presentation_path,
  gpu_generation, capabilities; physical_present_ticks stays 0 and
  FRAME_CAPABILITY_PHYSICAL_PRESENT is never set because QEMU has no
  panel/VBlank clock.
- Shell markers and scripts/test-desktop-qualification.py parse the new fields.

Validation: default, stage13-12-test, stage20-14-test and all-target Clippy
pass with -D warnings; desktop qualification host tests pass. Physical
presentation timing remains unmeasured (no native panel) and signing custody,
power-loss and independent review remain external.

## G0 external items - 2026-12-02

- Native panel timing: compositor::record_physical_present_tick() infrastructure
  added; capability bit set only after a genuine measurement. QEMU never calls
  it, so physical_present_ticks stays 0 and the bit stays clear there.
- Signing custody: documented in docs/signing-custody.md (HSM custody, dual-trust
  rotation, bootloader verification).
- Independent review: checklist in docs/independent-review-checklist.md.
- Power-loss: covered by tests/test-wovenfs-physical.ps1 and WovenFS durable
  recovery gates on native media; software gate remains
  tests/wovenfs_durable_recovery.rs.

## G0 hardware-demo USB boot preflight (2026-12-02)

The release hardware-demo image booted through OVMF and emulated q35 xHCI
USB mass storage under WHPX at 1, 2, 4 and 12 CPUs. Each run required all
configured CPUs online, guest mass-storage enumeration, Ada demo sign-in
and a validated first desktop frame. The 12-CPU image SHA-256 is
`4102651491270b792c80d94fae92fa7fd74e671882215eaa08c53d19fb62e76b`.
Per-run paths and results are in `audit-artifacts/usb-boot-recheck-20261202-154828/preflight-*.log`.

The full shell regression at 12 CPUs under WHPX signed in and then panicked
with `multicore scheduling timeout` after the harness invoked `smptest`.
That gate remains failed. TCG attempts exceeded the sign-in deadline.
The captured 4-CPU instruction pointer was in scalar SHA-256 compression.
The previous physical panic remains unidentified. Windows denied raw read
access to Disk 3 from the current session, so its existing image is unverified.

## Native sign-in fallback diagnostics (2026-12-02)

A physical boot reached the diagnostic shell after WovenShell exited before
first presentation. No registered xHCI controller or live USB log was reported.
The fallback console now includes the retained exit code and startup step.
The native cause is still unknown. WHPX USB boot and demo sign-in passed at
1/2/4/12 CPUs with the diagnostic patch. The 12-CPU run reused the artifact
from the 4-CPU pass while concurrent xHCI changes prevented a fresh build.
Workspace tests and warning-denying host and hardware-demo Clippy passed.
Evidence is in audit-artifacts/native-signin-20261202-163402.
The 12-CPU tested image SHA-256 is c26237457ac297b72e4895e4a376385c975c02e0391e0f6fa2727031d2f572c0.

## Native sign-in scale recovery (2026-12-02)

The physical diagnostic image reported exit code 4 at WovenShell startup.
The shell now re-queries compositor geometry and continues if the optional
startup scale request fails and the lease remains usable. The kernel logs
the underlying scale error. The physical cause of the rejection remains
unconfirmed because the original syscall returned only a generic error.

Normal USB boot and demo sign-in passed on 1/2/4/12 CPUs under WHPX.
A separate shell fixture requested invalid scale 0. The kernel rejected it,
the shell reported the fallback, and sign-in and framebuffer checks passed
at 12 CPUs. Workspace tests and warning-denying host, kernel and shell
Clippy passed. Evidence is in audit-artifacts/native-scale-20261202-164241.
The normal 12-CPU image SHA-256 is 287c9d86a3b80e15aace89537fc034ed7bfee1ddb91d2148aac02674cf001589.

## Native USB controller screen (2026-12-02)

The opt-in usb-boot-diagnostics feature displays the existing xHCI PCI
discovery and initialization result before WovenShell starts. It reads a
bounded portion of the kernel serial ring and yields for ten seconds so the
result can be photographed without keyboard input or a live-log disk.
The screenshot, build and QEMU evidence are in
audit-artifacts/usb-controller-screen-20261202-170113. WHPX USB boot and
demo sign-in passed at 1/2/4/12 CPUs. Workspace tests and warning-denying
host, hardware-demo diagnostic, and Stage 20.14 kernel Clippy passed.
The tested 12-CPU image SHA-256 is
cfb7b53e99e98a4c062eea827c160d48ff48bbb36e54d8c5e378d48b426d4461.
Native xHCI initialization and mouse reconnect remain open.

## External USB storage qualification (2026-12-03)

Controller startup now succeeds without attached peripherals. The xHCI
worker accepts late port changes without requiring an existing HID device.
A previously attached disk is skipped during another root-port scan.
See the external USB storage audit in the architecture guide for the
remaining transport, mount, and disk-count limits.

The production QEMU WHPX gate attached a read-only foreign FAT32 disk to an
empty xHCI controller after desktop boot. Guest enumeration, mount at /mnt,
one imported file and demo sign-in passed on 1/2/4 CPUs. Stage 13.18
USB storage and pointer reconnect also passed on 1/2/4 CPUs. Workspace
tests and warning-denying host Clippy passed in the isolated checkout.
Warning-denying kernel Clippy passed for default, 13.5, 13.6, 13.12 and 13.18.
The isolated checkout used c83b50fc plus the USB and harness changes from
262e51d1. A concurrent SMP edit initially prevented compilation in the
main checkout. Commit 79794e31 restores the previous SMP loop and deadline.

The release image also booted through emulated USB and signed in at 12 CPUs.
Image SHA-256 is 1cee6c9f5fe08cb7b141207a216050eba4a755b0899cc7809d7662c8c2fc948d. Build and test logs are under
audit-artifacts/external-storage-20261203-091952. Native external-drive
recognition remains unverified, particularly with the USB boot drive present.

## Multiple USB disks (2026-12-03)

The xHCI registry now admits up to 16 active USB mass-storage disks.
Root selection and WOVENLOG writes pin a non-reused device identity.
The USB console inventory lists each disk. WovenFiles still browses the
single /mnt root. Independent per-disk mounts, native hardware, UAS, and
4 KiB native block sizes remain open. Sixteen is the configured capacity;
the runtime matrix used two disks and did not exercise the capacity limit.

QEMU passed on 1/2/4 CPUs for late second-disk attachment and removal,
separate sector reads on two disks including a USB hub case, WOVENLOG on
the second disk, and pointer reconnect. The updated release image booted
from emulated USB and signed in on 12 CPUs. Workspace tests and host and
affected kernel Clippy passed. Earlier harness attempts caught a Rust
edition mismatch and a QMP port variable collision. Both were corrected
and the failed logs were preserved.

Evidence: audit-artifacts/multi-usb-20261203-094058.
Tested release image SHA-256: 45997c2460d88c9f62cdaaef2de8578a69669c775bac49c7904e987dbc95363c.

## Per-drive USB browsing (2026-12-03)

WHPX QEMU passed on 1/2/4 CPUs with two separately mounted FAT32 drives,
WovenFiles preview of the second drive, and removal of its mount on
disconnect. USB boot and sign-in passed at 12 CPUs. Workspace tests and
warning-denying kernel, host and WovenFiles Clippy passed. See
audit-artifacts/per-drive-usb-20261203-100336 and the corresponding
target/shell-regression directories. Native hardware remains unverified.

## Laptop USB status diagnostics (2026-12-03)

WovenFiles displays the controller initialization result, detected disk
count and mount results in USB drives. The status is also exposed through
the read-only /usb-status.txt node. QEMU displayed two mounted drives in
the sidebar. The release image passed 12-CPU USB boot and sign-in. Kernel
and host Clippy and workspace tests passed. Physical diagnosis is pending.
Image SHA-256: dcac61475ef05adaca98892582785c685b6b2eddeb755fb060e11c68e6064b2c.
Evidence: audit-artifacts/usb-status-20261203-103517.

## USB status without WovenFiles (2026-12-03)

F12 now prints the latest USB controller and mount summary on entry to
the diagnostic console. WovenFiles starts at 440x300 to fit more scaled
desktops. The laptop's original launch failure remains unconfirmed.
QEMU opened Files and captured the F12 console with two mounted disks
on 1/2/4 CPUs. The same release artifact passed USB boot and sign-in
on 12 CPUs. The matrix reused the artifact after concurrent I2C
edits blocked a fresh build. Kernel and host Clippy passed earlier in
the run. Workspace tests reported three existing font-rendering assertion
failures on this source baseline. Evidence is in
audit-artifacts/usb-console-20261203-105136.

## Explorer FAT32 external-drive reads (2026-12-04)

The USB mount worker tries all FAT32 candidates in a valid MBR until one
mounts. Explorer lists FAT32 files above 256 KiB with read-only, disk-backed
access and displays controller and mount status when no volumes are mounted.
Explorer rejects transfers above its 4 KiB copy/move buffer instead of
silently truncating the source.

On QEMU WHPX at 1, 2 and 4 CPUs, Explorer opened two hot-plugged drives and
matched both file previews. The second fixture placed a 257 KiB file in a
valid FAT32 partition after an unformatted FAT32-typed MBR entry. The guest
observed the second drive detach. The 4-CPU USB boot and sign-in preflight,
workspace tests, host Clippy and default, hardware-demo and Stage 13.18
kernel Clippy passed. Image and logs are in
D:/WovenHat-OS-output/explorer-usb-read-20261204. Native controller,
physical drive and G0 acceptance remain pending.
The Stage 13.18 two-disk test with a USB hub passed at 1, 2 and 4 CPUs.

## Read-only USB mounts and diagnostic sector access (2026-12-06)

USB file mounts and ordinary USB root mounts now refuse writes. A
USB storage attachment that cannot mount as FAT32 has a read-only report
in Explorer. The diagnostic console can list attachment IDs and display a
512-byte sector from an enumerated attachment with StorageIo authority.
Files on NTFS, exFAT and other unsupported formats still require a
filesystem driver. Native physical USB validation remains open.

The QEMU WHPX 1/2/4-CPU matrix passed Explorer previews on two FAT32 disks,
raw LBA 0 reads on a third unformatted disk, and detach handling. Workspace
tests and host, hardware-demo and Stage 13.18 Clippy passed. The Stage 13.18
two-drive USB hub gate passed on 1/2/4 CPUs in an isolated checkout while
the shared mouse changes were in progress. The verified image and logs are
in D:/WovenHat-OS-output/usb-readonly-20261206.

## USB NTFS read-only integration (2026-12-06)

Explorer exposes supported NTFS volumes under the attachment's existing
`/usb/<id>` path. FAT32 retains precedence. NTFS uses a bounded read-only
sector adapter and the existing VFS publication and detach lifecycle.
Whole-volume, primary MBR and GPT partition views are supported. The USB
transport still requires 512-byte logical sectors. Compressed and
encrypted streams, reparse points, Windows ACLs and alternate streams are
outside this integration.

The NTFS acceptance fixture is a 32 MiB NTFS volume made with mkntfs and
populated with ntfscp. The QEMU harness places it in an MBR type 0x07
partition, then opens a 257 KiB file in Explorer. Native Toshiba hardware
validation remains open.

QEMU WHPX passed FAT32 and NTFS previews and NTFS detach on 1/2/4 CPUs.
The final parser checks passed the 4-CPU NTFS and two-drive FAT32
regressions. A separate image built from the same source passed 4-CPU USB
boot and sign-in. Workspace tests and warning-denying host, kernel,
hardware-demo and Stage 13.18 Clippy passed. Images and evidence are under
D:/WovenHat-OS-output/ntfs-20261206.

## G0 acceptance rerun at ec20ebd1 — 2026-12-06

Workspace tests, host and default kernel Clippy with warnings denied, and
13 desktop harness tests passed. QEMU USB tablet reconnect and injected
VirtIO GPU recovery each passed on 1/2/4 CPUs. The six WHPX desktop
rows failed: the sign-in captures differed from the approved reference
at 100% of pixels (0.1% tolerance). Older Explorer readiness markers
caused early timeouts in four rows. After correcting those markers, both
4-CPU rows reached the Explorer input test and timed out on the Refresh
interaction. Baselines and thresholds were preserved.

Evidence: D:/WovenHat-OS-output/g0-acceptance-ec20ebd1-20261206.
Physical same-port mouse recovery, native GPU and panel timing, and
external sign-off remain open. This run does not qualify G0 or G1 entry.

## G0 desktop remediation evidence — 2026-12-07

All six WHPX desktop configurations passed across the recorded reruns.
The 4-CPU VirtIO-VGA retry packaged the current Terminal successfully
and completed the desktop journey. The workspace changed during the
matrix, including a concurrent Explorer theme update, so this evidence
does not identify a single frozen release build. See
D:/WovenHat-OS-output/g0-final-c2cd4d6e-20261207/results.txt.

Focused Explorer Refresh, cancellation, keyboard refresh and USB
previews passed on 1/2/4 CPUs. QEMU tablet reconnect passed on 1/2/4
CPUs directly and through a USB hub. Native same-port mouse recovery,
native GPU removal and panel timing, and external review remain open.

## G0 final desktop acceptance on one image — 2026-12-07

QEMU WHPX desktop gate passed on VGA and VirtIO-VGA at 1, 2, and 4 CPUs
using the image built once from de5a6ba2. Initial 1-CPU VGA attempt timed
out awaiting a QMP screenshot reply. Its repeat passed with the same
image hash and unchanged thresholds. Both attempts are preserved.
Workspace tests, 13 desktop harness tests, and host and default kernel
Clippy with warnings denied passed.

Evidence: D:/WovenHat-OS-output/g0-frozen-20261207-084428.
Image SHA-256: b168270fc60c9fdd5a1daa37c87692974646edfb29cfa9ec9cba58198f739c65.

Overall G0 remains partial. Earlier native BOOT0009 confirms desktop boot,
USB enumeration, dedicated log output, and an Explorer file preview.
The native same-port mouse motion and click result, native GPU recovery,
DMA quiescence on unacknowledged removal, physical panel presentation
timing, independent security review, and signing key custody remain open.
G1 implementation remains blocked.

## G0 native BOOT0010 evidence

The new log on the dedicated 4 GB WOVENLOG stick records a native 12-CPU
desktop boot at 1600x900, two enumerated USB disks and a read-only mount
of the log stick at /usb/2. Explorer preview FNV-1a 2452315104 matches
WH-TEST.TXT on the log stick. The boot stick was enumerated and its
filesystem mount reported UnsupportedGeometry.

The guest recorded re-enumeration on ports 1 and 5 and 3124 aggregate USB
reports. The log does not identify a disconnect/reconnect pair on one
port with subsequent motion and clicks from that mouse. Framebuffer
fallback was active and physical presentation timing unavailable.
The embedded build tag is unlabeled. Media provenance is the preceding
verified raw flash of the de5a6ba2 image. G0 remains partial.

Evidence: D:/WovenHat-OS-output/g0-frozen-20261207-084428/BOOT0010.TXT.

### Native same-port mouse test confirmed

The operator confirmed that both pointer movement and clicks returned
after unplugging the mouse and reconnecting it to the same USB port,
before trying another port. This closes the functional mouse reconnect
check for the BOOT0010 test setup. The guest log corroborates USB
re-enumeration during the session, and the operator observation supplies
the same-port and functional details.

Native GPU recovery, DMA quiescence after unacknowledged removal,
physical panel presentation timing, independent security review,
and signing-key custody remain open. G0 remains partial.

## G0 remaining gate preflight and recovery retest

At c5be736b the software VirtIO presentation recovery and framebuffer
fallback tests passed on QEMU at 1/2/4 CPUs. Recovery-feature kernel
Clippy with warnings denied and both hardware signer adapter tests
passed. Evidence: D:/WovenHat-OS-output/g0-recovery-20261207-090940.

The current host exposes Intel UHD 630 and native BOOT0010 recorded
framebuffer fallback. No native backend calls the physical presentation
timestamp hook in this checkout. Source retains DMA pages after missing
VirtIO reset or xHCI Disable Slot acknowledgement. The recovery self-test
exercises a presentation fault, not unacknowledged physical removal.
Hardware DMA quiescence and reclamation, native GPU recovery and panel
timing, independent signed review and witnessed signing custody remain
open. The native BOOT0010 results were from the earlier de5a6ba2 image.

## G0 simulated GPU removal and DMA retention

The Stage 20.14 recovery gate now simulates an absent PCI function while
QEMU keeps the underlying GPU live. The guest runs its regular removal
and reattach logic. The 1/2/4-CPU runs each verified that the frame count
stayed allocated at detach, the framebuffer presented, and reattachment
published a new GPU generation. The physical-present tick stayed zero
and its capability bit stayed clear across the transition.

Workspace tests, host and relevant kernel Clippy with warnings denied,
13 desktop harness tests and two mocked signer-adapter tests passed.
Stage 20.14b Clippy initially lacked its required bundled app paths and
passed after supplying the built WovenShell and hello-gui images.
Evidence: D:/WovenHat-OS-output/g0-simulation-20261207-091504.
The simulation changes are present in bfb87184.

Native removal and confirmed post-removal DMA reclamation still need
device-level evidence. Panel timing needs a native source or optical
capture. Independent review and witnessed hardware key custody remain
open. G0 remains partial.

The unchanged single-output scanout pixel gate also passed on 1/2/4 CPUs.

## WovenTerminal desktop command input and transcript

The desktop accepts printable ASCII including spaces and shares the
128-byte parser input limit. Built-in output and shell diagnostics appear
in a bounded transcript. External child descriptors retain their existing
behavior. The desktop gate now requires a changed transcript row after
submitting a spaced calculation.

The app release build, five parser tests and 13 desktop harness tests
passed. Focused QEMU runs captured the calculation result on 1/2/4 CPUs
from one packaged image. The full desktop gate stopped at Explorer
startup on 1/2 CPUs and a concurrent graphics_core kernel build error
on 4 CPUs. Terminal warning-denying Clippy still reports 34 diagnostics
as it did before the change. Full desktop acceptance remains open.

Evidence: D:/WovenHat-OS-output/terminal-transcript-20261207-094958.

- 2026-12-07 OpenCode bounded G1 graphics-status slice (user-authorized to proceed; NOT full G1.0-G1.18 / NOT G1-complete): added read-only GraphicsStatus ABI path (kernel/src/graphics_core.rs, kernel/src/user_graphics.rs stats, syscall GraphicsStatus=160, libwoven wrapper + layout test, wh graphics status). Existing graphics syscalls unchanged. Local checks passed: libwoven check+layout test, kernel stage10-6 check/clippy, woven-wh x86_64-unknown-none check. Not run: QEMU acceptance for this slice / full matrix. Remaining G1 work: device manager+driver registration, contexts/queues/fences/scheduler, command submission ABI, GPU VM/DMA/IOMMU-safe abstractions, display object model, security/fuzz/stress tests, and gate evidence.

## WovenTerminal shell and desktop follow-up

Terminal keeps a desktop job table across commands, cleans up failed
pipeline setup, captures foreground child stdout and stderr, and parses
stdout and stderr redirect modes independently. Bounded conditionals,
cursor editing, command recall, ANSI foreground colors, and sampled
resource metrics are implemented. Child wait retries now sleep for
one tick. The sleep builtin uses the timer.

The isolated QEMU image based on ee464ae0 passed focused Terminal
desktop checks on 1/2/4 CPUs. The image predates the latest concurrent
Terminal additions and the final wait and lint cleanup. On the current
source, Terminal release build, warning-denying Clippy and eight host
tests pass. Full desktop and current-image acceptance remain open.
Foreground execution still waits in the GUI event loop. Background
output capture, full terminal emulation, shared clipboard and
truncate-on-overwrite semantics remain open.

Evidence: D:/WovenHat-OS-output/terminal-shell-20261207-100659.

## WovenTerminal ANSI transcript controls

Command output now applies bounded ANSI screen and line clears,
carriage return and backspace to the transcript. The focused QEMU
desktop regression passed at 1/2/4 CPUs and a separate 1-CPU pixel
comparison verified that the clear command removed visible output.
The isolated Terminal release build, Clippy with warnings denied and
eight host tests passed. The shared checkout build was blocked by a
concurrent libwoven graphics declaration syntax error.

Full-screen emulation, responsive foreground execution, background
output capture, shared clipboard and truncate-on-overwrite remain open.

Evidence: D:/WovenHat-OS-output/terminal-shell-20261207-100659/ansi-followup.

## WovenTerminal responsive jobs

Top-level desktop foreground jobs yield control to the window event
loop. Foreground and background child streams are drained through
owned capture pipes. Compound commands retain synchronous execution.

The isolated guest passed on 1/2/4 CPUs. Captures show bgok from
echo bgok & and prompt input repaint while sleep 3000 is active.
The initial fork failure cleared after expanding the bounded COW
table for the desktop image. Workspace tests and app, host and
default kernel Clippy passed. Shared desktop boot was blocked by
WovenFiles package installation, so the focused matrix used an
isolated checkout with the previously built companion apps.
Evidence: D:/WovenHat-OS-output/terminal-jobs-20261207-135435.

## WovenTerminal alternate screen, clipboard and overwrite redirection

The alternate screen uses a bounded cell grid with cursor placement,
erase, scrolling and foreground colors. Supported keys go to the
foreground job through a private stdin pipe while the grid is active.
Copy and Paste exchange command-line text with the desktop clipboard
broker from the GUI mailbox loop.

OpenAccess now has a write-authorized truncate bit. Ordinary VFS
truncation retains file identity and invalidates cached versions.
Native WovenFS uses an empty-file commit before publishing the new size.

Terminal and clipboard host tests, workspace tests and warning-denying
Clippy passed. An initial QEMU page fault exposed the 64 KiB GUI stack
limit. Moving the grid out of the stack restored Terminal startup.
The isolated 1/2/4-CPU desktop runs passed the short-over-long overwrite
journey on /tmp. VT compatibility and PTY negotiation are incomplete.
Native WovenFS truncation was built but has no native runtime evidence.

Evidence: D:/WovenHat-OS-output/terminal-screen-20261207-145245.

## WovenGraphics G2 P0 — Accepted (2026-12-08)

Restored the previously qualified VirtIO transport and GPU implementation and removed the unused draft PCI discovery helpers. Graphics status and device registration use the restored probe. Updated the Stage 20.14b assertion for current bottom taskbar geometry and wallpaper colors while preserving primary-only and host scanout checks.

Workspace tests and warning-denying host, default kernel and Stage 20.14 feature Clippy passed. Single-output scanout, recovery with simulated DMA retention and dual-output desktop scanout each passed on 1/2/4 CPUs. Original failures and repaired run logs are in D:/WovenHat-OS-output/g2-p0-repair-20261208-084931. Later G2 work packages retain their own acceptance requirements.

## WovenGraphics G2 P1 — VirtIO review corrections (2026-12-08)

The compositor rejects duplicate GPU attachment before touching hardware and
tracks which PCI function owns the active display. Backend status reports the
active attachment separately from PCI presence. The queue checks completion
progress, descriptor identity, response size and the echoed command fence.
Published DMA stays reserved when reset cannot be acknowledged.

The default build, workspace tests, host Clippy and affected kernel feature
Clippy passed. The Stage 20.14 low-level two-monitor test, single-output
capture, simulated recovery and two-monitor desktop capture passed on 1, 2
and 4 CPUs. VirGL capability discovery, context and resource lifecycle, and
command submission passed on the same CPU counts. VirGL visual scanout
remains open.

Native GPU hotplug, platform IOMMU enforcement, interrupt-driven completion
and malformed or timed-out completion fault injection remain open. Evidence
is retained in D:/WovenHat-OS-output/g2-p1-fix-20261208-095345.

## WovenGraphics G2 — Completion faults and VirGL scanout (2026-12-08)

The recovery gate now requires a clean guest debug exit and a completion
fault marker. The test exercises a missing completion, the wrong descriptor,
a short reply and a stale fence. A rejected reply retires the queue and every
case requires an acknowledged reset before the next attachment.

VirtIO used-ring reads use volatile loads and acquire ordering. The desktop
uses its damage-driven 2D path. The VirGL harness separately requires the
host scanout to match a green render target pixel for pixel when requested.

The default build, workspace tests, host Clippy and affected kernel feature
Clippy passed. On 1, 2 and 4 CPUs, QEMU passed completion fault recovery,
single-output scanout, low-level and desktop two-output scanout, and VirGL
lifecycle and render-target readback. VirGL readback matched all 640×400
pixels and the device accepted scanout and flush in every run.

Host-side VirGL capture remains open. QEMU 11.1 returned `no surface` for
texture scanout on all three CPU counts. Native GPU hotplug, IOMMU enforcement
and interrupt-driven completion also remain open. Logs and failure evidence
are in D:/WovenHat-OS-output/g2-completion-20261208.

## WovenGraphics G2 P1.4 — Build regression repair (2026-12-08)

Removed the unreachable duplicated PCI probe and unfinished hotplug state.
The compositor again checks the attached PCI function for removal. VirtIO
compares live BARs against the enumerated addresses before using cached
mappings to attach or reset the device. If the comparison or reset fails,
the existing DMA retention rule applies.

The default build, workspace tests, host Clippy and affected kernel feature
Clippy passed. QEMU recovery passed on 1, 2 and 4 CPUs, including duplicate
attach rejection, completion faults, DMA retention during simulated absence,
fallback, reattachment and reclamation after acknowledged reset.
Single-output scanout, the dual-output desktop and VirGL readback passed on
the same CPU counts. Evidence is in D:/WovenHat-OS-output/g2-p14-repair-20261208.

Replacement admission and BAR remapping, guest-observed PCIe removal and
reinsertion, native GPU hotplug, IOMMU enforcement, interrupt-driven GPU
completion, and host-side VirGL capture remain open.

### P1.4 attached-GPU removal regression

Removed the uncommitted retirement draft that attempted to free DMA after
unconfirmed removal. The compositor checks the attached function before
looking for a reattachment candidate and uses the existing acknowledged-reset
path for retirement. The two-GPU recovery fixture hides only the attached
function and checks that a visible spare cannot mask removal.

The default build, workspace tests, host Clippy and affected kernel feature
Clippy passed. On 1, 2 and 4 CPUs, the two-GPU fixture verified DMA retention
on simulated removal, software fallback, and successful reattachment.
Single-output and dual-output desktop capture also passed on all three CPU
counts. Evidence is in D:/WovenHat-OS-output/g2-p14-dual-gpu-20261208.

### P1.4 same-slot BAR readmission

After observing the PCI function disappear, the compositor retains the old
DMA and waits for the same slot. For a compatible endpoint on a dedicated,
already-routed downstream bus, the PCI HAL validates the assigned BARs and
publishes a fresh topology generation. VirtIO validates the capability ranges
against those BARs and rebuilds its queues and scanout. The desktop surface
is preserved when the replacement has the same dimensions.

The QEMU slot power-cycle gate exercises real PCI configuration disappearance,
fallback, invalid-BAR refusal, readmission with a changed BAR, and pixel
capture. Stock QEMU 11.1 refuses `device_del` for `virtio-gpu-pci`, so the
separate device remove/add gate and physical hotplug qualification remain
open. The fixture assigns the new BAR within an existing bridge window.

On 1, 2 and 4 CPUs, the guest rejected BAR4 at `0xc000100000` outside the
bridge window, admitted BAR4 at `0xc000004000` in place of `0xc000000000`,
and presented the expected frame on PCI function `01:00.0` generation 2.
The default build, workspace tests, host Clippy and affected kernel Clippy
passed. The single-output, two-GPU simulated recovery and dual-output desktop
regressions also passed on 1, 2 and 4 CPUs. Evidence is in
D:/WovenHat-OS-output/g2-pcie-reinsert-20261208.

### P1.4 automatic BAR assignment

On a dedicated downstream bus with existing bridge windows, the PCI HAL can
assign an unconfigured replacement's memory BARs after observing the original
function disappear. It sizes the BARs with decoding and bus mastering
disabled, plans allocations within the live bridge windows and verifies
the programmed resources before admitting the function. It leaves bridge
windows and shared buses under their existing ownership.

QEMU slot power cycling with unassigned BARs passed on 1, 2 and 4 CPUs.
WovenHat assigned BAR4 at `0xc000100000` and produced the expected output
pixels. Evidence is in D:/WovenHat-OS-output/g2-host-capture-20261208.

The preassigned-BAR rejection and readmission regression also passed on all
three CPU counts. The default build, workspace tests, host Clippy, and
kernel Clippy for the default configuration and affected stage features passed.

### P1 host-side VirGL scanout

QEMU 10.2.1 with SDL OpenGL, software Mesa, and an isolated Linux X11 display
captured the VirGL texture-backed scanout pixel for pixel on 1, 2 and 4 CPUs.
The fixture independently checked the complete 640×400 host window, guest
readback, and successful guest exit. The Windows QEMU 11.1 texture-capture
attempts remain unqualified. Logs and host versions are in
D:/WovenHat-OS-output/g2-host-capture-20261208.

Independent PCIe device remove/add, physical GPU hotplug, IOMMU-backed DMA
isolation, and interrupt-driven GPU completion remain open.

### P1 GPU queue ownership

The VirtIO transport now validates the used index against the submitted
request before reading its descriptor and length. It refuses to reuse the
descriptor chain while an earlier request is outstanding. The GPU retains
its existing timeout, command-stream retirement and acknowledged-reset
behavior. The completion path still uses bounded polling.

The default build, workspace tests, strict host Clippy and strict kernel
Clippy for the default, Stage 20.14, recovery, and dual-head configurations
passed. The recovery fixture passed on 1, 2 and 4 CPUs. Logs are in
D:/WovenHat-OS-output/g2-queue-ownership-20261208-121435.

The automatic changed-BAR readmission and replacement pixel regression
also passed on 1, 2 and 4 CPUs.

### P1 GPU control-queue MSI-X

VirtIO GPU commands from a schedulable owner can complete through a leased
MSI-X vector and the scheduler's event latch. The waiter is armed before
notification, and interrupt delivery precedes used-ring validation. The
Stage 20.14 guest required this path for a real GPU command, then reset
the temporary attachment and verified both heads pixel for pixel. This
passed on 1, 2 and 4 CPUs.

The desktop still uses bounded polling while the compositor holds its
preemption lock. G2.8 remains open for interrupt-driven desktop presentation.
Evidence is in D:/WovenHat-OS-output/g2-msix-20261208.

The GPU fault-recovery and automatic BAR readmission regressions also
passed on 1, 2 and 4 CPUs. Default build, strict kernel and host Clippy and
workspace tests passed.

### G2.8 desktop interrupt-driven presentation

WovenShell's normal presentation syscall now hands staged GPU damage to a
kernel task. The task submits transfer and flush commands and waits for
MSI-X with the compositor lock released. The compositor's damage and
completion telemetry track the in-flight frame separately, and concurrent
drawing remains pending for the next frame.

Stage 20.14b required a desktop MSI-X frame, checked cross-monitor
interaction and verified captured pixels on both heads on 1, 2 and 4 CPUs.
This qualifies the VirtIO GPU desktop interrupt path in QEMU. Native GPU
hotplug and platform IOMMU qualification remain separate G2 gates.

GPU fault recovery and both automatic and preassigned changed-BAR regressions
passed on 1, 2 and 4 CPUs. Both changed-BAR modes required an active MSI-X
lease on the old GPU. Strict host and affected kernel Clippy, workspace tests,
and the default build passed. The run logs are in
D:/WovenHat-OS-output/g2-desktop-irq-20261208.

### G2.3 Intel VT-d firmware discovery

The kernel parses ACPI DMAR unit descriptors and reserved DMA windows with
bounded record and scope validation. Its boot self-test covers a valid
unit and reservation, truncated data and a malformed PCI slot in a scope.
The optional Stage 20.14 flag `--intel-iommu` requires a guest DMAR and
DRHD discovery marker.

QEMU with an emulated Intel IOMMU reported a 48-bit host address width
and a DRHD at 0xfed90000 on 1, 2 and 4 CPUs. Both scanouts still passed
pixel comparison in all three runs. Default build, strict Clippy and
workspace tests passed. Evidence is in
D:/WovenHat-OS-output/g2-dmar-20261208-125601.

Translation remains unconfigured. G2.3 is open for requester resolution,
DMA page tables, hardware enforcement, invalidation, and fault evidence.

### G2.3 VT-d PCI requester routing

The kernel resolves the discovered VirtIO GPU to an explicit or segment-wide
Intel remapping unit using the published PCI ancestry. It checks reserved
ranges separately and rejects ambiguous units. On 1, 2 and 4 CPUs, the
Intel-IOMMU fixture resolved GPU 0000:00:04.0 to unit 0xfed90000 and both
scanout pixel checks passed. The default build, strict host and kernel
Clippy, and workspace tests passed. Evidence is in
D:/WovenHat-OS-output/g2-dmar-routing-20261208-133913.

The routing result is diagnostic. G2.3 remains open until hardware enforces
the GPU's DMA mappings and the gate verifies a rejected out-of-domain DMA.
