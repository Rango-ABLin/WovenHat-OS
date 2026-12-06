# G1 repository discovery and G0 verification (bounded, docs-only)

Date: 2026-12-06  
Branch: `master` (dirty unrelated worktree item present: `apps/woven-wmux/`)  
Scope: repository discovery + G0 evidence verification only. **No source code,
ABI, boot, or test-harness behavior changed. No QEMU/native acceptance run was
executed by this pass.**

## Status / blocker (why G1 implementation was not started)

- `docs/stage-status.md` records the 2026-12-06 G0 rerun at `ec20ebd1` and
  states: **"This run does not qualify G0 or G1 entry."**
- Repository governance (`AGENTS.md`, `docs/master-development-roadmap.md`)
  requires following stages in order and not starting a later stage until the
  current acceptance gate passes. "G1" is not defined as an accepted roadmap
  stage/gate in `docs/master-development-roadmap.md`,
  `docs/release-qualification/*`, or `docs/graphics/*` (graphics uses Stage 00-24
  / Phases 0-10; release uses S00-S20). The only in-repo `G1` reference found is
  the stage-status line above.
- `docs/agent-coordination.md` contains active/overlapping graphics work and has
  no coordinated G1 implementation owner/slice. Starting G1 code work now would
  violate coordination and gate rules.

## G0 verification (from retained evidence / repo records)

### Verified by rerun evidence (2026-12-06, `ec20ebd1`, output `D:\WovenHat-OS-output\g0-acceptance-ec20ebd1-20261206`)

| Check | Result | Evidence |
|---|---|---|
| QEMU USB tablet disconnect/reconnect (1/2/4 CPUs) | PASS | `reconnect-{1,2,4}.log` (`Pointer mixed-source gate: PASS`). |
| Injected VirtIO GPU scanout loss/recovery, framebuffer fallback (1/2/4 CPUs) | PASS | `gpu-recovery-{1,2,4}.log` (`Stage 20.14S: PASS ... recovery verified`). |
| WHPX desktop qualification (std + virtio-vga, 1/2/4 CPUs) | FAIL (all 6 rows) | `desktop-std-*/result.json`, `desktop-virtio-vga-*/result.json`. |
| Physical same-port mouse recovery | NOT VERIFIED | stage-status note. |
| Native GPU/panel timing / production panel/display qualification | NOT VERIFIED | stage-status note; physical timing reports unavailable/honest. |
| External sign-off | OPEN | stage-status note. |

Desktop failures observed in retained results:
- `desktop-std-1/2/4`, `desktop-virtio-vga-1/2`: `sign-in.ppm` compared against
  `docs/graphics/reference-screenshots/sign-in-1280x800-virtio-vga.ppm` with
  `changed_fraction_percent=100.0`, `max_channel_delta=249`, tolerance `0.1%`
  (reference mismatch / stale reference or visual delta; not a pixel-identical
  pass).
- `desktop-std-4`: timed out waiting for `WovenFiles: pointer refreshed` for
  `mouse_click_input_ms` after Files window opened/composed.
- `desktop-virtio-vga-4`: timed out waiting for `WovenFiles: window opened`.

This confirms the stage-status conclusion: G0 is partially qualified in QEMU for
the specific reconnect/recovery checks, but the G0 desktop qualification rerun is
not green and native/external evidence remains open.

## Existing graphics architecture (actual source boundaries)

### Kernel-side (trusted / privileged)

- `kernel/src/display.rs`: software display stack (`Surface`, `Rect`, `Damage`,
  `rgb`/blend), damage-tracked composition target; format-independent
  `0x00RRGGBB` pixels, conversion at presentation.
- `kernel/src/compositor.rs`: kernel-held compositor surface + lease (`claim`/
  holder/release), blit/blend/present operations, damage tracking, fixed screen
  geometry; no window-manager stacking policy.
- `kernel/src/user_graphics.rs`: owner-bound, generation-tagged client surface
  registry (`Handle(u64)`), bounded quotas (`MAX_SURFACES`, `MAX_PER_OWNER`,
  pixel budgets, max dimensions), share/revoke, damage wait/wake integration.
- `kernel/src/graphics_abi.rs`: **backend-neutral contract definitions only**
  (`ABI_VERSION=1`, `PixelFormat`, `SurfaceId/FenceId/OutputId`, `DisplayMode`,
  `PresentRequest`, `GraphicsError`, `Renderer`/`DisplayDriver` traits,
  `SoftwareRenderer`). Comment states GFX-01 defines seam without migrating
  compositor; existing display/compositor/virtio_gpu remain authoritative.
- `kernel/src/graphics.rs`: shared `Color` type/packing only.
- `kernel/src/virtio_gpu.rs`: virtio-gpu 2D multi-scanout path (resource create/
  attach/transfer/flush/scanout), synchronous control queue, bounded VIRGL/3D
  lifecycle probes behind feature gates; `present()`/`present_rect()`; device
  presence check. No general hotplug/rebind lifecycle beyond current checks.
