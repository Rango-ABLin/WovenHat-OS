# G1 full implementation gap analysis (patch plan, NOT implemented)

Date: 2026-12-07
Status: ANALYSIS ONLY. Full G1 implementation is **not started** because repo
governance blocks it: G0/G1 entry not qualified (`docs/stage-status.md`), G1 is
not an authorized roadmap/gate in `docs/master-development-roadmap.md`, and
coordination/ownership is not assigned for G1 code work.

## 0. Hard blockers before any G1 code patch

- Owner must record G1 as an authorized bounded stage/gate (roadmap + stage-status
  + agent-coordination) with acceptance evidence requirements.
- G0 external blockers remain open (physical same-port mouse recovery, native
  GPU/panel timing, independent security review, HSM signing custody/external
  sign-off). Desktop QEMU matrix is now green on patched harness (2026-12-07
  evidence listed in stage-status) but that does not clear external G0 blockers.
- Do not claim G1 complete/qualified without real tests/evidence.

## 1. What exists (actual code)

- Kernel display/composition primitives: `kernel/src/display.rs` (Surface/Damage/
  Rect/rgb/blend), `kernel/src/compositor.rs` (lease, blit/blend/present, fixed
  geometry), `kernel/src/user_graphics.rs` (owner+generation handles, quotas,
  sharing, damage waiters, cleanup), `kernel/src/graphics.rs` (Color only).
- Internal seam contracts (not wired as public ABI): `kernel/src/graphics_abi.rs`
  (`ABI_VERSION=1`, PixelFormat, SurfaceId/FenceId/OutputId, DisplayMode,
  PresentRequest, Renderer/DisplayDriver traits, SoftwareRenderer).
- VirtIO GPU 2D scanout path: `kernel/src/virtio_gpu.rs` (resource/scanout/
  transfer/flush/present_rect, VIRGL lifecycle probes under feature gates).
- Syscall ABI (operation-specific): graphics syscalls 98-121, 200-202, 207;
  `ABI_NEGOTIATE` 243 is generic SDK descriptor negotiation (`libwoven/src/abi.rs`,
  kernel `sys_abi_negotiate`), not graphics capability negotiation.
- Userspace wrappers: `libwoven/src/lib.rs` (`GraphicsSurface`, compositor
  blit/blend/present/info/scale/outputs/share/damage/wait, raw syscall wrappers).
- Shell owns window policy; kernel owns lease/surfaces/input routing primitives.

## 2. G1.0-G1.18 delta (full program)

| G1 item | Existing | Missing for "full G1" | Patch shape |
|---|---|---|---|
| G1.0 discovery/G0 verify | Docs report added 2026-12-06 | Keep updated with 2026-12-07 desktop PASS | docs only |
| G1.1 unified graphics subsystem | Scattered modules | Explicit graphics core module boundary/object table; no duplicate stacks | add `kernel/src/graphics_core.rs` facade/docs, re-export/wire existing modules; no behavior change |
| G1.2 versioned graphics ABI | Generic ABI_NEGOTIATE + fixed syscall numbers | Graphics-specific version/capability negotiation, stable request/response structs, validation tests | add `graphics_abi_v2` contract + new syscall `GraphicsAbiQuery`/extend ABI_NEGOTIATE payload type; keep old syscalls |
| G1.3 device manager | VirtIO probe + framebuffer fallback | Unified device registry/enumeration/state/capabilities | kernel graphics device registry wrapping virtio_gpu/framebuffer/software; expose query syscall |
| G1.4 driver abstraction | traits in graphics_abi.rs only | Real backend registration/selection and isolated driver boundary | implement trait adapters for software/framebuffer/virtio; keep in-kernel until isolation exists |
| G1.5 graphics memory | user_graphics buffers/surfaces + quotas | Typed buffer objects, usage flags, domains, export/import semantics, accounting API | extend registry with buffer object metadata; preserve existing surface ABI |
| G1.6 GPU VM/DMA foundation | virtio DMA pages limited | GPU address-space abstraction, DMA safety checks, IOMMU hooks | interfaces + stubs returning unsupported where absent; no unsafe DMA enablement |
| G1.7 contexts | implicit per-process surface ownership/lease | explicit context objects/quotas/lifecycle | add context registry keyed by owner/generation |
| G1.8 command submission | direct surface/compositor ops | validated command descriptors/queue/dispatch path | introduce software command queue + minimal NOP/CLEAR/FILL/BLIT/PRESENT; route through validation |
| G1.9 synchronization | damage wait/event-style waits | fence objects, wait/query/timeout/cancel semantics | add fence registry; software backend signals immediately but through fence API |
| G1.10 scheduler | direct execution | bounded submission queue/fairness/accounting hooks | minimal FIFO scheduler over software queue |
| G1.11 display management | compositor info/outputs/mode-ish internals | display object model/enumeration/mode query/set errors | expose read-only display enumeration/mode info; explicit unsupported for mode set |
| G1.12 framebuffer/surface/present | exists | unified framebuffer object API, format/stride validation | adapter layer over existing present path |
| G1.13 security/isolation | generation checks, quotas, lease, capability model | formal threat model, handle-type checks for new objects, fuzz targets | tests + docs + validation hardening |
| G1.14 libwhgfx | libwoven wrappers exist | coherent graphics API module name/surface + errors + examples | add `libwoven::graphics_abi`/`libwoven::whgfx` facade wrapping existing calls; don't break old names |
| G1.15 software backend | display/user_graphics software path | explicit backend object implementing command/fence/present path | SoftwareBackend adapter using existing Surface/Renderer |
| G1.16 diagnostics/telemetry | limited counters/frame metrics | graphics ABI/device/context/queue/fence/memory stats | extend SystemStatus or add GraphicsStatus syscall + serial markers |
| G1.17 desktop/app integration | shell/apps use existing ABI | optional migration to new wrappers | keep compatibility; migrate only after tests |
| G1.18 tests/qualification | many graphics tests exist | ABI/handle/fuzz/stress/negative/security matrix for new objects | host + target + QEMU 1/2/4 CPU evidence |

## 3. Minimum safe code patch set (if owner authorizes G1-docs+scaffold)

Not applied. Smallest non-breaking sequence:
1. Docs/gate registration (roadmap/stage-status/coordination) for G1 scaffold only.
2. Add `kernel/src/graphics_core.rs` read-only facade + `GraphicsStatus` snapshot struct (no new syscall yet) and unit tests.
3. Add `sys_graphics_status` syscall with new reserved number only after ABI doc/update; return fixed-size validated record.
4. Add `libwoven` wrapper + `wh graphics status` command using real syscall data.
5. Add negative tests (bad pointer/capacity/handle) and QEMU marker.

## 4. Why full patch is not applied now

Applying "full G1" now would violate AGENTS gate/order rules, create unqualified
ABI/security surface area, and risk regressions in accepted graphics/shell paths.
The correct next action is owner authorization of a bounded G1 increment; then
patch incrementally with evidence.
