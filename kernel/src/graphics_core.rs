//! Bounded G1 graphics facade.
//!
//! This module does not replace existing graphics subsystems. It provides a
//! single read-only status surface over the real compositor/surface registries
//! so userspace can query graphics state without device control authority.

pub use crate::user_graphics::Stats as SurfaceStats;

/// Kernel-owned graphics status snapshot (G1 bounded ABI record source).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Status {
    pub abi_version: u16,
    pub reserved: u16,
    pub width: u32,
    pub height: u32,
    pub scale: u32,
    pub outputs: u32,
    pub active_output: u32,
    pub backend_kind: u32, // 0=uninitialized,1=framebuffer,2=virtio-gpu
    pub virtio_gpu_present: u8,
    pub compositor_initialized: u8,
    pub compositor_held: u8,
    pub reserved1: u8,
    pub lease_holder: u64,
    pub surface_count: u32,
    pub surface_owners: u32,
    pub shared_surfaces: u32,
    pub max_surfaces: u32,
    pub max_per_owner: u32,
    pub max_width: u32,
    pub max_height: u32,
    pub reserved2: u32,
    pub owner_pixel_budget: u64,
    pub system_pixel_budget: u64,
    pub pixels_in_use: u64,
    pub drivers_registered: u32,
    pub devices_registered: u32,
    pub devices_ready: u32,
    pub devices_active: u32,
    pub active_device_id: u32,
    pub active_driver_id: u32,
}

pub fn status() -> Status {
    let (w, h) = crate::compositor::dimensions().unwrap_or((0, 0));
    let scale = crate::compositor::scale().unwrap_or(0);
    let stats = crate::user_graphics::stats();
    #[cfg(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test"))]
    let virtio_gpu_present = crate::virtio_gpu::Gpu::device_present();
    #[cfg(not(any(not(feature = "qemu-test"), feature = "stage20-14-test", feature = "stage20-14b-test")))]
    let virtio_gpu_present = false;
    let gpu_attached = crate::compositor::frame_telemetry().capabilities
        & crate::compositor::FRAME_CAPABILITY_GPU_ATTACHED != 0;
    let backend_kind = if gpu_attached && w > 0 && h > 0 {
        2
    } else if w > 0 && h > 0 {
        1
    } else {
        0
    };
    let reg = crate::graphics_devices::stats();
    Status {
        abi_version: 2,
        reserved: 0,
        width: w,
        height: h,
        scale,
        outputs: if w > 0 { 1 } else { 0 },
        active_output: 0,
        backend_kind,
        virtio_gpu_present: u8::from(virtio_gpu_present),
        compositor_initialized: u8::from(w > 0 && h > 0),
        compositor_held: u8::from(crate::compositor::holder().is_some()),
        reserved1: 0,
        lease_holder: crate::compositor::holder().unwrap_or(0),
        surface_count: stats.surfaces_in_use,
        surface_owners: stats.owners_tracked,
        shared_surfaces: stats.shared_surfaces,
        max_surfaces: stats.max_surfaces,
        max_per_owner: stats.max_per_owner,
        max_width: stats.max_width,
        max_height: stats.max_height,
        reserved2: 0,
        owner_pixel_budget: stats.owner_pixel_budget,
        system_pixel_budget: stats.system_pixel_budget,
        pixels_in_use: stats.pixels_in_use,
        drivers_registered: reg.drivers_registered,
        devices_registered: reg.devices_registered,
        devices_ready: reg.devices_ready,
        devices_active: reg.devices_active,
        active_device_id: reg.active_device_id,
        active_driver_id: reg.active_driver_id,
    }
}
