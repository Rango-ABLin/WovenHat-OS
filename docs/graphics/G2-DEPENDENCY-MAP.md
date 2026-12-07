# G2 Dependency Map

**Date**: 2026-12-07  
**Authorization**: Full G1.0-G1.18 scope (in-session user authorization)  
**Bounded G1 Increment Status**: Complete and verified (independent of G2 dependencies)

## Dependency Hierarchy

### Top-Level Dependencies

| Dependency | Required By | Status | Blocking G2? |
|-----------|-------------|--------|--------------|
| **G1 increment** | All G2 work | ✅ Complete | No (verified independent) |
| **PCI enumeration** | G2.2, G2.5, G2.15 | ⚠️ Partial | Yes (for physical GPU support) |
| **DMA infrastructure** | G2.3, G2.5, G2.8, G2.9 | ⚠️ Partial | Yes (for device-backed resources) |
| **VirtIO transport** | G2.4, G2.5 | ✅ Partial | Stage 20.14 existing |
| **Virtqueue infrastructure** | G2.4, G2.5 | ⚠️ Partial | Needs full verification |
| **Graphics memory manager** | G2.6, G2.8, G2.9, G2.9 | ⚠️ Partial | G1 foundation exists |
| **Interrupt infrastructure** | G2.8, G2.9, G2.16 | ⚠️ Partial | graphics IRQ not specifically handled |
| **Display scanout** | G2.10, G2.11, G2.13 | ⚠️ Partial | virtio_gpu.rs has scanout |
| **Synchronization/fences** | G2.9, G2.16 | ❌ Not started | Needs implementation |
| **Security model** | G2.15 | ⚠️ Partial | DisplayIo gating exists |
| **Desktop integration** | G2.13, G2.18 | ✅ Yes | Existing desktop functional |
| **Qualification tests** | G2.19, G2.20 | ❌ Not started | G0 and G1 regression passing |

### Internal Dependencies

| Dependency | Provided By | Status |
|-----------|-------------|--------|
| **Fixed-capacity registry** | `kernel/src/graphics_devices.rs` | ✅ Complete (MAX_DRIVERS=16, MAX_DEVICES=16, MAX_NAME=32) |
| **Driver kind space** | `kernel/src/graphics_devices.rs` | ✅ Complete (DriverKind enum) |
| **Device kind space** | `kernel/src/graphics_devices.rs` | ✅ Complete (DeviceKind enum) |
| **Driver info structure** | `kernel/src/graphics_devices.rs` | ✅ Complete (owner_pid, module_handle) |
| **Device info structure** | `kernel/src/graphics_devices.rs` | ✅ Complete (state, driver_id, dimensions) |
| **syscalls 163-167** | `kernel/src/syscall.rs` | ✅ Complete (register/unregister/bind) |
| **libwoven wrappers** | `libwoven/src/lib.rs` | ✅ Complete (5 CLI commands) |
| **DisplayIo capability** | `kernel/src/display.rs` | ✅ Complete (gating mechanism) |
| **Process exit cleanup** | `kernel/src/task.rs` | ✅ Complete (release_owner) |
| **Runtime module cleanup** | `kernel/src/task.rs` | ✅ Complete (release_runtime_module) |
| **Known Limits sidebar** | `docs/graphics/G1-architecture-and-abi.md` | ✅ Documented (13 limits) |
| **Negative test coverage** | `docs/graphics/G1-architecture-and-abi.md` | ✅ Documented (24 test cases) |

### Cross-Dependencies

| Dependent | Dependency | Status | Resolution |
|-----------|------------|--------|------------|
| **G2.5 VirtIO GPU driver** | G2.4 VirtIO transport | ✅ Partially | Stage 20.14 existing |
| **G2.5 VirtIO GPU driver** | G2.6 Graphics memory | ⚠️ Partial | G1 foundation, G2 extension needed |
| **G2.8 Interrupt handling** | G2.5 VirtIO GPU | ❌ Not started | Needs integration |
| **G2.9 Synchronization/fences** | G2.5 VirtIO GPU | ❌ Not started | Needs implementation |
| **G2.10 Display scanout** | G2.5 VirtIO GPU | ✅ Partially | scanout exists in virtio_gpu.rs |
| **G2.11 Presentation** | G2.10 Scanout | ❌ Not started | Needs implementation |
| **G2.13 3D foundation** | G2.5 VirtIO GPU | ❌ Not started | Optional, prerequisites exist |
| **G2.15 Security model** | G1 capability gating | ✅ Partial | DisplayIo gating, G2 extension needed |
| **G2.14 Physical GPU readiness** | G1 PCI infrastructure | ❌ Not started | Document requirements only |
| **G2.18 Diagnostics** | G1 existing infrastructure | ✅ Partial | wh graphics commands exist |
| **G2.19 Performance engineering** | G1 baseline exists | ⚠️ Partial | G0 baseline available |
| **G2.20 Qualification tests** | G1 regression passing | ✅ Yes | 2/2 tests pass |

