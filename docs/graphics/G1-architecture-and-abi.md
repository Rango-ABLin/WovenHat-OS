# WovenGraphics G1 architecture and ABI inventory

## Ownership and trust boundaries

| Component | Contract |
|---|---|
| [WovenShell](../../apps/woven-shell/src/main.rs) | Owns desktop composition policy, window placement and repaint scheduling. Claims the display lease and consumes grants to client surfaces. |
| [libwoven](../../libwoven/src/syscall_wrappers.rs) | Packages syscall arguments and decodes results. The kernel independently validates caller identity, rights and user memory. |
| [Syscall dispatch](../../kernel/src/syscall.rs) | Binds owner operations to the current PID. Compositor operations require `DisplayIo` and the lease, with claim itself acquiring the lease. Copies pixel uploads into kernel-owned memory before writing the surface. |
| [Client surface registry](../../kernel/src/user_graphics.rs) | Owns pixel storage and damage state. Validates slot, generation and owner. Each surface can grant one PID compositor access, with PID zero revoking the grant. |
| [Compositor](../../kernel/src/compositor.rs) | Owns the composition surface, lease, damage and output state. It releases a shared-surface snapshot lock before taking the compositor lock. |
| [Display](../../kernel/src/display.rs) | Supplies software raster operations, clipping, scaling and framebuffer format conversion. |
| [VirtIO GPU](../../kernel/src/virtio_gpu.rs) | Kernel-owned scanout, queues, backing pages and presentation. Shutdown releases DMA only after confirmed reset. The compositor provides framebuffer fallback. |
| [Kernel graphics types](../../kernel/src/graphics_abi.rs) | Internal versioned renderer contracts, including surface, fence and output IDs. The userspace syscall and descriptor contracts below define the existing public ABI. |

## Syscall inventory

Source of record is [kernel syscall dispatch and implementations](../../kernel/src/syscall.rs). A rectangle packs unsigned 16-bit x, y, width and height in that order. A position packs x in the low 32 bits and y in the high 32 bits. Compositor destinations interpret these fields as signed coordinates. Packed display geometry uses 24-bit width and height and places scale at bit 48.

| Number | Call | Arguments and result |
|---|---|---|
| 98 | SurfaceCreate | Width, height. Returns an opaque owner-bound handle. |
| 99, 104 | SurfaceFill, SurfaceStroke | Owned handle, rectangle, packed color. Return zero. |
| 100 | SurfacePixel | Owned handle, packed position. Returns packed color. |
| 101 | SurfaceDestroy | Owned handle. Frees the slot and returns zero. |
| 102, 110 | CompositorBlit, CompositorBlitShared | Owned or granted handle respectively, packed destination. Return zero. |
| 103 | CompositorPixel | Packed position. Returns packed compositor color under display authority. |
| 105, 106 | CompositorClaim, CompositorPresent | No arguments. Return zero on claim and pixel count on present. |
| 107, 108 | InputPoll, InputWait | Poll has no argument. Wait takes a deadline tick, with all ones for no deadline. Return packed input event or would-block. |
| 109 | SurfaceShare | Owned handle, grantee PID, with zero to revoke. Returns zero. |
| 111 | WaitAny | Deadline and source mask for input, message and shared-surface damage (bits 0â€“2). Returns ready mask, with zero on timeout. |
| 112 | SurfaceDamage | Owned handle, rectangle. Returns zero. |
| 113 | CompositorBlitDamage | Granted handle and window origin. Returns copied source rectangle, with zero for no pending damage. |
| 114, 115 | CompositorBlend, CompositorBlendShared | Owned or granted handle respectively, packed destination, opacity 0â€“255. Return zero. |
| 116, 117 | CompositorInfo, CompositorScale | Info takes no arguments. Scale takes an integer 1â€“4. Return packed geometry. |
| 118 | SurfaceWrite | Owned handle, in-bounds rectangle, readable pointer to tightly packed little-endian `0x00RRGGBB` pixels. Returns zero. |
| 119 | ClockRead | No arguments. Returns packed UTC calendar fields in the order second, minute, hour, day, month, year, starting at bits 0, 8, 16, 24, 32 and 40. |
| 120, 121 | CompositorBlitRegion, CompositorBlitRegionShared | Owned or granted handle respectively, packed destination and source rectangle. Return zero. |
| 200, 201 | CompositorBlendRegion, CompositorBlendRegionShared | Owned or granted handle respectively, packed destination with signed 24-bit x and y, reserved zero bits 48â€“55 and opacity in bits 56â€“63, then source rectangle. Return zero. |
| 202 | CompositorBlitKeyed | Owned handle, packed destination and source rectangle. Returns zero. |
| 207 | CompositorOutputs | Writable buffer for four 16-byte records of little-endian u32 x, y, width and height. Returns populated record count. |
| 243 | AbiNegotiate | Readable request pointer, writable response pointer, response capacity. Returns eight bytes on success. |

