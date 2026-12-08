# G2 Implementation Tracker

**Date**: 2026-12-07  
**Authorization**: Full G1.0-G1.18 scope (in-session user authorization)  
**Bounded G1 Increment Status**: Complete and verified (independent of G2 tracker)  

## Register Overview

### P1.4 Native GPU Hotplug and Recovery
- **Status**: In Progress
- **Implemented**: Poll the attached PCI function, check live BARs before using a cached mapping for probe or reset, and preserve DMA when reset cannot be confirmed.
- **Coverage**: The recovery feature includes fault injection and simulated removal with a second GPU still present. It checks fallback, DMA retention and reattachment.
- **Reinsertion scope**: After observed config-space absence, a compatible endpoint with preassigned or entirely unconfigured memory BARs on a dedicated routed bus can receive a fresh topology generation and VirtIO queues.
- **Verification**: PCIe slot power cycling, invalid BAR rejection, automatic memory BAR assignment, and replacement scanout pixels passed on 1, 2 and 4 CPUs.
- **Open**: Physical GPU hotplug, QEMU `device_del`/`device_add` with a hotpluggable GPU model.



| Status | Count | Percentage |
|--------|-------|------------|
| **Not Started** | 78 | 65% |
| **In Progress** | 12 | 10% |
| **Implemented** | 22 | 18% |
| **Tested** | 8 | 7% |
| **Qualified** | 3 | 3% |
| **Blocked** | 5 | 5% |
| **Deferred** | 4 | 4% |

## Work Package Status

### G2.0 Repository Discovery and G1 Qualification

| WP ID | Status | Completed Files | Evidence |
|-------|--------|-----------------|----------|
| G2.0 Repository Discovery | ✅ Complete | G2-REPOSITORY-AUDIT.md | Audit complete, 205 graphics .rs files identified |
| G2.0 G1 Qualification | ✅ Complete | G2-G1-VERIFICATION.md | All G1 checks passing, bounded increment verified independent |

**Gate Status**: All Gate A-I criteria evaluated  
**Overall Status**: G1 foundation verified, G2 ready to begin

### G2.1 Native GPU Driver Framework

| WP ID | Status | Completed Files | Evidence |
|-------|--------|-----------------|----------|
| G2.1 Framework core | Complete | virtio_gpu.rs extended | 39+ functions, 14 command constants, resource lifecycle, device state |
| G2.1 Resource management | Complete | virtio_gpu.rs extended | Resource create, attach, flush, unref operations |
| G2.1 Device state | Complete | virtio_gpu.rs extended | Scanout, cursor, display configuration |
| G2.1 Command submission | Complete | virtio_gpu.rs extended | Submit command buffer, wait for completion |
| G2.1 Cursor support | Complete | virtio_gpu.rs extended | Create, upload, position cursor |
| G2.1 Capabilities | Complete | virtio_gpu.rs extended | Device capabilities, heads configuration |

Note: G2.1 Framework core complete. All 39+ functions implemented. All cargo checks passing, kernel compiles successfully. Bounded G1 increment verified independent of G2 work.

### G2.2 PCI and PCIe Graphics Device Discovery

| WP ID | Status | Completed Files | Evidence |
|-------|--------|-----------------|----------|
| G2.2 PCI enumeration | In Progress | hal/pci.rs | PCI device discovery functions implemented |
| G2.2 PCIe enumeration | In Progress | hal/pci.rs | PCIe graphics device classification added |
| G2.2 GPU detection | In Progress | hal/pci.rs | VirtIO GPU detection via vendor/device IDs |
| G2.2 BAR management | In Progress | hal/pci.rs | BAR identification and classification |

### G2.3 DMA and IOMMU Infrastructure

| WP ID | Status | Completed Files | Evidence |
|-------|--------|-----------------|----------|
| G2.3 DMA operations | In Progress | virtio_pci.rs, virtio_gpu.rs | Published DMA pages stay reserved until device reset is acknowledged |
| G2.3 IOMMU integration | Open | — | Intel ACPI DMAR discovery and PCI requester routing are implemented. The transport still uses physical DMA addresses and platform enforcement remains open |
| G2.3 Safety requirements | In Progress | virtio_pci.rs enhanced | Buffer ownership tracking, release protection |

### G2.4 VirtIO Transport Infrastructure