- `kernel/src/terminal.rs` / `kernel/src/font.rs`: terminal/display text path.
- `kernel/src/syscall.rs`: graphics syscalls are concrete numbered operations
  (98-121, 200-202, 207, plus display/power/diagnostic neighbors) dispatched to
  compositor/user_graphics/display functions; `ABI_NEGOTIATE` (243) is a
  separate generic SDK contract negotiation (`libwoven::abi` descriptor), not a
  graphics-specific capability/feature-negotiation ABI.

### Userspace-side

- `libwoven/src/lib.rs`: safe wrappers around raw syscalls (`graphics_surface_*`,
  compositor blit/blend/present/info/scale/share/damage/region calls), `Canvas`/
  surface helpers, `abi` module for SDK contract negotiation.
- `libwoven/src/graphics.rs` (module in libwoven): software rendering helpers /
  drawing primitives used by apps.
- `libwoven/src/ui.rs`, `libwoven/src/desktop_services.rs`, `libwoven/src/gui_protocol.rs`:
  UI controls/layout and shell/client protocol support.
- `apps/woven-shell/src/main.rs`: compositor/window policy owner (stacking,
  focus, desktop/session behavior) using kernel lease + shared surfaces.
- First-party GUI apps (`woven-files`, `woven-terminal`, `woven-settings`, etc.)
  consume shared UI/graphics wrappers.

### Current ABI / object model reality (relevant to proposed G1)

- Existing syscall surface is functional but operation-specific (not a unified
  versioned graphics request/response object ABI). Handles are mostly raw `u64`
  surface handles with kernel-side owner/generation checks in `user_graphics`.
- There is no unified graphics device manager object model exposed as G1-style
  device/context/queue/fence/buffer/GPU-address-space ABI. Fences/completion are
  not a general graphics submission ABI; synchronization exists in other kernel
  subsystems (async/block/net/event primitives) but not as the graphics contract
  proposed.
- `graphics_abi.rs` traits are an internal seam candidate; they are not wired to
  syscalls/process-isolated drivers and do not by themselves satisfy G1 ABI,
  security, or qualification gates.

## Dependency/risk map for any future G1 work

1. **Gate/legal prerequisite:** define G1 in roadmap/stage-status/coordination as
   an authorized, bounded increment with explicit acceptance gates; resolve/accept
   G0 entry criteria or record a governed exception (owner decision required).
2. **ABI compatibility risk:** existing syscalls 98+ are in active use by
   libwoven/apps/shell. Any G1 ABI must preserve or version-bridge them.
3. **Trust-boundary risk:** do not widen microkernel trusted computing base by
   moving renderer/policy into kernel; keep driver isolation/capability model.
4. **Display/presentation risk:** current desktop qualification already red on
   reference mismatch/interaction timeout; G1 work must not mask regressions.
5. **Hardware risk:** native GPU/panel timing and same-port physical mouse remain
   unqualified; QEMU evidence cannot be promoted to physical support.
6. **Concurrency/lifecycle risk:** user_graphics/compositor/woven_input paths
   rely on lock ordering, generation checks, and release-on-exit; new objects
   must follow same discipline.

## Proposed minimal G1 decomposition (docs-only recommendation)

Only after governance/coordination defines G1:

- **G1-docs/gate**: add roadmap/stage-status/coordination entries defining G1
  scope, non-goals, and acceptance evidence (this report is input, not that gate).
- **G1.1a**: document/confirm object ownership & trust-boundary map (kernel vs
  userspace service) without code moves.
- **G1.1b**: introduce a *versioned graphics ABI document* that maps existing
  syscalls/capabilities to stable IDs and reserves extension space; no breaking
  renumbering.
- **G1.1c**: unify diagnostics (`graphics status` / existing markers) around
  real measured values.
- Defer hardware DMA/GPU VM/native acceleration claims until prerequisites and
  qualification environments exist.

## Commands/evidence used by this discovery pass

- File inspection: `docs/stage-status.md`, `docs/agent-coordination.md`,
  `docs/master-development-roadmap.md`, `docs/graphics/*`,
  `docs/release-qualification/*`, `kernel/src/{display,compositor,user_graphics,
  graphics_abi,graphics,virtio_gpu,syscall,main}.rs`, `libwoven/src/{lib,abi}.rs`.
- Evidence inspected: `D:\WovenHat-OS-output\g0-acceptance-ec20ebd1-20261206`
  (`desktop-std-1/result.json`, `desktop-std-4/result.json`,
  `reference-comparison.json`, `reconnect-1.log` tail, `gpu-recovery-1.log` tail).
- No build/test commands run.

## Explicit non-claims

- No G1 feature implemented.
- No G0/G1 gate passed/closed by this document.
- No physical GPU, native desktop qualification, or security sign-off claimed.