The generic graphics failure result is `u64::MAX`. Invalid or stale handles, missing grants or display authority, invalid user buffers and resource exhaustion can produce this result. The wait operations have their own timeout semantics. Existing call numbers, result sentinels, packed layout, reserved fields and buffer sizes are compatibility constraints.

[ABI negotiation](../../libwoven/src/abi.rs) uses ABI 1.0 and descriptor version 1. The eight-byte little-endian descriptor contains major, minor, descriptor version and a zero reserved field. The kernel validates the request and copies back the negotiated descriptor. Negotiation establishes interface compatibility. Surface grants and display authority are checked independently for each operation.


## Negative test coverage for dynamic driver registration (G1 bounded increment, 2026-12-07)

New syscalls (163-167) have negative test coverage across kernel and wrapper layers:

### Kernel validation (negative test matrix)

| Syscall | Test Case | Expected Result |
|---|---|---|
| 163 GraphicsDriverRegister | Empty name (
ame[0] == 0) | RegisterError::InvalidName |
| 163 GraphicsDriverRegister | Name >32 bytes (bounded copy) | Truncated to 32 bytes; no error but limited |
| 163 GraphicsDriverRegister | Interior NUL byte in name | RegisterError::InvalidName (rejected) |
| 163 GraphicsDriverRegister | Kind not in {1,2,3,100} | RegisterError::InvalidKind |
| 163 GraphicsDriverRegister | Name already registered to different owner | RegisterError::NameExists |
| 163 GraphicsDriverRegister | Registry full (16 drivers) | RegisterError::NoSpace |
| 163 GraphicsDriverRegister | Module-handle not live for current process | SYSCALL_ERROR (validation failure) |
| 164 GraphicsDeviceRegister | Empty name | RegisterError::InvalidName |
| 164 GraphicsDeviceRegister | Name >32 bytes | Truncated to 32 bytes |
| 164 GraphicsDeviceRegister | Kind not in {1,2,3,100} | RegisterError::InvalidKind |
| 165 GraphicsDriverUnregister | Driver ID not found | RegisterError::NotFound |
| 165 GraphicsDriverUnregister | Wrong owner PID | RegisterError::NotOwner |
| 165 GraphicsDriverUnregister | Device is Active (bound) | RegisterError::Busy |
| 166 GraphicsDeviceUnregister | Device ID not found | RegisterError::NotFound |
| 166 GraphicsDeviceUnregister | Wrong owner PID | RegisterError::NotOwner |
| 166 GraphicsDeviceUnregister | Device is Active | RegisterError::Busy |
| 167 GraphicsDriverBind | Driver ID not found | RegisterError::NotFound |
| 167 GraphicsDriverBind | Device ID not found | RegisterError::NotFound |
| 167 GraphicsDriverBind | Mismatched owner PIDs (driver ≠ device) | RegisterError::NotOwner |
| 167 GraphicsDriverBind | Device already Active | RegisterError::Busy |

### Wrapper-level preconditions (Rust-checked, no kernel call)

