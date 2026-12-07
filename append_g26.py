#!/usr/bin/env python3
import sys

# Read the existing file
with open('kernel/src/virtio_gpu.rs', 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()

# G2.6 Device-Backed Graphics Memory Enhancements - append
g26_content = """
// ============================================================
// G2.6 Device-Backed Graphics Memory Enhancements
// ============================================================

/// Device-backed graphics memory allocator
#[cfg(feature = "stage20-14-test")]
pub struct GraphicsMemoryAllocator {
    next_id: u32,
    allocations: $crate::collections::HashMap<u32, MemoryAllocation>,
}

/// A graphics memory allocation backed by DMA pages
#[cfg(feature = "stage20-14-test")]
pub struct MemoryAllocation {
    pub resource_id: u32,
    pub physical: u64,
    pub virtual_address: u64,
    pub pages: usize,
    pub ownership: DmaOwnership,
    pub valid: bool,
}

/// DMA ownership state for memory allocations
#[cfg(feature = "stage20-14-test")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DmaOwnership {
    CpuOnly,
    DeviceOnly,
    Shared,
}

impl GraphicsMemoryAllocator {
    #[cfg(feature = "stage20-14-test")]
    pub fn new() -> Self {
        GraphicsMemoryAllocator {
            next_id: 1,
            allocations: $crate::collections::HashMap::new(),
        }
    }

    #[cfg(feature = "stage20-14-test")]
    pub fn allocate(&mut self, pages: usize) -> Result<MemoryAllocation, Error> {
        let backing = DmaPages::allocate(pages).ok_or(Error::DmaUnavailable)?;
        let physical = backing.physical;
        let virtual_address = paging::physical_memory_offset()
            .and_then(|offset| offset.checked_add(physical))
            .ok_or(Error::DmaUnavailable)?;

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

    #[cfg(feature = "stage20-14-test")]
    pub fn get(&self, resource_id: u32) -> Option<&MemoryAllocation> {
        self.allocations.get(&resource_id)
    }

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

    #[cfg(feature = "stage20-14-test")]
    pub fn validate_allocation(resource_id: u32) -> bool {
        self.allocations.get(resource_id)
            .map_or(false, |a| a.valid && a.pages > 0)
    }

    #[cfg(feature = "stage20-14-test")]
    pub fn release(&mut self, resource_id: u32) -> Result<(), Error> {
        self.allocations.remove(&resource_id);
        Ok(())
    }
}

static mut GRAPHICS_MEMORY_ALLOCATOR: Option<GraphicsMemoryAllocator> = None;

#[cfg(feature = "stage20-14-test")]
pub fn graphics_memory_init() {
    unsafe {
        GRAPHICS_MEMORY_ALLOCATOR = Some(GraphicsMemoryAllocator::new());
    }
}

#[cfg(feature = "stage20-14-test")]
pub fn graphics_memory() -> &'static GraphicsMemoryAllocator {
    unsafe { GRAPHICS_MEMORY_ALLOCATOR.as_ref().unwrap() }
}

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

#[cfg(feature = "stage20-14-test")]
pub fn graphics_attach_allocation(resource_id: u32, allocation: MemoryAllocation) -> Result<(), Error> {
    let allocator = graphics_memory();
    allocator.allocations.insert(resource_id, allocation);
    Ok(())
}

#[cfg(feature = "stage20-14-test")]
pub fn graphics_validate_allocation(resource_id: u32) -> bool {
    let allocator = graphics_memory();
    allocator.validate_allocation(resource_id)
}

#[cfg(feature = "stage20-14-test")]
pub fn graphics_release_allocation(resource_id: u32) -> Result<(), Error> {
    let allocator = graphics_memory();
    allocator.release(resource_id)
}
"""

# Append to the file
new_content = content + g26_content
with open('kernel/src/virtio_gpu.rs', 'w', encoding='utf-8') as f:
    f.write(new_content)
print('G2.6 Device-Backed Graphics Memory enhancements appended successfully')

# Verify
with open('kernel/src/virtio_gpu.rs', 'r', encoding='utf-8', errors='replace') as f:
    lines = f.readlines()
print('Total lines:', len(lines))

# Quick check for key items
content_full = ''.join(lines)
for item in ['GraphicsMemoryAllocator', 'MemoryAllocation', 'DmaOwnership', 'graphics_memory_init', 'graphics_allocate_2d']:
    print(f'  Contains {item}: {item in content_full}')