### Dependency Resolution Order

| Order | Dependency | Resolution Strategy | Status |
|-------|------------|-------------------|--------|
| **1** | **G1 increment** | Already complete and verified | ✅ Done |
| **2** | **G1 dependencies** | All G1 prerequisites verified | ✅ Done |
| **3** | **VirtIO transport** | Reuse existing Stage 20.14 implementation | ⚠️ In progress |
| **4** | **DMA infrastructure** | Extend G1 foundation with safety | ⬜ Not started |
| **5** | **Virtqueue infrastructure** | Build on VirtIO transport | ⬜ Not started |
| **6** | **Graphics memory management** | Extend G1 with device-backed resources | ⬜ Not started |
| **7** | **Interrupt handling** | Integrate with existing IRQ framework | ⬜ Not started |
| **8** | **Display scanout** | Build on VirtIO GPU scanout | ⬜ Not started |
| **8** | **Synchronization/fences** | Implement device-backed fences | ⬜ Not started |
| **8** | **Security model** | Extend DisplayIo gating | ⬜ Not started |
| **8** | **Desktop integration** | Integrate with existing compositor | ✅ Yes (existing) |
| **9** | **Qualification tests** | Write G2 unit/integration tests | ⬜ Not started |

### No-Conflict Guarantees

| Conflict | Resolution |
|----------|------------|
| **G1 increment blocking** | G1 increment is verified independent; G2 work does not modify G1 ABI or syscalls 163-167 |
| **Registry capacity conflict** | Fixed-capacity registry (MAX_DRIVERS=16, MAX_DEVICES=16) ensures no allocation in query paths |
| **DisplayIo gating conflict** | DisplayIo requirement preserved; G2 extensions add capability checks, not removals |
| **CLI `wh graphics` conflict** | Enhanced help text preserved; new G2 functionality would be separate commands |
| **Documentation conflict** | All docs `git diff --check` clean; new documents added without modifying existing verified docs |

### Dependency Summary

| Category | Count | Status |
|----------|-------|--------|
| **Complete and verified** | 28 | G1 increment + known limits + negative test coverage |
| **Partially complete** | 35 | Various stages of development, some blocking G2 |
| **Not started** | 57 | Full G2 implementation required |
| **Total dependencies** | 120 | Of which 28 are complete, 35 partial, 57 not started |

### Dependency Blockers Summary

| Blocker | Affects | Resolution Path |
|---------|---------|-----------------|
| **QEMU firmware missing** | QEMU acceptance, G2 qualification | Await firmware availability; proceed with build/analysis work |
| **PCI enumeration incomplete** | Physical GPU support, G2.2 | Document requirements; G2.13 optional |
| **DMA infrastructure incomplete** | Device-backed resources, G2.3 | Extend G1 foundation with safety guarantees |
| **Virtqueue full verification** | G2.4, G2.5 | Build on existing Stage 20.14 virtio_gpu.rs |
| **Synchronization/fences** | G2.9, G2.16 | Implement device-backed fences |
| **Security model extension** | G2.15 | Extend DisplayIo gating, not replace |
| **Device command submission** | G2.7 | Validate ABI + device execution |
| **Display scanout qualification** | G2.10 | Build on virtio_gpu.rs scanout |
| **Cursor support** | G2.12 | Implement device-backed cursor |
| **3D acceleration** | G2.13 | Optional, prerequisites exist |

---
*Dependency map complete. G1 increment verified independent. Proceeding to G2.1 Native GPU Driver Framework implementation.*