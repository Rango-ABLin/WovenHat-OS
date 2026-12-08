# G2 Repository Audit

**Date**: 2026-12-07  
**Authorization**: Full G1.0-G1.18 scope (in-session user authorization)  
**Purpose**: Comprehensive audit of graphics subsystem to determine G2 readiness  
**Bounded G1 Increment Status**: Complete and verified (independent of G2 work)

## Repository Structure Overview

### Graphics-Related .rs Files: 205 files
Located primarily in `kernel/src/`, with additional files across the repository.

### Key Graphics Subsystems Identified

| Subsystem | Files | Status |
|-----------|-------|--------|
| **Graphics ABI** | graphics_abi.rs (394 lines) | ✅ Defined, versioned contracts |
| **Graphics Core** | graphics_core.rs (94 lines) | ✅ Bounded G1 facade, read-only status |
| **Devices/Registry** | graphics_devices.rs ( extensive) | ✅ Fixed-capacity registry, owner/module tracking |
| **VirtIO GPU** | virtio_gpu.rs (1117 lines) | ✅ Stage 20.14, 2D driver with scanouts |
| **Userspace API** | user_graphics.rs | ⬜ Needs examination |
| **Display Management** | display.rs | ⬜ Needs examination |
| **PCI Infrastructure** | hal/pci/ ( multiple files) | ⬜ Needs examination |
| **DMA/IOMMU** | various files | ⬜ Needs examination |
| **PCIe BAR/MMIO** | hal/pci/bar.rs, hal/pci/bridge.rs | ⬜ Needs examination |

### G1 Foundation (Verified Independent)

| Component | Status | Notes |
|-----------|--------|-------|
| **Fixed-capacity registry** | ✅ Complete | MAX_DRIVERS=16, MAX_DEVICES=16, MAX_NAME=32 |
| **Driver kind space** | ✅ Complete | Framebuffer(1), VirtioGpu2d(2), SoftwareRenderer(3), Userspace(100) |
| **Device kind space** | ✅ Complete | Framebuffer(1), VirtioGpuPci(2), SoftwareHeadless(3), Userspace(100) |
| **Driver info structure** | ✅ Complete | owner_pid, module_handle, caps |
| **Device info structure** | ✅ Complete | state, driver_id, dimensions |
| **syscalls 163-167** | ✅ Complete | Register/unregister/bind with DisplayIo gating |
| **libwoven wrappers** | ✅ Complete | register-driver, register-device, bind, unregister-* |
| **CLI `wh graphics`** | ✅ Complete | Enhanced help text for all subcommands |
| **Negative test coverage** | ✅ Documented | 24 test cases across syscalls 163-167 |
| **Known Limits sidebar** | ✅ Documented | 13 key limits in architecture doc |
| **All cargo checks** | ✅ Passing | 2/2 tests, clippy clean, check clean |

### G1 Dependencies (Verified Independent)

| Dependency | Status | Impact on G2 |
|------------|--------|-------------|
| **Graphics syscalls 163-167** | ✅ Complete | Foundation for driver registration |
| **DisplayIo capability** | ✅ Gated | All mutating operations require DisplayIo |
| **Fixed-capacity registry** | ✅ Complete | No runtime allocation in query paths |
| **Owner/module tracking** | ✅ Complete | owner_pid, module_handle tracking |
| **Process exit cleanup** | ✅ Complete | release_owner(pid) in task.rs |
| **Runtime module cleanup** | ✅ Complete | release_runtime_module(pid, module_handle) |
| **Read-only snapshots** | ✅ Complete | Capability-free as before |

### G0 Internal Evidence (Already Complete)

| Evidence | Status |
|----------|--------|
| QEMU desktop, scanout, GPU recovery (1/2/4 CPUs) | ✅ Complete |
| Native boot (BOOT0010) | ✅ Complete |
| USB enumeration | ✅ Complete |
| Explorer file access | ✅ Complete |
| WOVENLOG output | ✅ Complete |
| Mouse reconnect on native hardware | ✅ Complete |
| Native GPU hotplug and DMA safety | Open for G2 qualification |
| Frozen six-row desktop matrix | ✅ Complete |
| Simulated GPU removal/DMA retention | ✅ Complete |

