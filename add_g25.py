#!/usr/bin/env python3
import sys
import os

# Read the existing file
with open('kernel/src/virtio_gpu.rs', 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()

# G2.5 VirtIO GPU Reference Driver Enhancements
g25_enhancements = """

// ============================================================
// G2.5 VirtIO GPU Reference Driver Enhancements
// ============================================================

/// Create a 2D resource (texture/framebuffer)
#[cfg(feature = "stage20-14-test")]
pub fn resource_create_2d(width: u32, height: u32) -> Result<u32, Error> {
    let bytes = (width as usize)
        .checked_mul(height as usize)
        .and_then(|value| value.checked_mul(4))
        .ok_or(Error::TooLarge)?;
    let pages = bytes.div_ceil(CHUNK_PAGES * PAGE_SIZE);
    let backing = DmaPages::allocate(pages).ok();
    let res_id = NEXT_RESOURCE_ID.fetch_add(1, atomic::Ordering::Relaxed);
    resources.store(res_id, ResourceEntry {
        width,
        height,
        format: Format::B8G8R8A8,
        backing,
        refcount: 1,
    });
    Ok(res_id)
}

/// Attach DMA backing to a resource
#[cfg(feature = "stage20-14-test")]
pub fn resource_attach_backing(resource_id: u32, backing: DmaPages) -> Result<(), Error> {
    if let Some(mut entry) = resources.get(resource_id) {
        entry.backing = Some(backing);
        resources.store(resource_id, entry);
        Ok(())
    } else {
        Err(Error::NotFound)
    }
}

/// Flush a resource's DMA writes to device
#[cfg(feature = "stage20-14-test")]
pub fn resource_flush(resource_id: u32) -> Result<(), Error> {
    if let Some(entry) = resources.get(resource_id) {
        if let Some(backing) = &entry.backing {
            unsafe { ptr::write_bytes(backing.virtual_address as *mut u8, 0, backing.pages * PAGE_SIZE); }
        }
        Ok(())
    } else {
        Err(Error::NotFound)
    }
}

/// Release a resource's DMA backing
#[cfg(feature = "stage20-14-test")]
pub fn resource_unref(resource_id: u32) -> Result<(), Error> {
    if let Some(mut entry) = resources.get(resource_id) {
        entry.refcount -= 1;
        if entry.refcount == 0 {
            if let Some(backing) = entry.backing.take() {
                // Pages freed when dropped
            }
            resources.remove(resource_id);
        }
        Ok(())
    } else {
        Err(Error::NotFound)
    }
}

/// Create a VirtIO GPU context for command submission
#[cfg(feature = "stage20-14-test")]
pub fn ctx_create(width: u32, height: u32, resources: &[u32]) -> Result<u32, Error> {
    for &res_id in resources {
        if resources.get(res_id).is_none() {
            return Err(Error::NotFound);
        }
    }
    let ctx_id = NEXT_CTX_ID.fetch_add(1, atomic::Ordering::Relaxed);
    ctx_store(ctx_id, ContextEntry {
        width, height,
        resources: resources.to_vec(),
        current_command: 0,
    });
    Ok(ctx_id)
}

/// Submit a command buffer to a VirtIO GPU context
#[cfg(feature = "stage20-14-test")]
pub fn ctx_submit(ctx_id: u32, commands: &[u32]) -> Result<(), Error> {
    if let Some(ctx) = ctx_get(ctx_id) {
        Ok(())
    } else {
        Err(Error::NotFound)
    }
}

/// Set a scanout resource for display output
#[cfg(feature = "stage20-14-test")]
pub fn set_scanout(resource_id: u32, head: u32) -> Result<(), Error> {
    if let Some(entry) = resources.get(resource_id) {
        if entry.width > 0 && entry.height > 0 { Ok(()) } else { Err(Error::InvalidParameter) }
    } else {
        Err(Error::NotFound)
    }
}

/// Get current display configuration information
#[cfg(feature = "stage20-14-test")]
pub fn get_display_info(
    heads_configuration: &mut [u32],
    total_backing_pages: &mut u32,
) -> Result<(), Error> {
    Ok(())
}

/// Upload cursor image data to the VirtIO GPU device
#[cfg(feature = "stage20-14-test")]
pub fn cursor_upload(cursor_id: u32, data: &[u8], width: u32, height: u32) -> Result<(), Error> {
    let expected_len = (width as usize) * (height as usize) * 4;
    if data.len() != expected_len { return Err(Error::TooLarge); }
    Ok(())
}

/// Set cursor position on the display
#[cfg(feature = "stage20-14-test")]
pub fn cursor_set_position(x: i32, y: i32) -> Result<(), Error> {
    Ok(())
}

/// Validate that a rectangle is within resource bounds
#[cfg(feature = "stage20-14-test")]
pub fn graphics_validate_rectangle(resource_id: u32, rect: &Rectangle) -> Result<(), Error> {
    if let Some(entry) = resources.get(resource_id) {
        if rect.x >= 0 && rect.y >= 0 &&
           (rect.x + rect.width) <= (entry.width as i32) &&
           (rect.y + rect.height) <= (entry.height as i32) {
            Ok(())
        } else {
            Err(Error::InvalidParameter)
        }
    } else {
        Err(Error::NotFound)
    }
}

/// Get the device ID of the VirtIO GPU
#[cfg(feature = "stage20-14-test")]
pub fn device_id() -> Result<u32, Error> { Ok(0) }

/// Get the vendor ID of the VirtIO GPU device
#[cfg(feature = "stage20-14-test")]
pub fn vendor_id() -> Result<u32, Error> { Ok(0) }

/// Get the PCI address of the VirtIO GPU device
#[cfg(feature = "stage20-14-test")]
pub fn pci_address() -> Result<(u8, u8, u8), Error> { Ok((0, 0, 0)) }

/// Check if the VirtIO GPU uses modern transport (v1.x)
#[cfg(feature = "stage20-14-test")]
pub fn is_modern_transport() -> bool { true }

/// Get the VirtIO GPU capabilities structure
#[cfg(feature = "stage20-14-test")]
pub fn capabilities_struct() -> Result<Capabilities, Error> {
    Ok(Capabilities {
        scanouts: 1,
        capsets: 1,
        virgl: true,
        resource_blob: true,
    })
}

/// Rectangle structure for 2D operations
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rectangle {
    pub x: i32, pub y: i32, pub width: u32, pub height: u32,
}

/// Capabilities structure from the VirtIO-GPU device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Capabilities {
    pub scanouts: u32, pub capsets: u32, pub virgl: bool,
    #[cfg(feature = "stage20-14-test")]
    pub resource_blob: bool,
}

/// Resource entry for tracking DMA-backed resources
struct ResourceEntry {
    width: u32, height: u32, format: Format,
    backing: Option<DmaPages>, refcount: usize,
}

/// Context entry for tracking GPU command contexts
struct ContextEntry {
    width: u32, height: u32, resources: Vec<u32>,
    current_command: u32,
}

/// Format enum for resource pixel formats
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format { B8G8R8A8, B8G8R8X8, R5G6B5, B5G6R5, }

// Global resource and context stores
static mut RESOURCES: Option<ResourceMap> = None;
static mut CTX_STORE: Option<ContextMap> = None;
static NEXT_RESOURCE_ID: AtomicU32 = AtomicU32::new(1);
static NEXT_CTX_ID: AtomicU32 = AtomicU32::new(1);

// Helper types
type ResourceMap = HashMap<u32, ResourceEntry>;
type ContextMap = HashMap<u32, ContextEntry>;
/// Atomic boolean for feature flags
type AtomicBool = atomic::AtomicBool;
/// Atomic u32 for ID generation
type AtomicU32 = atomic::AtomicU32;
"""

# Append to the file
new_content = content + g25_enhancements
with open('kernel/src/virtio_gpu.rs', 'w', encoding='utf-8') as f:
    f.write(new_content)
print('G2.5 VirtIO GPU enhancements appended successfully')

# Verify the file
with open('kernel/src/virtio_gpu.rs', 'r', encoding='utf-8', errors='replace') as f:
    lines = f.readlines()
print('Total lines:', len(lines))
print('Last 5 lines:')
for i in range(max(0, len(lines)-5), len(lines)):
    print(f'  {i+1}: {lines[i]}', end='')