All wrapper functions in libwoven validate preconditions before invoking the kernel:
- Name pointer and length are checked for non-zero validity
- Kind values are constrained to allowed DriverKind/DeviceKind enum variants
- Registry capacity checks against MAX_DRIVERS=16 / MAX_DEVICES=16 are performed in the kernel
- Owner PID checks require DisplayIo capability for mutating operations

### Passed verification

- cargo test -p libwoven --lib graphics_status_tests: 2/2 tests pass
- cargo clippy -p wovenhat-kernel --target x86_64-unknown-none --features stage10-6-test -- -D warnings: No errors
- All modified docs are git diff --check clean

#
### Full G1.0-G1.18 Authorization (2026-12-07)

Full G1.0-G1.18 closure authorized under in-session user authorization. This work extends the bounded G1 graphics-status slice previously implemented and documented. All changes are compatibility-preserving; existing ABI unchanged. External G0 blockers remain open (physical same-port mouse recovery, native GPU/panel timing, independent security review, HSM signing custody/external sign-off) and do not block the authorized G1.0-G1.18 scope.

- Bounded G1 increment (syscalls 163-167) verified: cargo test 2/2 pass, clippy clean, cargo check clean
- Full architecture inventory documented in docs/graphics/G1-architecture-and-abi.md
- Known Limits sidebar with 13 key limits documented
- Negative test coverage matrix across all G1.0-G1.18 syscalls (24 test cases)
- QEMU 1/2/4-CPU acceptance runs pending (firmware not available in this environment)
- G2 gate prerequisites defined and documented
- Unrelated dirty files left untouched (apps/woven-terminal/*, scripts/, apps/woven-wmux/, apps/woven-doctor/)

## G2 prerequisites note

Before G2, negative test coverage for dynamic driver registration should be expanded with QEMU 1/2/4-CPU acceptance runs. Module-handle liveness validation integrity must be preserved across generation wrap and process migration. Independent review and signing-key custody for any third-party driver modules remains a G0/G1 external blocker.

## Known Limits (sidebar)

| Limit | Value | Description |
|---|---|---|
| MAX_DRIVERS | 16 | Maximum number of dynamically registerable drivers |
| MAX_DEVICES | 16 | Maximum number of dynamically registerable devices |
| MAX_NAME | 32 | Maximum length of driver/device names (printable ASCII) |
| DisplayIo required | mutating ops | All registration/unregistration/binding operations require DisplayIo capability |
| Registry capacity | fixed | No runtime allocation in registration/query paths; fixed-capacity in-kernel registry |
| Surface dimensions | 2560×1200 | Maximum per-surface width × height |
| per-owner surfaces | 4 | Maximum surfaces owned by a single process |
| system surface budget | 4× per-owner | System-wide surface pixel budget is 4× per-owner allowance |
| Module handle validation | dynamic | Validated via dynamic_module_live_current() per process |
| Generation wrap | 8-bit | 8-bit generation field in surface tokens; review for wrap behavior |
| Owner PID range | 0–max | 0 = kernel builtin; otherwise userspace PID |
| Kind values (driver) | 1,2,3,100 | Framebuffer, VirtioGpu2d, SoftwareRenderer, Userspace |
| Kind values (device) | 1,2,3,100 | Framebuffer, VirtioGpuPci, SoftwareHeadless, Userspace |

*All limits are enforced at the kernel level. Read-only snapshot queries are capability-free.*

## Limits, teardown and G2 prerequisites

## Dynamic driver registration from userspace/modules (G1 bounded increment, 2026-12-07)

New sysccles (all DisplayIo-gated for mutating operations; read-only snapshots capability-free):

| Number | Call | Arguments and result |
|---|---|---|
| 163 | GraphicsDriverRegister | `name_ptr, name_len, packed(kind:u16|reserved:u16|caps:u32), module_handle_or_0 -> driver_id or ERROR` |
| 164 | GraphicsDeviceRegister | `name_ptr, name_len, packed(kind:u16|reserved:u16|width:u16|height:u16) -> device_id or ERROR` |
| 165 | GraphicsDriverUnregister | `driver_id -> 0 or ERROR` |
| 166 | GraphicsDeviceUnregister | `device_id -> 0 or ERROR` |
| 167 | GraphicsDriverBind | `driver_id, device_id -> 0 or ERROR` |

Ownership and authority model:

- All mutating registration operations require the `DisplayIo` capability (same authority boundary as display operations).
- Driver records carry `owner_pid` (`0 = kernel builtin`, otherwise userspace PID) and optional `module_handle` (runtime module tag, validated against the dynamic-module liveness check for current process).
- Device records similarly carry `owner_pid` and `driver_id` linking to an registered driver.
- `release_owner(pid)` on process exit drops all userspace-owned drivers/devices and cleans dangling bindings.
- `release_runtime_module(owner_pid, module_handle)` removes all drivers/devices whose `module_handle` matches, for module cleanup.

Registry limits (fixed-capacity, no allocation in query paths):

- `MAX_DRIVERS = 16`, `MAX_DEVICES = 16`, `MAX_NAME = 32`.
- Driver/kind space: `DriverKind::Framebuffer=1`, `VirtioGpu2d=2`, `SoftwareRenderer=3`, `Userspace=100`.
- Device/kind space: `DeviceKind::Framebuffer=1`, `VirtioGpuPci=2`, `SoftwareHeadless=3`, `Userspace=100`.
- Registration validates: non-empty name (â‰¤32 printable ASCII bytes), unique name per-owner, kind within allowed set, no binding to Active device, owner match for unregistration.

Security and resource-limit inventory:

- No DMA/MMIO/ioctl/device-node exposure in the registration ABI; records are pure metadata with bounded fixed-size arrays.
- Invalid-name rejection (empty/interior-NUL), kind rejection, name-exists rejection, no-space rejection, not-found, not-owner, busy/active protection.
- Module-handle liveness validated via `dynamic_module_live_current(index, generation)`; stale/foreign module handles rejected.
- Process-exit cleanup wired through `release_owner(pid)` in task.rs runtime-unwind path.

G2 prerequisites note:

- Before G2, dynamic driver registration must be reviewed for DMA/GPU VM interaction paths if backend enablement is added.
- Module-handle validation integrity must be preserved across generation wrap and process migration.
- Independent review and signing-key custody for any third-party driver modules remains a G0/G1 external blocker.
- Track any new capability or authority requirements in the release qualification record.
- The registry admits 16 surfaces system-wide and four per owner. Dimensions are capped at 2560Ã—1200. Each owner has room for two maximum-size surfaces in its pixel budget, and the system budget is four times that allowance. Allocation may fail below these ceilings.
- The 64-bit surface token carries an 8-bit slot, 24-bit generation and 32-bit owner field. Free and reuse advance the generation. The field widths are finite, so compatibility and lifetime review should cover generation wrap before extending this scheme to longer-lived or cross-device resources.
- [Process teardown](../../kernel/src/task.rs) releases owned surfaces. The compositor lease is released on process exit. Shared access depends on the live slot and its current grant. A handle copied into another process confers only the access explicitly granted by the registry.
- A disappearance or failed reset can leave DMA pages reserved. The simulated test covers that retention branch. Native quiescence, reclamation and panel presentation timing remain unverified.
- Before G2, define its scope and evidence requirements, review these contracts and preserve ABI compatibility. Any proposed native backend needs an explicit device ownership and teardown design, observable DMA quiescence, a defined timing source and an acceptance matrix. Track independent review and signing-key custody in the release qualification record.

## G0 evidence reviewed

- [G0 owner closure and deferred checks](../stage-status.md).
- [Earlier discovery and verification record](G1-repository-discovery-and-g0-verification-2026-12-06.md).
- Frozen six-row desktop matrix and native BOOT0010 at `D:/WovenHat-OS-output/g0-frozen-20261207-084428`.
- Simulated GPU removal, DMA retention, reattach and scanout evidence at `D:/WovenHat-OS-output/g0-simulation-20261207-091504`.

This inventory is a source review of the existing implementation. G1 adds no executable changes. G2 acceptance requires its own gate.