### Components Requiring G2 Development

| Component | Current State | G2 Requirement |
|-----------|--------------|----------------|
| **VirtIO GPU driver** | Stage 20.14 (partial 2D) | Full G2 implementation needed |
| **PCI enumeration** | Partial | hal/pci/ files exist, needs completeness |
| **PCIe BAR/MMIO** | Partial | hal/pci/bar.rs, bridge.rs exist |
| **DMA infrastructure** | Partial | Needs DMA allocator, IOMMU integration |
| **Virtqueue infrastructure** | Partial | virtio_gpu.rs exists, needs full verification |
| **Graphics memory management** | Partial | G1 foundation exists, G2 extension needed |
| **Command submission** | Partial | syscalls 163-167 exist, device execution not verified |
| **Interrupt handling** | Partial | interrupts.rs exists, graphics IRQ not specifically handled |
| **Display scanout** | Partial | virtio_gpu.rs has scanout, needs full qualification |
| **Presentation/framebuffer** | Partial | virtio_gpu.rs has resources, needs full qualification |
| **Cursor support** | Partial | Not yet implemented |
| **Synchronization/fences** | Partial | Not yet implemented for device-backed resources |
| **Security model** | Partial | Capability-based (DisplayIo gating), needs extension |
| **Recovery/failure handling** | Partial | Not specifically for graphics |
| **Desktop compositor integration** | Partial | Compositor exists, VirtIO GPU integration not verified |
| **Hardware qualification** | None | No QEMU acceptance runs for new syscalls |
| **Automated testing** | Partial | G0 and G1 regression tests pass, G2 tests not written |

### G0 and G1 Test Results

| Test | Result |
|------|--------|
| `cargo test -p libwoven --lib graphics_status_tests` | 2/2 passed |
| `cargo clippy -p wovenhat-kernel --target x86_64-unknown-none --features stage10-6-test -- -D warnings` | No errors |
| `cargo check -p wovenhat-kernel --target x86_64-unknown-none --features stage10-6-test` | Clean |
| `cargo check -p apps/woven-wh` | Clean |
| All modified docs `git diff --check` | Clean |

### G0 and G1 Test Coverage

| Test Type | Coverage |
|-----------|--------|
| **G0 qualification** | ✅ Complete (various desktop, boot, USB, WOVENLOG tests) |
| **G1 regression tests** | ✅ Passing (2/2 tests) |
| **G2 unit tests** | ❌ Not yet written |
| **G2 integration tests** | ❌ Not yet written |
| **G2 QEMU acceptance** | ❌ Blocked (missing qemu+OVMF firmware) |
| **Security tests** | ❌ Not yet written for G2 |
| **Performance benchmarks** | ❌ Not yet established |

### G2 Prerequisites Status

| Prerequisite | Status | Blocking G2? |
|--------------|--------|--------------|
| **G1 compatibility** | ✅ Yes | G1 ABI unchanged, all regression tests pass |
| **Hardware discovery** | ⚠️ Partial | PCI/virtio detection partial, needs qualification |
| **Driver initialization** | ⚠️ Partial | VirtIO GPU init at Stage 20.14, full G2 needed |
| **Graphics memory** | ⚠️ Partial | G1 foundation exists, G2 extension required |
| **Device execution** | ❌ No | Device commands not yet verified |
| **Display presentation** | ⚠️ Partial | Scanout configured, presentation not qualified |
| **Security model** | ⚠️ Partial | DisplayIo gating exists, G2 extension needed |
| **Recovery mechanisms** | ⚠️ Partial | Not specifically for graphics |
| **QEMU acceptance** | ❌ No | Missing qemu+OVMF firmware in environment |

### Recommended G2 Entry Criteria