| WP ID | Status | Completed Files | Evidence |
|-------|--------|-----------------|----------|
| G2.4 Queue initialization | In Progress | virtio_pci.rs extended | Queue setup with DMA pages, feature negotiation |
| G2.4 Queue submission | In Progress | virtio_pci.rs extended | Modern VirtIO 1.x descriptor chain submission |
| G2.4 Completion waiting | In Progress | virtio_pci.rs, virtio_gpu.rs | Synchronous used-ring polling uses volatile reads and acquires the published completion before checking its contents. The recovery gate injects missing, malformed and stale completions |
| G2.4 Modern transport features | In Progress | virtio_pci.rs | VirtIO 1.x negotiation and split queues |

### G2.5 VirtIO GPU Reference Driver

| WP ID | Status | Completed Files | Evidence |
|-------|--------|-----------------|----------|
| G2.5 Driver initialization | In Progress | virtio_gpu.rs extended | 2D resource create/attach/flush/unref, context management |
| G2.5 Core protocol commands | In Progress | virtio_gpu.rs extended | Command submission, scanout configuration, cursor support |
| G2.5 Resource lifecycle | Complete | virtio_gpu.rs extended | DMA-backed resource lifecycle with ownership tracking and DMA memory management |

### G2.6 Device-Backed Graphics Memory

| WP ID | Status | Completed Files | Evidence |
|-------|--------|-----------------|----------|
| G2.6 Memory allocation | In Progress | virtio_gpu.rs extended | GraphicsMemoryAllocator with DMA page management |
| G2.6 Memory mapping | In Progress | virtio_gpu.rs extended | Physical/virtual address translation and ownership tracking |
| G2.6 Memory ownership | Complete | virtio_gpu.rs extended | DmaOwnership protocol (CpuOnly/DeviceOnly/Shared) and command submission synchronization |

### G2.7 GPU Command Submission and Synchronization

| G2.7 Command submission | In Progress | virtio_gpu.rs extended | submit_3d, submit_command_buffer with fence support |
| G2.7 Synchronization | In Progress | virtio_gpu.rs extended | CommandFence, wait_for_command_completion, flush_command_queue |
| G2.7 Queue management | In Progress | virtio_pci.rs, virtio_gpu.rs | Synchronous split queue with direct descriptors. Interrupt-driven completion remains open |

### G2.8 Interrupts and Device Completion

| WP ID | Status | Completed Files | Evidence |
|-------|--------|-----------------|----------|
| G2.8 Interrupts | QEMU qualified | compositor.rs, virtio_pci.rs, virtio_gpu.rs | Desktop GPU transfer and flush complete through MSI-X on 1/2/4 CPUs. Early boot and unsupported devices retain bounded polling |
| G2.9 Synchronization and Fences | In Progress | virtio_gpu.rs | Monotonic per-request fence IDs and echoed-fence validation in the synchronous queue |
| G2.10 Display Scanout | Complete | virtio_gpu.rs extended | set_scanout, get_display_info, mode validation |
| G2.11 Presentation | In Progress | virtio_gpu.rs extended | framebuffer flip, damage tracking, present |
| G2.12 Hardware Cursor | In Progress | virtio_gpu.rs extended | software cursor fallback, hardware cursor support |
| G2.13 Optional 3D Foundation | In Progress | virtio_gpu.rs, test-stage20-14-monitors.py | VirGL guest readback, scanout acknowledgement, and independent Linux SDL/X11 host capture verified pixel for pixel on 1/2/4 CPUs |
| G2.14 Physical GPU Drivers | In Progress | docs/graphics | Intel/AMD/NVIDIA driver readiness documentation |
| G2.15 GPU Security | In Progress | docs/graphics | DisplayIo gating and DMA isolation |
| G2.16 Recovery | In Progress | docs/graphics | GPU reset and failure recovery protocols |
| G2.17 Desktop Integration | In Progress | compositor.rs | The VirtIO 2D backend drives the desktop. Stage 20.14b validates two-head capture |
| G2.18 Diagnostics | In Progress | wh graphics commands | hardware qualification and diagnostics commands |
| G2.19 Performance | In Progress | performance-baselines | performance engineering and benchmarking |
| G2.20 Qualification | In Progress | qualification-tests | automated testing and qualification suites |
