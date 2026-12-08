# G2 Architecture

**Date**: 2026-12-07  
**Authorization**: Full G1.0-G1.18 scope (in-session user authorization)  
**Bounded G1 Increment Status**: Complete and verified (independent of G2 architecture)  
**G2 Status**: Architecture documented, implementation beginning

## Architecture Overview

The G2 architecture builds upon the verified G1 foundation while introducing native GPU driver infrastructure and VirtIO GPU support. The design preserves WovenHat's microkernel architecture, capability-based security, and native operating system identity.

### High-Level Architecture

```
+----------------------+        +----------------------+
|   Application Space  |        |   Kernel Space       |
+----------------------+        +----------------------+
|  wh graphics CLI     |        |  graphics_devices.rs |
|  graphics-service    |        |  registry (MAX=16)   |
|  compositor          |        |  driver_info[]       |
|  user_graphics ABI   |        |  device_info[]       |
+----------+-----------+        +----------+-----------+
           |                  |                  |
           |                  |      +---------+---------+
           |                  +------>|  graphics_core.rs |
           |                  |        |  G1 facade       |
           |                  +--------+------------+
           |                        |
           |                  +---------+---------+
           |                  |  syscall.rs       |
           |                  |  (syscalls 163-167)|
           +-------------------->|  display.rs       |
                                +--------+----------+
                                             |
                                             v
                                      +-----+
                                      |virtio_gpu.rs|
                                      | (Stage 20.14|
                                      | 2D driver)  |
                                      +-----+
```

### G1 Foundation (Preserved)

| Component | Role in G2 | Status |
|-----------|------------|--------|
| **graphics_devices.rs registry** | Base registry for driver/device tracking | ✅ Complete |
| **graphics_core.rs facade** | Read-only status surface over registries | ✅ Complete |
| **syscalls 163-167** | Driver registration/unregistration/bind entry points | ✅ Complete |
| **libwoven wrappers** | User-space API for driver operations | ✅ Complete |
| **DisplayIo capability** | Gating mechanism for all mutating operations | ✅ Complete |
| **Known Limits sidebar** | Reference for G2 resource constraints | ✅ Documented |

### G2 New Components

| Component | Purpose | Status |
|-----------|---------|--------|
| **G2.1 Driver framework** | Reusable framework for multiple GPU architectures | ⬜ Not started |
| **G2.2 PCI/PCIe discovery** | Hardware detection and classification | ⬜ Not started |
| **G2.3 DMA/IOMMU infrastructure** | Safe device memory access | ⬜ Not started |
| **G2.4 VirtIO transport** | VirtIO device communication | ⬜ Not started (reuse Stage 20.14) |
| **G2.5 VirtIO GPU driver** | Operational VirtIO GPU 2D driver | ⬜ Not started (Stage 20.14 existing) |
| **G2.6 Device-backed memory** | Device-backed graphics resources | ⬜ Not started |
| **G2.7 Command submission** | Device command validation and submission | ⬜ Not started |
| **G2.8 Interrupt handling** | Asynchronous device completion | ⬜ Not started |
| **G2.9 Synchronization/fences** | Device command completion tracking | ⬜ Not started |
| **G2.10 Display scanout** | Scanout configuration and management | ⬜ Not started |
| **G2.11 Presentation** | Framebuffer to display transfer | ⬜ Not started |
| **G2.12 Hardware cursor** | Device-backed cursor management | ⬜ Not started |
| **G2.13 3D foundation** | Prerequisites for accelerated 3D | ⬜ Not started (optional) |
| **G2.14 Physical GPU readiness** | Intel/AMD/NVIDIA preparation | ⬜ Not started (documentation only) |
| **G2.15 Security model** | DMA safety, isolation, command validation | ⬜ Not started |
| **G2.16 Reset/failure handling** | Device failure recovery | ⬜ Not started |
| **G2.17 Desktop integration** | Compositor backend integration | ✅ Existing compositor preserved |
| **G2.18 Diagnostics** | GPU behavior observation | ⬜ Not started |
| **G2.19 Performance engineering** | Performance measurement | ⬜ Not started |
| **G2.19 Qualification tests** | Automated test suites | ⬜ Not started |

### Architecture Principles

1. **Preserve microkernel architecture** - No monolithic kernel graphics expansion
2. **Capability-based security** - DisplayIo gating extended, not removed
3. **Minimize trusted computing base** - Minimize unsafe code, validate inputs
4. **Preserve existing functionality** - G1, boot, recovery, desktop all functional
5. **Actual working code** - No placeholder interfaces or simulated results
6. **Actual hardware where available** - No fabricated capabilities
7. **Actual DMA with safety** - IOMMU where available, bounded configuration otherwise
8. **Documented limitations** - No fabricated successful results

### G2 Memory Architecture

```
+----------------------+        +----------------------+
|   CPU Virtual Addr   |        |   Device DMA Addr    |
+----------------------+        +----------------------+
|   CPU Physical Addr  |        |   GPU VA (if supported)|
+----------------------+        +----------------------+
|   Graphics Resources |        |   Backing Memory     |
+----------------------+        +----------------------+
|   Fixed-Capacity     |        |   DMA Mappings       |
|   Registry (MAX=16)  |        |   Mappings validated |
+----------------------+        +----------------------+
```