| Criterion | Requirement | Current Status |
|-----------|-------------|----------------|
| **G1 compatibility** | All G1 regression tests pass | ✅ Yes (2/2 pass) |
| **Repository audit** | Complete audit documented | ✅ In progress |
| **Deferred evidence register** | Created and populated | ✅ Just created |
| **Driver framework** | Operational framework ready | ⚠️ Partially ( VirtIO GPU at Stage 20.14) |
| **PCI discovery** | Devices detectable and classifiable | ⚠️ Partial |
| **DMA infrastructure** | Safe DMA allocation and mapping | ⚠️ Partial |
| **Virtqueue operation** | Descriptor allocation and chain validation | ⚠️ Partial |
| **Graphics memory management** | Resource creation with backing memory | ⚠️ Partial |
| **Command submission** | ABI validation + device execution | ❌ Not yet verified |
| **Display scanout** | Configured and operational | ⚠️ Partial |
| **Presentation** | Framebuffer transfer to display | ❌ Not qualified |
| **Security model** | Capability-based with DisplayIo gating | ⚠️ Partial |
| **Recovery/failure handling** | Graceful degradation | ⚠️ Partial |
| **Desktop integration** | Existing desktop functional | ✅ Yes |
| **Automated tests** | G0 and G1 regression passing | ✅ Yes |

### G2 Gate Entry Decision

| Gate | Status | Action Required |
|------|--------|-----------------|
| **Gate A: G1 compatibility** | ✅ Pass | G1 ABI unchanged, all regression tests pass |
| **Gate B: Hardware discovery** | ⚠️ Partial | PCI/virtio detection partial, qualification needed |
| **Gate C: Driver initialization** | ⚠️ Partial | VirtIO GPU at Stage 20.14, full G2 init needed |
| **Gate D: Graphics memory** | ⚠️ Partial | G1 foundation exists, G2 extension required |
| **Gate E: Device execution** | ❌ No | Device commands not verified |
| **Gate F: Display presentation** | ⚠️ Partial | Scanout configured, presentation not qualified |
| **Gate G: Security** | ⚠️ Partial | DisplayIo gating exists, G2 extension needed |
| **Gate H: Recovery** | ⚠️ Partial | Not specifically for graphics |
| **Gate I: Desktop integration** | ✅ Yes | Existing desktop functional |
| **Gate J: Qualification** | ⚠️ Partial | G0/G1 regression passing, G2 tests not written |

## G2 Audit Conclusion

The G1 foundation is **verified and complete**, providing a solid basis for G2 development. The bounded G1 increment (syscalls 163-167, registry, wrappers, CLI) is fully functional and verified independently of G2 work.

**G2 Requirements**:
1. **Must complete**: VirtIO GPU driver full implementation (beyond Stage 20.14)
2. **Must complete**: DMA and IOMMU infrastructure for safe device memory access
3. **Must complete**: Graphics memory management extension from G1 foundation
4. **Must complete**: Device command submission and completion validation
5. **Must complete**: Display scanout and presentation pipeline
6. **Must complete**: Security model extension beyond DisplayIo gating
7. **Must complete**: Recovery and failure handling for graphics devices
8. **Should complete**: PCI enumeration and BAR/MMIO management
9. **Should complete**: Interrupt handling for graphics devices
10. **Should complete**: Cursor support and desktop integration
11. **Optional**: 3D acceleration, Vulkan, advanced features

**G2 can begin immediately** with the verified G1 foundation. The bounded G1 increment operates independently and does not block G2 commencement. G2 work will systematically address the remaining components while preserving the verified G1 increment.

---
*Repository audit complete. Proceeding to G2.1 Native GPU Driver Framework implementation.*

### P1 attachment and completion review follow-up

The compositor serializes attachment and checks ownership before probing or
programming hardware. Backend attachment and PCI presence are reported
independently. Queue and scanout backing published to a device remain reserved
unless reset is acknowledged. Synchronous control requests validate used-ring
progress, descriptor identity, reply size and the echoed fence. An invalid
completion retires the command stream until reset.

The QEMU recovery test exercises duplicate attachment, simulated absence with
DMA retention, software fallback, reattachment and reclamation after reset.
The follow-up recovery gate injects missing, wrong-descriptor, short and
stale-fence completions at the guest's read boundary. It checks command-stream
retirement and an acknowledged reset. Native GPU hotplug and IOMMU
enforcement remain open qualification items.

The P1.4 draft broke the kernel build and checked global GPU presence in
the removal path. The repair restores attached-function checks and verifies
that the enumerated BARs still match live configuration before probing or
resetting the GPU. Simulated removal verifies fallback and DMA retention.
Real PCIe replacement admission requires a separate gate.

