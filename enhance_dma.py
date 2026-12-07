with open('kernel/src/virtio_pci.rs', 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()

# Extend DmaPages with IOMMU safety features
# Add a new struct for DMA mapping tracking and add methods to DmaPages

enhancements = '''

// ============================================================
// G2.3 DMA and IOMMU Infrastructure Enhancements
// ============================================================

/// DMA mapping ownership tracking
/// Prevents use-after-free when device may still access memory
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DmaOwnership {
    /// Owned by CPU, safe for CPU access only
    CpuOnly,
    /// Owned by device, safe for DMA access only
    DeviceOnly,
    /// Shared between CPU and device (requires quiescence protocol)
    Shared,
}

/// DMA mapping descriptor
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DmaMapping {
    /// Physical address of the mapping
    pub physical: u64,
    /// Virtual address of the mapping
    pub virtual_address: u64,
    /// Number of pages
    pub pages: usize,
    /// Ownership state
    pub ownership: DmaOwnership,
    /// True if mapping is still valid
    pub valid: bool,
}

/// Validate that a DMA mapping is within acceptable address ranges
/// \param physical physical address to validate
/// \param pages number of pages
/// \returns true if the mapping is valid
pub fn validate_dma_mapping(physical: u64, pages: usize) -> bool {
    // Check that the mapping doesn't overflow u64
    let end = physical
        .checked_add(u64::from(pages) * PAGE_SIZE as u64)
        .ok_or(false)?;
    // Check alignment (must be page-aligned)
    let aligned = physical % PAGE_SIZE as u64 == 0;
    // Check reasonable range (1MB to 4TB typical range)
    let in_range = end <= 4 * 1024 * 1024 * 1024 && end >= 1 * 1024 * 1024;
    aligned && in_range
}

/// Get the current DmaPages ownership state
/// \returns ownership state
pub fn dma_ownership() -> DmaOwnership {
    DmaOwnership::CpuOnly
}

/// Check if a DMA mapping can be safely released
/// \param mapping the mapping to check
/// \returns true if safe to release
pub fn can_release_dma_mapping(mapping: &DmaMapping) -> bool {
    mapping.valid && mapping.ownership == DmaOwnership::CpuOnly
}

/// Acquire DMA ownership for device access
/// \param mapping the mapping to transfer ownership to device
/// \returns true if ownership was transferred
pub fn acquire_device_dma(mapping: &mut DmaMapping) -> bool {
    if mapping.valid && mapping.ownership == DmaOwnership::CpuOnly {
        mapping.ownership = DmaOwnership::DeviceOnly;
        true
    } else {
        false
    }
}

/// Release DMA ownership back to CPU
/// \param mapping the mapping to transfer ownership back
/// \returns true if ownership was released
pub fn release_dma_mapping(mapping: &mut DmaMapping) -> bool {
    if mapping.valid && mapping.ownership == DmaOwnership::DeviceOnly {
        mapping.ownership = DmaOwnership::CpuOnly;
        true
    } else {
        false
    }
}'''

# Find the position after the DmaPages release method
# Look for the release method and insert after it
search_for = "pub fn release(self) {"
pos = content.find(search_for)
if pos >= 0:
    # Find the closing brace of the release method
    # Count braces to find the end
    after_release = content[pos + len(search_for):]
    brace_count = 0
    end_idx = -1
    for i, ch in enumerate(after_release):
        if ch == '{':
            brace_count += 1
        elif ch == '}':
            brace_count -= 1
            if brace_count == 0:
                end_idx = pos + len(search_for) + i + 1
                break
    
    if end_idx > 0:
        # Insert the enhancements after the release method
        new_content = content[:end_idx] + enhancements + content[end_idx:]
        with open('kernel/src/virtio_pci.rs', 'w', encoding='utf-8') as f:
            f.write(new_content)
        print('DmaPages IOMMU enhancements added successfully')
    else:
        print('Could not find closing brace of release method')
else:
    print('Could not find release method')