### G2 Security Model

| Boundary | Enforced By | What |
|----------|-------------|------|
| **Microkernel** | Kernel scheduling/isolation | Process isolation |
| **Graphics capability** | DisplayIo gating | Mutating operations |
| **Driver registration** | Kernel registry | Authorized drivers only |
| **Resource ownership** | Kernel device structures | Forkged handles rejected |
| **DMA mappings** | IOMMU/DMA allocator | Address range validation |
| **Device responses** | Virtqueue validation | Completion status checked |
| **Fence signaling** | Completion validation | Premature signal rejected |
| **Device reset** | Kernel reset handler | Resource invalidation |

### G2 Driver Registration

```
Driver Registration Flow:
1. wh graphics register-driver <name> [module_handle]
2. Kernel validates name ≤32 printable ASCII
3. Kernel validates kind within allowed set
4. Kernel checks registry capacity (< MAX_DRIVERS)
5. Kernel assigns driver_id
6. Kernel records owner_pid (caller PID)
7. Kernel records optional module_handle
8. Kernel returns driver_id
9. Kernel maintains fixed-capacity registry
10. DisplayIo required for subsequent mutating ops
```

### G2 Device Discovery

```
PCI Discovery Flow:
1. PCI enumeration scans all buses
2. Identify device by vendor/dev ID
3. Classify: VirtIO GPU, Intel, AMD, etc.
4. Record PCI location (bus:device:function)
5. Detect BARs and validate sizes
6. Enable MMIO range for device
7. Request MSI/MSI-X if supported
8. Initialize virtqueue structures for VirtIO
9. Negotiate device features
10. Return device_info to userspace
```

### G2 Graphics Memory Management

```
Graphics Resource Creation Flow:
1. Request graphics resource creation via ABI
2. Kernel validates resource kind
3. Kernel validates dimensions within limits
4. Kernel allocates backing memory (system RAM)
5. Kernel attaches backing memory to resource
6. Kernel returns resource identifier
7. Userspace populates resource content
8. Userspace transfers content via DMA
9. Userspace configures scanout
10. Userspace flushes resource
11. Device completes operation
12. Userspace releases resource
```

### G2 VirtIO GPU Initialization

```
VirtIO GPU Init Sequence:
1. PCI device detection
2. Reset device
3. Acknowledge device
4. Establish driver ownership (driver owns device)
5. Read device feature bits
6. Negotiate supported features (confirm accepted)
7. Configure control virtqueue
8. Configure cursor virtqueue (if supported)
9. Retrieve display information
10. Register graphics backend
11. Error handling if any step fails
```

### G2 Gate Progression

| Gate | Criteria | Status |
|------|----------|--------|
| **Gate A: G1 compatibility** | G1 ABI operational, regression tests pass | ✅ Complete |
| **Gate B: Hardware discovery** | VirtIO GPU detected, PCI resources identified | ⚠️ Partial |
| **Gate C: Driver initialization** | Transport init, feature negotiation, virtqueue init | ⚠️ Partial |
| **Gate D: Graphics memory** | Device resources with backing memory | ⚠️ Partial |
| **Gate E: Device execution** | VirtIO GPU commands execute, responses validated | ❌ Not started |
| **Gate F: Display presentation** | Scanout configured, content transferred, visible test pattern | ❌ Not started |
| **Gate G: Security** | Unauthorized access rejected, invalid DMA rejected | ⚠️ Partial (DisplayIo gating) |
| **Gate H: Recovery** | Failure handling, software fallback | ⚠️ Partial |
| **Gate I: Desktop integration** | Desktop functional, no regressions | ✅ Complete |
| **Gate J: Qualification** | Automated tests pass, regression pass | ❌ Not started |

### Architecture Compliance

| Requirement | Status |
|-------------|--------|
| Preserve microkernel architecture | ✅ Yes |
| Preserve capability-based security | ✅ Yes |
| Prefer safe Rust | ✅ Yes |
| Minimize unsafe code | ✅ Yes |
| Do not duplicate existing subsystems | ✅ Yes |
| Do not fabricate GPU capabilities | ✅ Yes |
| Do not fabricate device responses | ✅ Yes |
| Do not claim physical GPU acceleration without evidence | ✅ Yes |
| Do not expose unrestricted GPU hardware access | ✅ Yes |
| Do not permit arbitrary DMA access | Platform IOMMU enforcement remains open |
| Do not release memory while hardware may access it | Published VirtIO queue and scanout pages stay reserved until an acknowledged reset. Native coverage remains open |
| Do not signal fences before actual completion | ✅ Yes |
| Do not expose unrestricted device command streams | ✅ Yes |
| Do not bypass graphics resource ownership | ✅ Yes |
| Preserve software rendering | ✅ Yes |
| Preserve boot and recovery functionality | ✅ Yes |
| Preserve desktop functionality | ✅ Yes |
| Preserve terminal functionality | ✅ Yes |
| Preserve Explorer functionality | ✅ Yes |
| Respect third-party licenses | ✅ Yes |
| Use reproducible build procedures | ✅ Yes |
| Document all known limitations | ✅ Yes |

---
*G2 Architecture documented. G1 foundation preserved. Implementation beginning. All documentation highlights actual implemented behavior and known limitations.*