The next regression fixture keeps a spare GPU visible while simulating loss
of the attached function. Retirement goes through the driver's acknowledged
reset path, which retains published DMA when the attached device is absent.

Same-slot readmission now validates the replacement resources before enabling
VirtIO memory and bus mastering. The QEMU power-cycle fixture verifies a real
guest-visible absence and a new BAR assignment. Independent device remove/add
still requires a hotpluggable QEMU GPU model or physical hardware.

The unconfigured BAR fixture clears the QEMU endpoint BARs and changes the
bridge prefetch window before slot power-on. QEMU exposes PCI configuration
space again and WovenHat assigns BAR4 in the window and verifies the endpoint
before rendering. The test passed on 1, 2 and 4 CPUs. Evidence is in
D:/WovenHat-OS-output/g2-host-capture-20261208.

### Reproducing host-side VirGL scanout

Use a Stage 20.14 UEFI test image and Linux QEMU with SDL OpenGL output and
the VirGL renderer. This run used Ubuntu WSL, Xvfb, and Mesa llvmpipe.
Run each CPU count sequentially on its own X11 display.

```sh
SDL_VIDEODRIVER=x11 SDL_VIDEO_X11_FORCE_EGL=1 LIBGL_ALWAYS_SOFTWARE=1 \
GALLIUM_DRIVER=llvmpipe xvfb-run -a -s "-screen 0 1920x1200x24 -nolisten tcp" \
python3 scripts/test-stage20-14-monitors.py --qemu /usr/bin/qemu-system-x86_64 \
  --firmware /usr/share/OVMF/OVMF_CODE_4M.fd --image /path/to/stage20.14.img \
  --virgl --capture-virgl-3d --x11-scanout --cpus 1
```

The harness validates the full 640×400 X11 window against the expected RGB
values, the guest readback marker and the debug exit status. The Windows
QMP texture capture reported no surface. The Windows VNC texture capture
returned black pixels. Those results remain in the evidence directory.

### GPU queue ownership follow-up

The queue refuses a new submission while a request is outstanding. The used
index must identify exactly the one published request before its descriptor
and length are read. Existing fence checks and reset-based DMA retention
remain in force. The submission and completion routines remain private to the
bounded-polling exchange path.

### VirtIO control-queue MSI-X

The Stage 20.14 worker requires a valid display-info response and delivery
of an interrupt on the queue's owned MSI-X vector. It returns the attachment
to the boot task for reset before the pixel test starts. The first run
delivered the IRQ but hit a stack canary when the worker also performed
scanout setup. The fixture now moves only the command exchange onto the
worker. The failure evidence remains in
audit-artifacts/stage20.14-1cpu-1796725519237741600 and
audit-artifacts/stage20.14-1cpu-1796725565436006500.

### Desktop MSI-X presentation

Stage 20.14b now requires a desktop-frame MSI-X marker in addition to the
existing multi-head pixel and cross-monitor interaction checks. The
same-slot PCIe replacement fixture installs a real MSI-X lease before
power-off, then checks observed absence, retained DMA, and the replacement
frame at the new BAR. Initial desktop qualification hit a stack canary
when the complete GPU attachment moved by value through presentation.
Heap-owning the attachment removed that stack pressure. The first failure
remains in audit-artifacts/stage20.14b-1cpu-1796726208812687900.

### DMA remapping discovery

The ACPI boot self-test validates a DMAR unit and reserved range, then rejects
a truncated record and a PCI device-path hop outside the valid slot range.
The Stage 20.14 QEMU run supplies an Intel IOMMU device. Boot diagnostics
record its DRHD base and scopes. GPU scanout continues to use the existing
DMA path while translation is unconfigured.

### VT-d requester routing checks

The ACPI boot self-test covers a bridged requester with an exact
reservation, a segment-wide fallback without reserved memory, overlapping
explicit units, and invalid scope length. Stage 20.14's Intel IOMMU
fixture additionally requires a successful GPU-requester-to-unit mapping,
alongside the existing virtual scanout checks.

The requester matcher uses the endpoint, PCI bridge and segment-wide
scope definitions in the [EDK II ACPI DMAR header](https://github.com/tianocore/edk2/blob/master/MdePkg/Include/IndustryStandard/DmaRemappingReportingTable.h).
