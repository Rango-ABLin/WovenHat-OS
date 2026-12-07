#!/usr/bin/env python3
import sys

# Read the existing file
with open('kernel/src/virtio_gpu.rs', 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()

# G2.6 Device-Backed Graphics Memory Enhancements
g26_enhancements = """

// ============================================================
// G2.6 Device-Backed Graphics Memory Enhancements
// ============================================================

/// Device-backed graphics memory allocator
/// 
/// Manages DMA-backed memory resources for the graphics subsystem.
/// Allocations are tracked by resource ID and can be shared between
/// the CPU and VirtIO-GPU device via the ownership protocol.
#[cfg(feature = "stage20-14-test")]
pub struct GraphicsMemoryAllocator {
    /// Next available resource ID
    next_id: u32,
    /// Map of resource ID to allocation info
    allocations: HashMap<u32, MemoryAllocation>,
}

/// A graphics memory allocation backed by DMA pages
#[cfg(feature = "stage20-14-test")]
pub struct MemoryAllocation {
    /// Resource ID for referencing this allocation
    pub resource_id: u32,
    /// Physical address of the allocation
    pub physical: u64,
    /// Virtual address of the allocation
    pub virtual_address: u64,
    /// Number of pages allocated
    pub pages: usize,
    /// Current ownership state
    pub ownership: DmaOwnership,
    /// Whether the allocation is still valid
    pub valid: bool,
}

/// DMA ownership state for memory allocations
#[cfg(feature = "stage20-14-test")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DmaOwnership {
    /// Owned by CPU, safe for CPU access only
    CpuOnly,
    /// Owned by device, safe for DMA access only
    DeviceOnly,
    /// Shared between CPU and device (requires quiescence protocol)
    Shared,
}

impl GraphicsMemoryAllocator {
    /// Create a new graphics memory allocator
    #[cfg(feature = "stage20-14-test")]
    pub fn new() -> Self {
        GraphicsMemoryAllocator {
            next_id: 1,
            allocations: HashMap::new(),
        }
    }

    /// Allocate graphics memory for a 2D resource
    /// 
    /// Allocates the specified number of DMA pages and returns a
    /// MemoryAllocation that can be referenced by resource ID.
    ///
    /// \param pages number of pages to allocate
    /// \returns MemoryAllocation with resource ID and addresses
    #[cfg(feature = "stage20-14-test")]
    pub fn allocate(&mut self, pages: usize) -> Result<MemoryAllocation, Error> {
        let backing = DmaPages::allocate(pages).ok_or(Error::DmaUnavailable)?;
        let physical = backing.physical;
        let virtual_address = paging::physical_memory_offset()
            .and_then(|offset| offset.checked_add(physical))
            .ok_or(Error::DmaUnavailable)?;

        // Zero the allocated memory
        unsafe {
            ptr::write_bytes(virtual_address as *mut u8, 0, pages * PAGE_SIZE);
        }

        let alloc_id = self.next_id;
        self.next_id += 1;

        let allocation = MemoryAllocation {
            resource_id: alloc_id,
            physical,
            virtual_address,
            pages,
            ownership: DmaOwnership::CpuOnly,
            valid: true,
        };

        self.allocations.insert(alloc_id, allocation);

        Ok(allocation)
    }

    /// Get a mutable reference to an allocation by resource ID
    ///
    /// \param resource_id the resource ID to look up
    /// \returns Option<&MemoryAllocation> or None if not found
    #[cfg(feature = "stage20-14-test")]
    pub fn get(&self, resource_id: u32) -> Option<&MemoryAllocation> {
        self.allocations.get(&resource_id)
    }

    /// Acquire device ownership for a memory allocation
    ///
    /// Transfers ownership from CPU to device. The device can now
    /// read/write the memory, and the CPU must not access it until
    /// ownership is released.
    ///
    /// \param resource_id the resource ID to transfer ownership for
    /// \returns true if ownership was transferred, false if not valid
    #[cfg(feature = "stage20-14-test")]
    pub fn acquire_device(&mut self, resource_id: u32) -> bool {
        if let Some alloc = self.allocations.get_mut(&resource_id) {
            if alloc.ownership == DmaOwnership::CpuOnly && alloc.valid {
                alloc.ownership = DmaOwnership::DeviceOnly;
                true
            } else {
                false
            }
        } else {
            false
        }
    }

    /// Release device ownership back to CPU
    ///
    /// Transfers ownership from device back to CPU. The CPU can now
    /// read/write the memory, and the device must not access it until
    /// ownership is re-acquired.
    ///
    /// \param resource_id the resource ID to release ownership for
    /// \returns true if ownership was released, false if not in device state
    #[cfg(feature = "stage20-14-test")]
    pub fn release_device(&mut self, resource_id: u32) -> bool {
        if let Some alloc = self.allocations.get_mut(&resource_id) {
            if alloc.ownership == DmaOwnership::DeviceOnly && alloc.valid {
                alloc.ownership = DmaOwnership::CpuOnly;
                true
            } else {
                false
            }
        } else {
            false
        }
    }

    /// Validate that a memory allocation is in an acceptable state
    ///
    /// \param resource_id the resource ID to validate
    /// \returns true if the allocation is valid and accessible
    #[cfg(feature = "stage20-14-test")]
    pub fn validate_allocation(resource_id: u32) -> bool {
        self.allocations.get(resource_id)
            .map_or(false, |a| a.valid && a.ownership != DmaOwnership::DeviceOnly || a.pages > 0)
    }

    /// Release a memory allocation and return pages to the allocator
    ///
    /// \param resource_id the resource ID to release
    /// \returns Ok if successful, Error if allocation not found
    #[cfg(feature = "stage20-14-test")]
    pub fn release(&mut self, resource_id: u32) -> Result<(), Error> {
        if let Some alloc = self.allocations.remove(&resource_id) {
            // Pages are implicitly freed when Dropped
            // (DmaPagesDrop impl handles this)
            Ok(())
        } else {
            Err(Error::NotFound)
        }
    }
}

/// Global graphics memory allocator instance
#[cfg(feature = "stage20-14-test")]
static mut GRAPHICS_MEMORY_ALLOCATOR: Option<GraphicsMemoryAllocator> = None;

/// Initialize the global graphics memory allocator
#[cfg(feature = "stage20-14-test")]
pub fn graphics_memory_init() {
    unsafe {
        GRAPHICS_MEMORY_ALLOCATOR = Some(GraphicsMemoryAllocator::new());
    }
}

/// Get the global graphics memory allocator
#[cfg(feature = "stage20-14-test")]
pub fn graphics_memory() -> &'static GraphicsMemoryAllocator {
    unsafe { GRAPHICS_MEMORY_ALLOCATOR.as_ref().unwrap() }
}

// Convenience functions for common memory operations

/// Allocate graphics memory for a 2D resource
///
/// \param width width in pixels
/// \param height height in pixels
/// \returns MemoryAllocation or Error
#[cfg(feature = "stage20-14-test")]
pub fn graphics_allocate_2d(width: u32, height: u32) -> Result<MemoryAllocation, Error> {
    let allocator = graphics_memory();
    let bytes = (width as usize)
        .checked_mul(height as usize)
        .and_then(|value| value.checked_mul(4))
        .ok_or(Error::TooLarge)?;
    let pages = bytes.div_ceil(CHUNK_PAGES * PAGE_SIZE);
    allocator.allocate(pages)
}

/// Attach a memory allocation to a resource ID
///
/// \param resource_id the resource ID to attach to
/// \param allocation the memory allocation to attach
/// \returns Ok if successful, Error otherwise
#[cfg(feature = "stage20-14-test")]
pub fn graphics_attach_allocation(resource_id: u32, allocation: MemoryAllocation) -> Result<(), Error> {
    let allocator = graphics_memory();
    allocator.allocations.insert(resource_id, allocation);
    Ok(())
}

/// Validate a memory allocation is accessible
///
/// \param resource_id the resource ID to validate
/// \returns true if valid and accessible
#[cfg(feature = "stage20-14-test")]
pub fn graphics_validate_allocation(resource_id: u32) -> bool {
    let allocator = graphics_memory();
    allocator.validate_allocation(resource_id)
}

/// Release a memory allocation
///
/// \param resource_id the resource ID to release
/// \returns Ok if successful, Error if not found
#[cfg(feature = "stage20-14-test")]
pub fn graphics_release_allocation(resource_id: u32) -> Result<(), Error> {
    let allocator = graphics_memory();
    allocator.release(resource_id)
}
'''

# Append to the file
new_content = content + g26_enhancements
with open('kernel/src/virtio_gpu.rs', 'w', encoding='utf-8') as f:
    f.write(new_content)
print('G2.6 Device-Backed Graphics Memory enhancements appended successfully')

# Verify the file
with open('kernel/src/virtio_gpu.rs', 'r', encoding='utf-8', errors='replace') as f:
    lines = f.readlines()
print('Total lines:', len(lines))
# Check for key items
content_full = ''.join(lines)
checks = {
    'GraphicsMemoryAllocator': 'GraphicsMemoryAllocator' in content_full,
    'MemoryAllocation': 'MemoryAllocation' in content_full,
    'DmaOwnership': 'DmaOwnership' in content_full,
    'graphics_memory_init': 'graphics_memory_init' in content_full,
}
for k, v in checks.items():
    print(f'  {k}: {v}')