use x86_64::{
    registers::control::{Cr3, Cr3Flags},
    registers::model_specific::{Efer, EferFlags},
    structures::paging::{
        mapper::{MapperFlush, TranslateResult},
        FrameAllocator, Mapper, OffsetPageTable, Page, PageSize, PageTable, PageTableFlags,
        PhysFrame, Size4KiB, Translate,
    },
    VirtAddr,
};

use crate::{irq_lock::IrqMutex, memory};

const TEST_PAGE_ADDRESS: u64 = 0x4444_4444_0000;
const TEST_VALUE: u64 = 0x574F_5645_4E48_4154;
#[cfg(feature = "qemu-test")]
const TEST_TABLE_FAILURE_ADDRESS: u64 = 0x5555_0000_0000;

/// Global bound for frames participating in copy-on-write sharing. A desktop
/// Terminal image alone can exceed 1024 frames once its canvas, code and
/// stack are included.
const MAX_COW_FRAMES: usize = 4096;
const MAX_MMIO_MAPPINGS: usize = 256;
const MMIO_FIXED_VIRTUAL_BASE: u64 = 0xffff_fe00_0000_0000;
// The fixed alias above can represent only a bounded low physical range. Use
// a separate bounded virtual window for high 64-bit BAR pages instead of
// deriving a virtual address by overflowing the physical address.
const MMIO_HIGH_VIRTUAL_BASE: u64 = 0xffff_fd00_0000_0000;
const PAGE_BYTES: u64 = Size4KiB::SIZE;

// Lock order: PAGING (10) -> COW_TABLE (30) -> ALLOCATOR (40).
static PAGING: IrqMutex<PagingState> = IrqMutex::with_rank(PagingState::empty(), 10);
static COW_TABLE: IrqMutex<CowTable> = IrqMutex::with_rank(CowTable::empty(), 30);

/// Tracks reference counts for frames shared across address spaces after fork.
struct CowEntry {
    frame: u64,
    refcount: u32,
    occupied: bool,
}

impl CowEntry {
    const fn empty() -> Self {
        Self {
            frame: 0,
            refcount: 0,
            occupied: false,
        }
    }
}

struct CowTable {
    entries: [CowEntry; MAX_COW_FRAMES],
}

impl CowTable {
    const fn empty() -> Self {
        Self {
            entries: [const { CowEntry::empty() }; MAX_COW_FRAMES],
        }
    }

    fn find_slot(&self, frame: u64) -> Option<usize> {
        self.entries
            .iter()
            .position(|entry| entry.occupied && entry.frame == frame)
    }

    /// Register a newly shared frame. First share sets refcount to 2 (parent + child).
    fn share(&mut self, frame: u64) -> Result<(), MapRangeError> {
        if let Some(slot) = self.find_slot(frame) {
            self.entries[slot].refcount = self.entries[slot]
                .refcount
                .checked_add(1)
                .ok_or(MapRangeError::OutOfFrames)?;
            return Ok(());
        }
        let slot = self
            .entries
            .iter()
            .position(|entry| !entry.occupied)
            .ok_or(MapRangeError::OutOfFrames)?;
        self.entries[slot] = CowEntry {
            frame,
            refcount: 2,
            occupied: true,
        };
        Ok(())
    }

    /// Drop one reference. Returns true if the frame should be freed.
    fn release(&mut self, frame: u64) -> bool {
        let Some(slot) = self.find_slot(frame) else {
            // Not shared — caller should free normally.
            return true;
        };
        let entry = &mut self.entries[slot];
        entry.refcount = entry.refcount.saturating_sub(1);
        if entry.refcount == 0 {
            *entry = CowEntry::empty();
            return true;
        }
        false
    }

    fn refcount(&self, frame: u64) -> u32 {
        self.find_slot(frame)
            .map(|slot| self.entries[slot].refcount)
            .unwrap_or(1)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct AddressSpace {
    level_4_frame: PhysFrame<Size4KiB>,
}

impl AddressSpace {
    pub const fn root_address(self) -> u64 {
        self.level_4_frame.start_address().as_u64()
    }
}
pub struct Stats {
    pub physical_memory_offset: u64,
    pub level_4_frame: u64,
    pub successful_translations: usize,
    pub tested_translations: usize,
    pub mapping_test_passed: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InitError {
    MissingPhysicalMemoryMapping,
    AlreadyInitialized,
    AddressOverflow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapRangeError {
    NotInitialized,
    InvalidRange,
    AlreadyMapped,
    OutOfFrames,
    MappingFailed,
    NotMapped,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct MmioEntry {
    physical: u64,
    virtual_address: u64,
    owner: u32,
    generation: u32,
    occupied: bool,
}

impl MmioEntry {
    const fn empty() -> Self {
        Self {
            physical: 0,
            virtual_address: 0,
            owner: 0,
            generation: 0,
            occupied: false,
        }
    }
}

/// An owner-scoped device-register mapping. Raw [`map_mmio`] mappings are
/// intentionally not represented by this token and are never revoked.
#[cfg_attr(
    not(any(not(feature = "qemu-test"), feature = "stage13-12-test")),
    expect(
        dead_code,
        reason = "host kernel targets do not instantiate PCI driver lifecycle"
    )
)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct OwnedMmioMapping {
    slot: u16,
    generation: u32,
    physical: u64,
    virtual_address: u64,
    owner: u32,
}

impl OwnedMmioMapping {
    #[expect(
        dead_code,
        reason = "used by PCI driver lifecycle on freestanding target"
    )]
    pub const fn physical_address(self) -> u64 {
        self.physical
    }
    #[cfg_attr(
        not(any(not(feature = "qemu-test"), feature = "stage13-12-test")),
        expect(
            dead_code,
            reason = "used by PCI driver lifecycle on freestanding target"
        )
    )]
    pub const fn virtual_address(self) -> u64 {
        self.virtual_address
    }
}

/// The x86_64 mapper can allocate a P3, P2, and P1 table before reporting a
/// later failure. Record those frames so a failed map cannot strand them.
struct TableFrameRecorder<'a> {
    allocator: &'a mut memory::PhysicalFrameAllocator,
    frames: [Option<PhysFrame<Size4KiB>>; 3],
    count: usize,
    limit: usize,
}

impl<'a> TableFrameRecorder<'a> {
    fn new(allocator: &'a mut memory::PhysicalFrameAllocator, limit: usize) -> Self {
        Self {
            allocator,
            frames: [None; 3],
            count: 0,
            limit,
        }
    }
}

// SAFETY: Every frame is obtained from the uniquely borrowed physical
// allocator. The recorder only limits and remembers table-frame allocations.
unsafe impl FrameAllocator<Size4KiB> for TableFrameRecorder<'_> {
    fn allocate_frame(&mut self) -> Option<PhysFrame<Size4KiB>> {
        if self.count >= self.limit || self.count >= self.frames.len() {
            return None;
        }
        let frame = self.allocator.allocate_frame()?;
        self.frames[self.count] = Some(frame);
        self.count += 1;
        Some(frame)
    }
}

fn reclaim_failed_tables(
    mapper: &mut OffsetPageTable<'_>,
    page: Page<Size4KiB>,
    frames: [Option<PhysFrame<Size4KiB>>; 3],
    allocator: &mut memory::PhysicalFrameAllocator,
) -> bool {
    let offset = mapper.phys_offset().as_u64();
    for frame in frames.into_iter().rev().flatten() {
        let address = frame.start_address().as_u64();
        let root = mapper.level_4_table_mut();
        let p4 = &mut root[page.p4_index()];
        if p4.addr().as_u64() == address {
            p4.set_unused();
        } else {
            if !p4.flags().contains(PageTableFlags::PRESENT)
                || p4.flags().contains(PageTableFlags::HUGE_PAGE)
            {
                return false;
            }
            let Some(p3) = page_table_at_mut(offset, p4.addr().as_u64()) else {
                return false;
            };
            let p3_entry = &mut p3[page.p3_index()];
            if p3_entry.addr().as_u64() == address {
                p3_entry.set_unused();
            } else {
                if !p3_entry.flags().contains(PageTableFlags::PRESENT)
                    || p3_entry.flags().contains(PageTableFlags::HUGE_PAGE)
                {
                    return false;
                }
                let Some(p2) = page_table_at_mut(offset, p3_entry.addr().as_u64()) else {
                    return false;
                };
                let p2_entry = &mut p2[page.p2_index()];
                if p2_entry.addr().as_u64() != address {
                    return false;
                }
                p2_entry.set_unused();
            }
        }
        if !allocator.deallocate_frame(frame) {
            return false;
        }
    }
    true
}

fn map_to_reclaim_on_failure(
    mapper: &mut OffsetPageTable<'_>,
    page: Page<Size4KiB>,
    frame: PhysFrame<Size4KiB>,
    flags: PageTableFlags,
    allocator: &mut memory::PhysicalFrameAllocator,
    table_frame_limit: usize,
) -> Result<MapperFlush<Size4KiB>, MapRangeError> {
    let (result, frames) = {
        let mut recorder = TableFrameRecorder::new(allocator, table_frame_limit);
        // SAFETY: The caller supplied a unique data frame and the recorder
        // forwards unique table frames from the physical allocator.
        let result = unsafe {
            mapper.map_to_with_table_flags(page, frame, flags, ancestor_flags(flags), &mut recorder)
        };
        (result, recorder.frames)
    };
    match result {
        Ok(flush) => Ok(flush),
        Err(_) => {
            assert!(
                reclaim_failed_tables(mapper, page, frames, allocator),
                "failed page-table mapping could not reclaim its tables"
            );
            Err(MapRangeError::MappingFailed)
        }
    }
}

struct PagingState {
    mapper: Option<OffsetPageTable<'static>>,
    physical_memory_offset: u64,
    level_4_frame: u64,
    successful_translations: usize,
    tested_translations: usize,
    mapping_test_passed: bool,
    mmio: [MmioEntry; MAX_MMIO_MAPPINGS],
}

impl PagingState {
    const fn empty() -> Self {
        Self {
            mapper: None,
            physical_memory_offset: 0,
            level_4_frame: 0,
            successful_translations: 0,
            tested_translations: 0,
            mapping_test_passed: false,
            mmio: [MmioEntry::empty(); MAX_MMIO_MAPPINGS],
        }
    }

    fn stats(&self) -> Stats {
        Stats {
            physical_memory_offset: self.physical_memory_offset,
            level_4_frame: self.level_4_frame,
            successful_translations: self.successful_translations,
            tested_translations: self.tested_translations,
            mapping_test_passed: self.mapping_test_passed,
        }
    }
}

pub fn init(physical_memory_offset: u64) -> Result<(), InitError> {
    // SAFETY: NXE is enabled before any no-execute mappings are created.
    unsafe { Efer::update(|flags| *flags |= EferFlags::NO_EXECUTE_ENABLE) };

    let mut paging = PAGING.lock();
    if paging.mapper.is_some() {
        return Err(InitError::AlreadyInitialized);
    }

    let offset = VirtAddr::new(physical_memory_offset);
    let (level_4_frame, _) = Cr3::read();
    let table_address = physical_memory_offset
        .checked_add(level_4_frame.start_address().as_u64())
        .ok_or(InitError::AddressOverflow)?;

    // SAFETY: The bootloader maps all physical memory at `offset`. CR3 names
    // the active level-4 table, and PAGING creates the only mutable Rust view
    // of that table for the remainder of kernel execution.
    let level_4_table = unsafe { &mut *(table_address as *mut PageTable) };

    // SAFETY: `level_4_table` is the uniquely borrowed active table and
    // `offset` is the bootloader-provided physical-memory mapping base.
    let mapper = unsafe { OffsetPageTable::new(level_4_table, offset) };

    paging.level_4_frame = level_4_frame.start_address().as_u64();
    paging.physical_memory_offset = physical_memory_offset;
    paging.mapper = Some(mapper);
    Ok(())
}

/// Return the bootloader-provided direct-map base used to access physical
/// frames from kernel code and DMA arenas.
pub fn physical_memory_offset() -> Option<u64> {
    let paging = PAGING.lock();
    paging
        .mapper
        .as_ref()
        .map(|_| paging.physical_memory_offset)
}

pub fn self_test(addresses: &[u64]) -> bool {
    let mut paging = PAGING.lock();
    let Some(mapper) = paging.mapper.as_ref() else {
        return false;
    };

    let successful = addresses
        .iter()
        .filter(|address| mapper.translate_addr(VirtAddr::new(**address)).is_some())
        .count();

    paging.successful_translations = successful;
    paging.tested_translations = addresses.len();
    successful == addresses.len()
}

pub fn mapping_self_test() -> bool {
    let mut paging = PAGING.lock();
    let Some(mapper) = paging.mapper.as_mut() else {
        return false;
    };

    let page = Page::<Size4KiB>::containing_address(VirtAddr::new(TEST_PAGE_ADDRESS));
    if mapper.translate_addr(page.start_address()).is_some() {
        return false;
    }

    let mut allocator = memory::allocator();
    let Some(frame) = allocator.allocate_frame() else {
        return false;
    };
    let flags = PageTableFlags::PRESENT | PageTableFlags::WRITABLE;

    // SAFETY: `frame` was freshly allocated and `page` was verified unmapped.
    // The paging mutex provides exclusive access to the active page tables.
    let mapping = unsafe { mapper.map_to(page, frame, flags, &mut *allocator) };
    let Ok(flush) = mapping else {
        return false;
    };
    flush.flush();
    crate::smp::shootdown();

    let pointer = page.start_address().as_mut_ptr::<u64>();
    // SAFETY: The page is present and writable for this test, and the pointer
    // is naturally aligned within that mapping.
    unsafe { pointer.write_volatile(TEST_VALUE) };
    // SAFETY: The same live mapping and aligned location are read back before
    // the page is unmapped.
    let value = unsafe { pointer.read_volatile() };

    let Ok((frame, flush)) = mapper.unmap(page) else {
        return false;
    };
    flush.flush();
    crate::smp::shootdown();

    let released = allocator.deallocate_frame(frame);
    let passed =
        released && value == TEST_VALUE && mapper.translate_addr(page.start_address()).is_none();
    paging.mapping_test_passed = passed;
    passed
}

/// A failure halfway through a kernel mapping must leave every newly mapped
/// page absent and preserve a page that was already present in the range.
pub fn map_range_rollback_self_test() -> bool {
    let second = TEST_PAGE_ADDRESS + Size4KiB::SIZE;
    if map_range(second, Size4KiB::SIZE as usize).is_err() {
        return false;
    }
    let rejected = matches!(
        map_range(TEST_PAGE_ADDRESS, 2 * Size4KiB::SIZE as usize),
        Err(MapRangeError::AlreadyMapped)
    );
    let (first_absent, second_present, frame) = {
        let mut paging = PAGING.lock();
        let Some(mapper) = paging.mapper.as_mut() else {
            return false;
        };
        let first_page = Page::<Size4KiB>::containing_address(VirtAddr::new(TEST_PAGE_ADDRESS));
        let second_page = Page::<Size4KiB>::containing_address(VirtAddr::new(second));
        let first_absent = mapper.translate_addr(first_page.start_address()).is_none();
        let second_present = mapper.translate_addr(second_page.start_address()).is_some();
        let Ok((frame, flush)) = mapper.unmap(second_page) else {
            return false;
        };
        flush.flush();
        (first_absent, second_present, frame)
    };
    crate::smp::shootdown();
    let released = memory::deallocate_frame(frame);
    rejected && first_absent && second_present && released
}

#[cfg(feature = "qemu-test")]
pub fn table_allocation_rollback_self_test() -> bool {
    let before = memory::stats().allocated_frames;
    let page = Page::<Size4KiB>::containing_address(VirtAddr::new(TEST_TABLE_FAILURE_ADDRESS));
    let passed = {
        let mut paging = PAGING.lock();
        let Some(mapper) = paging.mapper.as_mut() else {
            return false;
        };
        if !mapper.level_4_table()[page.p4_index()].is_unused()
            || mapper.translate_addr(page.start_address()).is_some()
        {
            return false;
        }
        let mut allocator = memory::allocator();
        let mut passed = true;
        for limit in [1, 2] {
            let Some(frame) = allocator.allocate_frame() else {
                return false;
            };
            let rejected = map_to_reclaim_on_failure(
                mapper,
                page,
                frame,
                PageTableFlags::PRESENT | PageTableFlags::WRITABLE,
                &mut allocator,
                limit,
            )
            .is_err();
            passed &= rejected
                && mapper.level_4_table()[page.p4_index()].is_unused()
                && mapper.translate_addr(page.start_address()).is_none()
                && allocator.deallocate_frame(frame);
        }
        passed
    };
    passed && memory::stats().allocated_frames == before
}

pub fn map_range(start: u64, size: usize) -> Result<(), MapRangeError> {
    map_range_with_flags(
        start,
        size,
        PageTableFlags::PRESENT | PageTableFlags::WRITABLE,
    )
}

fn user_flags(writable: bool, executable: bool) -> PageTableFlags {
    let mut flags = PageTableFlags::PRESENT | PageTableFlags::USER_ACCESSIBLE;
    if writable {
        flags |= PageTableFlags::WRITABLE;
    }
    if !executable {
        flags |= PageTableFlags::NO_EXECUTE;
    }
    flags
}

fn ancestor_flags(leaf: PageTableFlags) -> PageTableFlags {
    // Leaf W^X/RELRO/COW policy is unchanged. Ancestor W permits independent
    // user leaves to enforce their own policies, including a later COW break.
    PageTableFlags::from_bits_truncate(crate::page_permissions::ancestor_bits(leaf.bits()))
}

const _: () = assert!(
    PageTableFlags::PRESENT.bits() == 1
        && PageTableFlags::WRITABLE.bits() == 2
        && PageTableFlags::USER_ACCESSIBLE.bits() == 4
);

fn page_range(start: u64, size: usize) -> Result<(Page<Size4KiB>, Page<Size4KiB>), MapRangeError> {
    if size == 0
        || !start.is_multiple_of(Size4KiB::SIZE)
        || !size.is_multiple_of(Size4KiB::SIZE as usize)
    {
        return Err(MapRangeError::InvalidRange);
    }
    let size = u64::try_from(size).map_err(|_| MapRangeError::InvalidRange)?;
    let last = start
        .checked_add(size - 1)
        .ok_or(MapRangeError::InvalidRange)?;
    Ok((
        Page::containing_address(VirtAddr::new(start)),
        Page::containing_address(VirtAddr::new(last)),
    ))
}

fn map_range_with_flags(
    start: u64,
    size: usize,
    flags: PageTableFlags,
) -> Result<(), MapRangeError> {
    let (start_page, end_page) = page_range(start, size)?;

    let mut paging = PAGING.lock();
    let Some(mapper) = paging.mapper.as_mut() else {
        return Err(MapRangeError::NotInitialized);
    };
    let mut allocator = memory::allocator();

    let mut mapped_pages = 0;
    for page in Page::range_inclusive(start_page, end_page) {
        let failure = if mapper.translate_addr(page.start_address()).is_some() {
            Some(MapRangeError::AlreadyMapped)
        } else if let Some(frame) = allocator.allocate_frame() {
            // SAFETY: Each page is checked to be unmapped and each frame comes
            // uniquely from the physical allocator. Both allocators are locked.
            match map_to_reclaim_on_failure(mapper, page, frame, flags, &mut allocator, 3) {
                Ok(flush) => {
                    flush.flush();
                    crate::smp::shootdown();
                    mapped_pages += 1;
                    None
                }
                Err(_) => {
                    let _ = allocator.deallocate_frame(frame);
                    Some(MapRangeError::MappingFailed)
                }
            }
        } else {
            Some(MapRangeError::OutOfFrames)
        };

        if let Some(error) = failure {
            for rollback_page in Page::range_inclusive(start_page, end_page).take(mapped_pages) {
                if let Ok((frame, flush)) = mapper.unmap(rollback_page) {
                    flush.flush();
                    crate::smp::shootdown();
                    let _ = allocator.deallocate_frame(frame);
                }
            }
            return Err(error);
        }
    }

    Ok(())
}

pub fn kernel_address_space() -> Option<AddressSpace> {
    let paging = PAGING.lock();
    paging.mapper.as_ref()?;
    PhysFrame::from_start_address(x86_64::PhysAddr::new(paging.level_4_frame))
        .ok()
        .map(|level_4_frame| AddressSpace { level_4_frame })
}

pub fn create_user_address_space(user_address: u64) -> Option<AddressSpace> {
    let paging = PAGING.lock();
    paging.mapper.as_ref()?;
    let root_frame = memory::allocate_frame()?;
    let kernel_table = page_table_at(paging.physical_memory_offset, paging.level_4_frame)?;
    let new_table = page_table_at_mut(
        paging.physical_memory_offset,
        root_frame.start_address().as_u64(),
    )?;
    *new_table = kernel_table.clone();
    new_table[Page::<Size4KiB>::containing_address(VirtAddr::new(user_address)).p4_index()]
        .set_unused();
    Some(AddressSpace {
        level_4_frame: root_frame,
    })
}

pub fn map_user_range_in(
    address_space: AddressSpace,
    start: u64,
    size: usize,
    writable: bool,
    executable: bool,
) -> Result<(), MapRangeError> {
    map_user_range_in_impl(address_space, start, size, writable, executable, true)
}

/// Map pages into an address space that is not installed in CR3 on any CPU.
///
/// ELF construction and rollback operate on brand-new, unpublished address
/// spaces.  Sending acknowledged global TLB shootdowns while editing such a
/// page table is both unnecessary and, under SMP load, creates an avoidable
/// cross-CPU liveness dependency.  Keep the public mapping primitive
/// conservative for potentially-live spaces, while giving the loader an
/// explicit no-shootdown path whose safety contract is easy to audit.
pub(crate) fn map_user_range_in_inactive(
    address_space: AddressSpace,
    start: u64,
    size: usize,
    writable: bool,
    executable: bool,
) -> Result<(), MapRangeError> {
    map_user_range_in_impl(address_space, start, size, writable, executable, false)
}

fn map_user_range_in_impl(
    address_space: AddressSpace,
    start: u64,
    size: usize,
    writable: bool,
    executable: bool,
    synchronize_tlb: bool,
) -> Result<(), MapRangeError> {
    let (start_page, end_page) = page_range(start, size)?;
    let paging = PAGING.lock();
    let mut mapper = mapper_for(&paging, address_space)?;
    let mut allocator = memory::allocator();
    let flags = user_flags(writable, executable);
    let mut mapped_pages = 0;

    for page in Page::range_inclusive(start_page, end_page) {
        let failure = if mapper.translate_addr(page.start_address()).is_some() {
            Some(MapRangeError::AlreadyMapped)
        } else if let Some(frame) = allocator.allocate_frame() {
            match map_to_reclaim_on_failure(&mut mapper, page, frame, flags, &mut allocator, 3) {
                Ok(flush) => {
                    if synchronize_tlb {
                        if Cr3::read().0 == address_space.level_4_frame {
                            flush.flush();
                        } else {
                            flush.ignore();
                        }
                        crate::smp::shootdown();
                    } else {
                        flush.ignore();
                    }
                    mapped_pages += 1;
                    None
                }
                Err(_) => {
                    let _ = allocator.deallocate_frame(frame);
                    Some(MapRangeError::MappingFailed)
                }
            }
        } else {
            Some(MapRangeError::OutOfFrames)
        };

        if let Some(error) = failure {
            for rollback_page in Page::range_inclusive(start_page, end_page).take(mapped_pages) {
                if let Ok((frame, flush)) = mapper.unmap(rollback_page) {
                    if synchronize_tlb {
                        if Cr3::read().0 == address_space.level_4_frame {
                            flush.flush();
                        } else {
                            flush.ignore();
                        }
                        crate::smp::shootdown();
                    } else {
                        flush.ignore();
                    }
                    let _ = allocator.deallocate_frame(frame);
                }
            }
            return Err(error);
        }
    }
    Ok(())
}
/// Eager byte-copy clone (legacy). Prefer [`share_user_range_in`] for fork.
#[allow(dead_code)]
pub fn clone_user_range_in(
    source: AddressSpace,
    destination: AddressSpace,
    start: u64,
    size: usize,
    writable: bool,
    executable: bool,
) -> Result<(), MapRangeError> {
    if source == destination {
        return Err(MapRangeError::InvalidRange);
    }
    map_user_range_in(destination, start, size, writable, executable)?;
    let copy_result = (|| {
        let (start_page, end_page) = page_range(start, size)?;
        let paging = PAGING.lock();
        let source_mapper = mapper_for(&paging, source)?;
        let destination_mapper = mapper_for(&paging, destination)?;
        for page in Page::range_inclusive(start_page, end_page) {
            let TranslateResult::Mapped {
                frame,
                offset,
                flags,
            } = source_mapper.translate(page.start_address())
            else {
                return Err(MapRangeError::NotMapped);
            };
            if offset != 0
                || !flags.contains(PageTableFlags::USER_ACCESSIBLE)
                || flags.contains(PageTableFlags::WRITABLE) != writable
                || flags.contains(PageTableFlags::NO_EXECUTE) == executable
            {
                return Err(MapRangeError::MappingFailed);
            }
            let source_physical = frame.start_address().as_u64();
            let destination_physical = destination_mapper
                .translate_addr(page.start_address())
                .ok_or(MapRangeError::NotMapped)?
                .as_u64();
            let source_pointer = paging
                .physical_memory_offset
                .checked_add(source_physical)
                .ok_or(MapRangeError::InvalidRange)? as *const u8;
            let destination_pointer = paging
                .physical_memory_offset
                .checked_add(destination_physical)
                .ok_or(MapRangeError::InvalidRange)?
                as *mut u8;
            // SAFETY: both pointers are direct-map addresses (physical_memory_offset
            // + a distinct physical frame) formed with checked_add; source and
            // destination are different frames of one 4 KiB page each, kept live
            // by the PAGING lock, so copying Size4KiB::SIZE bytes is in bounds
            // and non-overlapping.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    source_pointer,
                    destination_pointer,
                    Size4KiB::SIZE as usize,
                );
            }
        }
        Ok(())
    })();
    if copy_result.is_err() {
        let _ = unmap_user_range_in(destination, start, size);
    }
    copy_result
}

/// Copy-on-write share: map `destination` to the same physical frames as `source`.
///
/// If the logical mapping is writable, both address spaces receive the page as
/// read-only. The first write faults and is resolved by [`try_break_cow`].
pub fn share_user_range_in(
    source: AddressSpace,
    destination: AddressSpace,
    start: u64,
    size: usize,
    writable: bool,
    executable: bool,
) -> Result<(), MapRangeError> {
    if source == destination {
        return Err(MapRangeError::InvalidRange);
    }
    let (start_page, end_page) = page_range(start, size)?;
    // Writable pages become RO in both spaces so a later write can break COW.
    let shared_writable = false;
    let flags = user_flags(shared_writable, executable);

    let paging = PAGING.lock();
    let mut source_mapper = mapper_for(&paging, source)?;
    let mut destination_mapper = mapper_for(&paging, destination)?;
    let mut cow = COW_TABLE.lock();
    let mut allocator = memory::allocator();

    for (mapped_pages, page) in Page::range_inclusive(start_page, end_page).enumerate() {
        let TranslateResult::Mapped {
            frame,
            offset,
            flags: source_flags,
        } = source_mapper.translate(page.start_address())
        else {
            rollback_shared(
                &mut destination_mapper,
                &mut allocator,
                &mut cow,
                start_page,
                mapped_pages,
            );
            return Err(MapRangeError::NotMapped);
        };
        if offset != 0 || !source_flags.contains(PageTableFlags::USER_ACCESSIBLE) {
            rollback_shared(
                &mut destination_mapper,
                &mut allocator,
                &mut cow,
                start_page,
                mapped_pages,
            );
            return Err(MapRangeError::MappingFailed);
        }
        let frame = PhysFrame::<Size4KiB>::from_start_address(frame.start_address())
            .map_err(|_| MapRangeError::MappingFailed)?;

        if destination_mapper
            .translate_addr(page.start_address())
            .is_some()
        {
            rollback_shared(
                &mut destination_mapper,
                &mut allocator,
                &mut cow,
                start_page,
                mapped_pages,
            );
            return Err(MapRangeError::AlreadyMapped);
        }

        // Reserve ownership before publishing a PTE. If the ref table is full,
        // rollback must never release an unregistered reference to a live frame.
        if cow.share(frame.start_address().as_u64()).is_err() {
            rollback_shared(
                &mut destination_mapper,
                &mut allocator,
                &mut cow,
                start_page,
                mapped_pages,
            );
            return Err(MapRangeError::OutOfFrames);
        }
        // Map destination to the same frame.
        // SAFETY: held under PAGING; `page` was verified unmapped in the
        // destination, `frame` is the source's user frame whose COW reference
        // was just reserved, and the allocator hands out unique table frames.
        match unsafe {
            destination_mapper.map_to_with_table_flags(
                page,
                frame,
                flags,
                ancestor_flags(flags),
                &mut *allocator,
            )
        } {
            Ok(flush) => {
                flush.ignore();
                crate::smp::shootdown();
            }
            Err(_) => {
                let _ = cow.release(frame.start_address().as_u64());
                rollback_shared(
                    &mut destination_mapper,
                    &mut allocator,
                    &mut cow,
                    start_page,
                    mapped_pages,
                );
                return Err(MapRangeError::MappingFailed);
            }
        }

        // Strip write permission from the source page when the range is logically writable.
        if writable && source_flags.contains(PageTableFlags::WRITABLE) {
            let ro_flags = user_flags(false, executable);
            // SAFETY: `page` is the mapped, user-accessible source page under
            // PAGING; demoting it to read-only cannot introduce aliasing.
            if let Ok(flush) = unsafe { source_mapper.update_flags(page, ro_flags) } {
                flush.flush();
                crate::smp::shootdown();
            } else {
                rollback_shared(
                    &mut destination_mapper,
                    &mut allocator,
                    &mut cow,
                    start_page,
                    mapped_pages + 1,
                );
                return Err(MapRangeError::MappingFailed);
            }
        }
    }
    Ok(())
}

fn rollback_shared(
    destination_mapper: &mut OffsetPageTable<'static>,
    allocator: &mut memory::PhysicalFrameAllocator,
    cow: &mut CowTable,
    start_page: Page<Size4KiB>,
    mapped_pages: usize,
) {
    let mut page = start_page;
    for _ in 0..mapped_pages {
        if let Ok((frame, flush)) = destination_mapper.unmap(page) {
            flush.ignore();
            crate::smp::shootdown();
            let phys = frame.start_address().as_u64();
            if cow.release(phys) {
                let _ = allocator.deallocate_frame(frame);
            }
        }
        page = Page::containing_address(page.start_address() + Size4KiB::SIZE);
    }
}

/// Resolve a user write fault on a COW page.
///
/// Returns `true` if the fault was handled (caller should resume the process).
pub fn try_break_cow(address_space: AddressSpace, fault_address: u64) -> bool {
    let page = Page::<Size4KiB>::containing_address(VirtAddr::new(fault_address));
    let paging = PAGING.lock();
    let Ok(mut mapper) = mapper_for(&paging, address_space) else {
        return false;
    };

    let TranslateResult::Mapped {
        frame: old_frame,
        offset,
        flags,
    } = mapper.translate(page.start_address())
    else {
        return false;
    };
    if offset != 0 || !flags.contains(PageTableFlags::PRESENT) {
        return false;
    }
    let Ok(old_frame) = PhysFrame::<Size4KiB>::from_start_address(old_frame.start_address()) else {
        return false;
    };
    // Only break when the hardware page is currently read-only.
    if flags.contains(PageTableFlags::WRITABLE) {
        return false;
    }

    let old_phys = old_frame.start_address().as_u64();
    let mut cow = COW_TABLE.lock();
    let refs = cow.refcount(old_phys);

    // Preserve NX / USER bits from the existing mapping; add WRITABLE.
    let mut new_flags =
        PageTableFlags::PRESENT | PageTableFlags::USER_ACCESSIBLE | PageTableFlags::WRITABLE;
    if flags.contains(PageTableFlags::NO_EXECUTE) {
        new_flags |= PageTableFlags::NO_EXECUTE;
    }

    if refs <= 1 {
        // Sole owner: just restore write permission. Keep the frame.
        // SAFETY: `page` is the present, read-only COW page under PAGING and the
        // process is its sole owner (refs <= 1), so re-adding WRITABLE is sound.
        match unsafe { mapper.update_flags(page, new_flags) } {
            Ok(flush) => {
                flush.flush();
                crate::smp::shootdown();
            }
            Err(_) => return false,
        }
        if let Some(slot) = cow.find_slot(old_phys) {
            cow.entries[slot] = CowEntry::empty();
        }
        return true;
    }

    // Shared: allocate a private copy.
    let Some(new_frame) = memory::allocate_frame() else {
        return false;
    };
    let source_pointer = (paging
        .physical_memory_offset
        .checked_add(old_phys)
        .unwrap_or(0)) as *const u8;
    let destination_pointer = (paging
        .physical_memory_offset
        .checked_add(new_frame.start_address().as_u64())
        .unwrap_or(0)) as *mut u8;
    if source_pointer.is_null() || destination_pointer.is_null() {
        let _ = memory::deallocate_frame(new_frame);
        return false;
    }
    // SAFETY: both pointers are non-null direct-map addresses (checked above) of
    // distinct physical frames — the shared old frame and the freshly allocated
    // private frame — so copying one 4 KiB page is in bounds and non-overlapping.
    unsafe {
        core::ptr::copy_nonoverlapping(
            source_pointer,
            destination_pointer,
            Size4KiB::SIZE as usize,
        );
    }

    // Replace mapping. x86_64 Mapper has no direct remap, so unmap + map.
    let Ok((_, flush)) = mapper.unmap(page) else {
        let _ = memory::deallocate_frame(new_frame);
        return false;
    };
    flush.ignore();
    crate::smp::shootdown();

    let mut allocator = memory::allocator();
    // SAFETY: held under PAGING; `page` was just unmapped, `new_frame` is a
    // freshly allocated unique frame, and the allocator supplies unique table
    // frames.
    match unsafe {
        mapper.map_to_with_table_flags(
            page,
            new_frame,
            new_flags,
            ancestor_flags(new_flags),
            &mut *allocator,
        )
    } {
        Ok(flush) => {
            flush.flush();
            crate::smp::shootdown();
        }
        Err(_) => {
            // Best-effort restore of the old mapping.
            // SAFETY: `page` is unmapped and `old_frame` is the still-live
            // shared frame; held under PAGING with a unique-table allocator.
            let _ = unsafe {
                mapper.map_to_with_table_flags(
                    page,
                    old_frame,
                    flags,
                    ancestor_flags(flags),
                    &mut *allocator,
                )
            };
            let _ = memory::deallocate_frame(new_frame);
            return false;
        }
    }

    // Drop one reference on the shared frame.
    if cow.release(old_phys) {
        let _ = memory::deallocate_frame(old_frame);
    }
    true
}
pub(crate) fn protect_user_range_in_inactive(
    address_space: AddressSpace,
    start: u64,
    size: usize,
    writable: bool,
    executable: bool,
) -> Result<(), MapRangeError> {
    protect_user_range_in_impl(address_space, start, size, writable, executable, false)
}

pub(crate) fn protect_user_range_in(
    address_space: AddressSpace,
    start: u64,
    size: usize,
    writable: bool,
    executable: bool,
) -> Result<(), MapRangeError> {
    protect_user_range_in_impl(address_space, start, size, writable, executable, true)
}

fn protect_user_range_in_impl(
    address_space: AddressSpace,
    start: u64,
    size: usize,
    writable: bool,
    executable: bool,
    synchronize_tlb: bool,
) -> Result<(), MapRangeError> {
    let (start_page, end_page) = page_range(start, size)?;
    let paging = PAGING.lock();
    let mut mapper = mapper_for(&paging, address_space)?;
    let flags = user_flags(writable, executable);

    for page in Page::range_inclusive(start_page, end_page) {
        // SAFETY: `mapper` is this address space's table under PAGING; each
        // `page` in the validated range exists and gets the computed user flags.
        let flush =
            unsafe { mapper.update_flags(page, flags) }.map_err(|_| MapRangeError::NotMapped)?;
        if synchronize_tlb {
            if Cr3::read().0 == address_space.level_4_frame {
                flush.flush();
            } else {
                flush.ignore();
            }
            crate::smp::shootdown();
        } else {
            flush.ignore();
        }
    }
    Ok(())
}

pub fn write_user_bytes(
    address_space: AddressSpace,
    start: u64,
    bytes: &[u8],
) -> Result<(), MapRangeError> {
    let paging = PAGING.lock();
    let mapper = mapper_for(&paging, address_space)?;
    let mut copied = 0;
    while copied < bytes.len() {
        let virtual_address = start
            .checked_add(copied as u64)
            .ok_or(MapRangeError::InvalidRange)?;
        let physical_address = mapper
            .translate_addr(VirtAddr::new(virtual_address))
            .ok_or(MapRangeError::NotMapped)?;
        let page_remaining =
            Size4KiB::SIZE as usize - virtual_address as usize % Size4KiB::SIZE as usize;
        let count = core::cmp::min(page_remaining, bytes.len() - copied);
        let destination = paging
            .physical_memory_offset
            .checked_add(physical_address.as_u64())
            .ok_or(MapRangeError::InvalidRange)? as *mut u8;
        // SAFETY: `destination` is the direct-map address of the frame backing
        // `virtual_address`; `count` is clamped to the remainder of that single
        // page, so the write stays within the translated frame, which the PAGING
        // lock keeps live. `bytes` is a disjoint kernel slice.
        unsafe {
            core::ptr::copy_nonoverlapping(bytes[copied..].as_ptr(), destination, count);
        }
        copied += count;
    }
    Ok(())
}

/// Inspect user pages through the kernel's physical mapping without switching CR3.
pub(crate) fn read_user_bytes_in(
    address_space: AddressSpace,
    start: u64,
    output: &mut [u8],
) -> Result<(), MapRangeError> {
    let paging = PAGING.lock();
    let mapper = mapper_for(&paging, address_space)?;
    let mut copied = 0;
    while copied < output.len() {
        let address = start
            .checked_add(copied as u64)
            .ok_or(MapRangeError::InvalidRange)?;
        let (physical, count, flags) = translated_chunk(&mapper, address, output.len() - copied)
            .map_err(|_| MapRangeError::NotMapped)?;
        if !flags.contains(PageTableFlags::USER_ACCESSIBLE) {
            return Err(MapRangeError::InvalidRange);
        }
        let source = paging
            .physical_memory_offset
            .checked_add(physical)
            .ok_or(MapRangeError::InvalidRange)? as *const u8;
        // SAFETY: `source` is the direct-map address of the frame backing
        // `address` (verified USER_ACCESSIBLE above); `count` is clamped to that
        // single page, and the PAGING lock keeps the translated frame live while
        // copying. `output` is a disjoint kernel slice.
        unsafe {
            core::ptr::copy_nonoverlapping(source, output[copied..].as_mut_ptr(), count);
        }
        copied += count;
    }
    Ok(())
}

pub fn zero_user_range_in(
    address_space: AddressSpace,
    start: u64,
    size: usize,
) -> Result<(), MapRangeError> {
    let _ = page_range(start, size)?;
    let paging = PAGING.lock();
    let mapper = mapper_for(&paging, address_space)?;
    let mut cleared = 0;
    while cleared < size {
        let virtual_address = start
            .checked_add(cleared as u64)
            .ok_or(MapRangeError::InvalidRange)?;
        let physical_address = match mapper.translate_addr(VirtAddr::new(virtual_address)) {
            Some(frame) => frame,
            None => {
                crate::serial::write_line(format_args!(
                    "ZERO-NM addr={:#x} cleared={} size={}",
                    virtual_address, cleared, size
                ));
                return Err(MapRangeError::NotMapped);
            }
        };
        let page_remaining =
            Size4KiB::SIZE as usize - virtual_address as usize % Size4KiB::SIZE as usize;
        let count = core::cmp::min(page_remaining, size - cleared);
        let destination = paging
            .physical_memory_offset
            .checked_add(physical_address.as_u64())
            .ok_or(MapRangeError::InvalidRange)? as *mut u8;
        // SAFETY: `destination` is the direct-map address of the frame backing
        // `virtual_address`; `count` is clamped to the remainder of that single
        // page, kept live by the PAGING lock, so zeroing stays in bounds.
        unsafe { core::ptr::write_bytes(destination, 0, count) };
        cleared += count;
    }
    Ok(())
}
fn release_frame(frame: PhysFrame<Size4KiB>) -> bool {
    let phys = frame.start_address().as_u64();
    let should_free = COW_TABLE.lock().release(phys);
    if should_free {
        memory::deallocate_frame(frame)
    } else {
        true
    }
}

pub fn unmap_user_range_in(
    address_space: AddressSpace,
    start: u64,
    size: usize,
) -> Result<(), MapRangeError> {
    let (start_page, end_page) = page_range(start, size)?;
    let active = Cr3::read().0 == address_space.level_4_frame;
    let paging = PAGING.lock();
    let mut mapper = mapper_for(&paging, address_space)?;
    for page in Page::range_inclusive(start_page, end_page) {
        let (frame, flush) = mapper.unmap(page).map_err(|_| MapRangeError::NotMapped)?;
        if active {
            flush.flush();
            crate::smp::shootdown();
        } else {
            flush.ignore();
            crate::smp::shootdown();
        }
        if !release_frame(frame) {
            return Err(MapRangeError::MappingFailed);
        }
    }
    Ok(())
}

/// Destroy an address space that has been retired or was never published.
///
/// Safety/liveness contract: no CPU may have `address_space` installed in CR3.
/// Callers satisfy this by using the routine only for loader rollback, failed
/// clones, tests, or scheduler-retired processes.  Because no CPU can cache a
/// translation belonging to this CR3, global TLB shootdowns are neither
/// necessary nor correct synchronization for this teardown path.
pub fn destroy_user_address_space(
    address_space: AddressSpace,
    ranges: &[(u64, usize)],
) -> Result<(), MapRangeError> {
    if ranges.is_empty() || Cr3::read().0 == address_space.level_4_frame {
        return Err(MapRangeError::MappingFailed);
    }

    let paging = PAGING.lock();
    if address_space.root_address() == paging.level_4_frame {
        return Err(MapRangeError::MappingFailed);
    }
    // Refuse copied kernel branches before unmapping any page. A process root
    // owns only its distinct user branches, even though it can translate the
    // shared kernel mappings copied at creation.
    for &(start, size) in ranges {
        let (first, last) = page_range(start, size)?;
        let first = usize::from(first.p4_index());
        let last = usize::from(last.p4_index());
        if first > last {
            return Err(MapRangeError::InvalidRange);
        }
        for index in first..=last {
            if private_root_branch(&paging, address_space, index)?.is_none() {
                return Err(MapRangeError::MappingFailed);
            }
        }
    }
    let mut mapper = mapper_for(&paging, address_space)?;
    for &(start, size) in ranges {
        let (start_page, end_page) = page_range(start, size)?;
        for page in Page::range_inclusive(start_page, end_page) {
            let (frame, flush) = mapper.unmap(page).map_err(|_| MapRangeError::NotMapped)?;
            // The address space is retired/unpublished by contract, so no CPU
            // can hold a translation for it.  Do not introduce a synchronous
            // cross-CPU shootdown while tearing it down.
            flush.ignore();
            if !release_frame(frame) {
                return Err(MapRangeError::MappingFailed);
            }
        }
    }

    reclaim_retired_user_root(&paging, address_space)
}

/// Identify tables owned by this process, never the copied kernel branches.
fn private_root_branch(
    paging: &PagingState,
    space: AddressSpace,
    index: usize,
) -> Result<Option<PhysFrame<Size4KiB>>, MapRangeError> {
    let root = page_table_at(paging.physical_memory_offset, space.root_address())
        .ok_or(MapRangeError::MappingFailed)?;
    let entry = &root[index];
    if entry.is_unused() {
        return Ok(None);
    }
    let kernel = page_table_at(paging.physical_memory_offset, paging.level_4_frame)
        .ok_or(MapRangeError::MappingFailed)?;
    if entry.addr() == kernel[index].addr() {
        return Ok(None);
    }
    if !entry.flags().contains(PageTableFlags::USER_ACCESSIBLE)
        || entry.flags().contains(PageTableFlags::HUGE_PAGE)
    {
        return Err(MapRangeError::MappingFailed);
    }
    Ok(Some(
        entry.frame().map_err(|_| MapRangeError::MappingFailed)?,
    ))
}

fn user_tables_are_empty(offset: u64, frame: PhysFrame<Size4KiB>, level: u8) -> bool {
    let Some(table) = page_table_at(offset, frame.start_address().as_u64()) else {
        return false;
    };
    for entry in table.iter().filter(|entry| !entry.is_unused()) {
        if level == 1 || entry.flags().contains(PageTableFlags::HUGE_PAGE) {
            return false;
        }
        let Ok(child) = entry.frame() else {
            return false;
        };
        if !user_tables_are_empty(offset, child, level - 1) {
            return false;
        }
    }
    true
}

fn free_empty_user_tables(
    offset: u64,
    frame: PhysFrame<Size4KiB>,
    level: u8,
) -> Result<(), MapRangeError> {
    if level > 1 {
        let table = page_table_at(offset, frame.start_address().as_u64())
            .ok_or(MapRangeError::MappingFailed)?;
        for entry in table.iter().filter(|entry| !entry.is_unused()) {
            let child = entry.frame().map_err(|_| MapRangeError::MappingFailed)?;
            free_empty_user_tables(offset, child, level - 1)?;
        }
    }
    if !memory::deallocate_frame(frame) {
        return Err(MapRangeError::MappingFailed);
    }
    Ok(())
}

/// The scheduler has retired the root on every CPU. PAGING serializes the
/// validation/free passes; no new mapping can appear between them. Validate
/// every branch before freeing anything, so omitted live ranges fail closed.
fn reclaim_retired_user_root(
    paging: &PagingState,
    space: AddressSpace,
) -> Result<(), MapRangeError> {
    if space.root_address() == paging.level_4_frame || Cr3::read().0 == space.level_4_frame {
        return Err(MapRangeError::MappingFailed);
    }
    for index in 0..512 {
        if let Some(frame) = private_root_branch(paging, space, index)? {
            if !user_tables_are_empty(paging.physical_memory_offset, frame, 3) {
                return Err(MapRangeError::MappingFailed);
            }
        }
    }
    for index in 0..512 {
        if let Some(frame) = private_root_branch(paging, space, index)? {
            page_table_at_mut(paging.physical_memory_offset, space.root_address())
                .ok_or(MapRangeError::MappingFailed)?[index]
                .set_unused();
            free_empty_user_tables(paging.physical_memory_offset, frame, 3)?;
        }
    }
    if !memory::deallocate_frame(space.level_4_frame) {
        return Err(MapRangeError::MappingFailed);
    }
    Ok(())
}

pub fn user_range_is_unmapped_in(address_space: AddressSpace, start: u64, size: usize) -> bool {
    let Ok((start_page, end_page)) = page_range(start, size) else {
        return false;
    };
    let paging = PAGING.lock();
    let Ok(mapper) = mapper_for(&paging, address_space) else {
        return false;
    };
    Page::range_inclusive(start_page, end_page)
        .all(|page| mapper.translate_addr(page.start_address()).is_none())
}

pub fn user_range_has_protection_in(
    address_space: AddressSpace,
    start: u64,
    size: usize,
    writable: bool,
    executable: bool,
) -> bool {
    let Ok((start_page, end_page)) = page_range(start, size) else {
        return false;
    };
    let paging = PAGING.lock();
    let Ok(mapper) = mapper_for(&paging, address_space) else {
        return false;
    };
    Page::range_inclusive(start_page, end_page).all(|page| {
        let TranslateResult::Mapped { flags, .. } = mapper.translate(page.start_address()) else {
            return false;
        };
        flags.contains(PageTableFlags::PRESENT)
            && flags.contains(PageTableFlags::USER_ACCESSIBLE)
            && flags.contains(PageTableFlags::WRITABLE) == writable
            && flags.contains(PageTableFlags::NO_EXECUTE) != executable
    })
}

pub fn discard_empty_user_address_space(address_space: AddressSpace) -> bool {
    if Cr3::read().0 == address_space.level_4_frame {
        return false;
    }
    reclaim_retired_user_root(&PAGING.lock(), address_space).is_ok()
}
pub fn switch_to(address_space: AddressSpace) {
    if Cr3::read().0 == address_space.level_4_frame {
        return;
    }
    // SAFETY: `address_space.level_4_frame` names a valid level-4 page-table
    // frame for an address space this kernel owns; loading it into CR3 switches
    // to a complete, correct hierarchy.
    unsafe { Cr3::write(address_space.level_4_frame, Cr3Flags::empty()) };
}

fn mapper_for(
    paging: &PagingState,
    address_space: AddressSpace,
) -> Result<OffsetPageTable<'static>, MapRangeError> {
    let table = page_table_at_mut(
        paging.physical_memory_offset,
        address_space.level_4_frame.start_address().as_u64(),
    )
    .ok_or(MapRangeError::MappingFailed)?;
    // SAFETY: `table` is the uniquely borrowed level-4 table of `address_space`
    // (see `page_table_at_mut`) and the offset is the bootloader direct-map base.
    Ok(unsafe { OffsetPageTable::new(table, VirtAddr::new(paging.physical_memory_offset)) })
}

fn page_table_at(offset: u64, physical: u64) -> Option<&'static PageTable> {
    let address = offset.checked_add(physical)?;
    // SAFETY: `offset` is the bootloader direct-map base and `physical` is a
    // page-table frame address, so `address` points at that table, which lives
    // for the whole kernel lifetime; borrowed shared.
    Some(unsafe { &*(address as *const PageTable) })
}

fn page_table_at_mut(offset: u64, physical: u64) -> Option<&'static mut PageTable> {
    let address = offset.checked_add(physical)?;
    // SAFETY: as `page_table_at`, but callers hold the PAGING lock so this
    // `&mut` is the only live mutable view of that page table.
    Some(unsafe { &mut *(address as *mut PageTable) })
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UserMemoryError {
    AddressOverflow,
    NotMapped,
    PermissionDenied,
}

/// Reject a syscall range that leaves the canonical lower half before any
/// page-table walk, like Linux's `access_ok()`.
fn check_current_user_range(start: u64, length: usize) -> Result<(), UserMemoryError> {
    crate::user_address::check_user_range(start, length).map_err(|error| match error {
        crate::user_address::RangeError::Overflow => UserMemoryError::AddressOverflow,
        crate::user_address::RangeError::OutsideUser => UserMemoryError::PermissionDenied,
    })
}

pub fn copy_from_current_user(start: u64, destination: &mut [u8]) -> Result<(), UserMemoryError> {
    copy_current_user(start, destination, false)
}

pub fn copy_to_current_user(start: u64, source: &[u8]) -> Result<(), UserMemoryError> {
    check_current_user_range(start, source.len())?;
    let mut copied = 0;
    while copied < source.len() {
        let paging = PAGING.lock();
        let address_space = AddressSpace {
            level_4_frame: Cr3::read().0,
        };
        let mapper = mapper_for(&paging, address_space).map_err(|_| UserMemoryError::NotMapped)?;
        let virtual_address = start
            .checked_add(copied as u64)
            .ok_or(UserMemoryError::AddressOverflow)?;
        let (physical_address, count, flags) =
            match translated_chunk(&mapper, virtual_address, source.len() - copied) {
                Ok(chunk) => chunk,
                Err(UserMemoryError::NotMapped) => {
                    drop(paging);
                    if crate::task::try_handle_file_fault(virtual_address, true) {
                        continue;
                    }
                    return Err(UserMemoryError::NotMapped);
                }
                Err(error) => return Err(error),
            };
        if !flags.contains(PageTableFlags::USER_ACCESSIBLE) {
            return Err(UserMemoryError::PermissionDenied);
        }
        if !flags.contains(PageTableFlags::WRITABLE) {
            // Fault resolution acquires PAGING itself. Re-translate after it
            // replaces a shared frame so writes use the private physical page.
            drop(paging);
            if crate::task::try_handle_cow_fault(virtual_address) {
                continue;
            }
            return Err(UserMemoryError::PermissionDenied);
        }
        let destination = paging
            .physical_memory_offset
            .checked_add(physical_address)
            .ok_or(UserMemoryError::AddressOverflow)? as *mut u8;
        // SAFETY: the range was access_ok-checked, the page is USER_ACCESSIBLE
        // and WRITABLE (verified above), `count` is clamped to this one page, and
        // the PAGING lock keeps its frame live; `destination` is its direct-map
        // address and `source` is a disjoint kernel slice.
        unsafe {
            core::ptr::copy_nonoverlapping(source[copied..].as_ptr(), destination, count);
        }
        copied += count;
    }
    Ok(())
}

fn copy_current_user(
    start: u64,
    destination: &mut [u8],
    require_writable: bool,
) -> Result<(), UserMemoryError> {
    check_current_user_range(start, destination.len())?;
    let mut copied = 0;
    while copied < destination.len() {
        let paging = PAGING.lock();
        let address_space = AddressSpace {
            level_4_frame: Cr3::read().0,
        };
        let mapper = mapper_for(&paging, address_space).map_err(|_| UserMemoryError::NotMapped)?;
        let virtual_address = start
            .checked_add(copied as u64)
            .ok_or(UserMemoryError::AddressOverflow)?;
        let (physical_address, count, flags) =
            match translated_chunk(&mapper, virtual_address, destination.len() - copied) {
                Ok(chunk) => chunk,
                Err(UserMemoryError::NotMapped) => {
                    drop(paging);
                    if crate::task::try_handle_file_fault(virtual_address, require_writable) {
                        continue;
                    }
                    return Err(UserMemoryError::NotMapped);
                }
                Err(error) => return Err(error),
            };
        if !flags.contains(PageTableFlags::USER_ACCESSIBLE)
            || (require_writable && !flags.contains(PageTableFlags::WRITABLE))
        {
            return Err(UserMemoryError::PermissionDenied);
        }
        let source = paging
            .physical_memory_offset
            .checked_add(physical_address)
            .ok_or(UserMemoryError::AddressOverflow)? as *const u8;
        // SAFETY: the range was access_ok-checked, the page is USER_ACCESSIBLE
        // (and WRITABLE when required, verified above), `count` is clamped to
        // this one page, and the PAGING lock keeps its frame live; `source` is
        // its direct-map address and `destination` is a disjoint kernel slice.
        unsafe {
            core::ptr::copy_nonoverlapping(source, destination[copied..].as_mut_ptr(), count);
        }
        copied += count;
    }
    Ok(())
}

fn translated_chunk(
    mapper: &OffsetPageTable<'static>,
    virtual_address: u64,
    remaining: usize,
) -> Result<(u64, usize, PageTableFlags), UserMemoryError> {
    // Callers bound the range first; never panic on a non-canonical address.
    let address =
        VirtAddr::try_new(virtual_address).map_err(|_| UserMemoryError::PermissionDenied)?;
    match mapper.translate(address) {
        TranslateResult::Mapped {
            frame,
            offset,
            flags,
        } => {
            let available = usize::try_from(frame.size() - offset)
                .map_err(|_| UserMemoryError::AddressOverflow)?;
            let count = core::cmp::min(available, remaining);
            let physical = frame
                .start_address()
                .as_u64()
                .checked_add(offset)
                .ok_or(UserMemoryError::AddressOverflow)?;
            Ok((physical, count, flags))
        }
        TranslateResult::NotMapped | TranslateResult::InvalidFrameAddress(_) => {
            Err(UserMemoryError::NotMapped)
        }
    }
}
pub fn stats() -> Stats {
    PAGING.lock().stats()
}

/// Stage 8.4 shared-memory backing-page allocation. The object owns the
/// initial frame reference; each user mapping takes an additional reference
/// through the existing bounded frame-reference table.
pub fn allocate_shared_frame() -> Option<u64> {
    allocate_file_frame(&[0; 4096])
}

/// Stage 8.4 map one shared backing page into a user address space. Shared
/// memory is always NX; writable mappings are permitted only after the IPC
/// capability layer has checked WRITE authority.
pub fn map_shared_frame(space: AddressSpace, address: u64, physical: u64, writable: bool) -> bool {
    map_file_frame(space, address, physical, writable)
}

/// Drop the shared-memory object's ownership reference to a backing frame.
pub fn release_shared_frame(frame: u64) -> bool {
    release_file_frame(frame)
}

/// Frame-cache ownership: one reference is retained by the cache itself.
pub fn allocate_file_frame(bytes: &[u8; 4096]) -> Option<u64> {
    let frame = memory::allocate_frame()?;
    let physical = frame.start_address().as_u64();
    let paging = PAGING.lock();
    let destination = paging.physical_memory_offset.checked_add(physical)? as *mut u8;
    // SAFETY: `destination` is the direct-map address of the freshly allocated
    // frame (held live under PAGING); `bytes` is exactly one 4 KiB page and
    // disjoint from the frame, so the copy is in bounds and non-overlapping.
    unsafe {
        core::ptr::copy_nonoverlapping(bytes.as_ptr(), destination, 4096);
    }
    Some(physical)
}

pub fn map_private_frame_from_bytes(
    space: AddressSpace,
    address: u64,
    bytes: &[u8; 4096],
    writable: bool,
) -> bool {
    let Some(frame) = memory::allocate_frame() else {
        return false;
    };
    let paging = PAGING.lock();
    let Ok(mut mapper) = mapper_for(&paging, space) else {
        let _ = memory::deallocate_frame(frame);
        return false;
    };
    let Ok(page) = Page::<Size4KiB>::from_start_address(VirtAddr::new(address)) else {
        let _ = memory::deallocate_frame(frame);
        return false;
    };
    if mapper.translate_addr(page.start_address()).is_some() {
        let _ = memory::deallocate_frame(frame);
        return false;
    }
    let Some(destination) = paging
        .physical_memory_offset
        .checked_add(frame.start_address().as_u64())
        .map(|address| address as *mut u8)
    else {
        let _ = memory::deallocate_frame(frame);
        return false;
    };
    // SAFETY: `destination` is the direct-map address of the freshly allocated
    // frame (held live under PAGING); `bytes` is exactly one 4 KiB page and
    // disjoint from the frame.
    unsafe {
        core::ptr::copy_nonoverlapping(bytes.as_ptr(), destination, 4096);
    }
    let mut allocator = memory::allocator();
    let flags = user_flags(writable, false);
    // SAFETY: held under PAGING; `page` was verified unmapped, `frame` is the
    // freshly allocated unique frame just filled, and the allocator supplies
    // unique table frames.
    match unsafe {
        mapper.map_to_with_table_flags(page, frame, flags, ancestor_flags(flags), &mut *allocator)
    } {
        Ok(flush) => {
            if Cr3::read().0 == space.level_4_frame {
                flush.flush();
                crate::smp::shootdown();
            } else {
                flush.ignore();
                crate::smp::shootdown();
            }
            true
        }
        Err(_) => {
            let _ = memory::deallocate_frame(frame);
            false
        }
    }
}
pub fn file_frame_references(frame: u64) -> u32 {
    COW_TABLE.lock().refcount(frame)
}
pub fn release_file_frame(frame: u64) -> bool {
    let Ok(frame) = PhysFrame::from_start_address(x86_64::PhysAddr::new(frame)) else {
        return false;
    };
    release_frame(frame)
}
pub fn read_file_frame(frame: u64, offset: usize, bytes: &mut [u8]) {
    assert!(offset <= 4096 && bytes.len() <= 4096 - offset);
    let paging = PAGING.lock();
    // SAFETY: `offset + bytes.len() <= 4096` (asserted above), so the source
    // stays within the single direct-mapped `frame`, which the PAGING lock keeps
    // live; `bytes` is a disjoint kernel slice.
    unsafe {
        core::ptr::copy_nonoverlapping(
            (paging.physical_memory_offset + frame + offset as u64) as *const u8,
            bytes.as_mut_ptr(),
            bytes.len(),
        );
    }
}
pub fn write_file_frame(frame: u64, offset: usize, bytes: &[u8]) {
    assert!(offset <= 4096 && bytes.len() <= 4096 - offset);
    let paging = PAGING.lock();
    // SAFETY: `offset + bytes.len() <= 4096` (asserted above), so the
    // destination stays within the single direct-mapped `frame`, which the
    // PAGING lock keeps live; `bytes` is a disjoint kernel slice.
    unsafe {
        core::ptr::copy_nonoverlapping(
            bytes.as_ptr(),
            (paging.physical_memory_offset + frame + offset as u64) as *mut u8,
            bytes.len(),
        );
    }
}
pub fn map_file_frame(space: AddressSpace, address: u64, physical: u64, writable: bool) -> bool {
    let paging = PAGING.lock();
    let Ok(mut mapper) = mapper_for(&paging, space) else {
        return false;
    };
    let Ok(page) = Page::<Size4KiB>::from_start_address(VirtAddr::new(address)) else {
        return false;
    };
    if mapper.translate_addr(page.start_address()).is_some() {
        return false;
    }
    let Ok(frame) = PhysFrame::from_start_address(x86_64::PhysAddr::new(physical)) else {
        return false;
    };
    let mut refs = COW_TABLE.lock();
    let mut allocator = memory::allocator();
    if refs.share(physical).is_err() {
        return false;
    }
    let flags = user_flags(writable, false);
    // SAFETY: held under PAGING; `page` was verified unmapped, `frame` is the
    // shared file frame whose reference was just taken, and the allocator
    // supplies unique table frames.
    match unsafe {
        mapper.map_to_with_table_flags(page, frame, flags, ancestor_flags(flags), &mut *allocator)
    } {
        Ok(flush) => {
            if Cr3::read().0 == space.level_4_frame {
                flush.flush();
                crate::smp::shootdown();
            } else {
                flush.ignore();
                crate::smp::shootdown();
            }
            true
        }
        Err(_) => {
            let _ = refs.release(physical);
            false
        }
    }
}

pub fn user_frame_in(space: AddressSpace, address: u64) -> Option<u64> {
    let paging = PAGING.lock();
    let mapper = mapper_for(&paging, space).ok()?;
    mapper
        .translate_addr(VirtAddr::new(address & !4095))
        .map(|frame| frame.as_u64())
}

/// Boot-only exhaustion test: run before scheduling, with no shared frames live.
pub fn frame_ownership_self_test() -> bool {
    const BASE: u64 = 0x4000_000e_0000;
    let baseline = memory::stats().allocated_frames;
    if COW_TABLE.lock().entries.iter().any(|entry| entry.occupied) {
        return false;
    }
    let Some(source) = create_user_address_space(BASE) else {
        return false;
    };
    let Some(destination) = create_user_address_space(BASE) else {
        return false;
    };
    if map_user_range_in(source, BASE, 4096, true, false).is_err()
        || write_user_bytes(source, BASE, &[0x71]).is_err()
    {
        return false;
    }
    let before_failure = memory::stats().allocated_frames;
    let overflow_rejected = {
        let mut table = COW_TABLE.lock();
        for (index, entry) in table.entries.iter_mut().enumerate() {
            *entry = CowEntry {
                frame: 0x1000_0000_0000 + (index as u64 * 4096),
                refcount: 2,
                occupied: true,
            };
        }
        let frame = table.entries[0].frame;
        table.entries[0].refcount = u32::MAX;
        table.share(frame) == Err(MapRangeError::OutOfFrames)
            && table.entries[0].refcount == u32::MAX
    };
    let failed_safely = share_user_range_in(source, destination, BASE, 4096, true, false)
        == Err(MapRangeError::OutOfFrames)
        && memory::stats().allocated_frames == before_failure
        && user_range_is_unmapped_in(destination, BASE, 4096);
    // Remove only the artificial entries installed above, before normal cleanup.
    for entry in COW_TABLE.lock().entries.iter_mut() {
        *entry = CowEntry::empty();
    }
    let mut byte = [0];
    let intact = read_user_bytes_in(source, BASE, &mut byte).is_ok()
        && byte == [0x71]
        && user_range_has_protection_in(source, BASE, 4096, true, false);
    let cleaned = discard_empty_user_address_space(destination)
        && destroy_user_address_space(source, &[(BASE, 4096)]).is_ok();
    overflow_rejected
        && failed_safely
        && intact
        && cleaned
        && memory::stats().allocated_frames == baseline
}

/// Map a device-register page through a bounded kernel MMIO window, uncached
/// and NX. Low physical pages retain the historical fixed alias; high BAR
/// pages use a separately bounded virtual slot.
///
/// This legacy API creates a shared, non-revocable mapping. New PCI drivers
/// must use [`map_mmio_owned`] so teardown can revoke authority safely.
pub fn map_mmio(physical: u64) -> Result<u64, MapRangeError> {
    let mut state = PAGING.lock();
    let physical_page = physical & !(Size4KiB::SIZE - 1);
    let frame = PhysFrame::containing_address(x86_64::PhysAddr::new(physical_page));
    if let Some(entry) = state
        .mmio
        .iter_mut()
        .find(|entry| entry.occupied && entry.physical == physical_page)
    {
        // A raw user of an owned page makes that page permanently shared. The
        // owner token is invalidated rather than allowing teardown to unmap a
        // translation that another subsystem may still use.
        entry.owner = 0;
        return Ok(entry.virtual_address);
    }
    let slot = state
        .mmio
        .iter()
        .position(|entry| !entry.occupied)
        .ok_or(MapRangeError::OutOfFrames)?;
    let virtual_address = mmio_virtual_address(physical_page, slot)?;
    let page = Page::<Size4KiB>::containing_address(VirtAddr::new(virtual_address));
    let mapper = state.mapper.as_mut().ok_or(MapRangeError::NotInitialized)?;
    if mapper.translate_addr(page.start_address()).is_some() {
        return Err(MapRangeError::AlreadyMapped);
    }
    let mut allocator = memory::allocator();
    // SAFETY: held under PAGING; the MMIO `page` was verified unmapped and
    // `frame` is the caller's device-register frame. The flags map it
    // non-cacheable, writable and no-execute, and the allocator supplies unique
    // table frames.
    unsafe {
        mapper.map_to(
            page,
            frame,
            PageTableFlags::PRESENT
                | PageTableFlags::WRITABLE
                | PageTableFlags::NO_CACHE
                | PageTableFlags::NO_EXECUTE,
            &mut *allocator,
        )
    }
    .map_err(|_| MapRangeError::MappingFailed)?
    .flush();
    let generation = state.mmio[slot].generation.wrapping_add(1).max(1);
    state.mmio[slot] = MmioEntry {
        physical: physical_page,
        virtual_address,
        owner: 0,
        generation,
        occupied: true,
    };
    Ok(virtual_address)
}

fn mmio_virtual_address(physical_page: u64, slot: usize) -> Result<u64, MapRangeError> {
    if let Some(virtual_address) = MMIO_FIXED_VIRTUAL_BASE.checked_add(physical_page) {
        return Ok(virtual_address);
    }
    let slot_offset = u64::try_from(slot)
        .ok()
        .and_then(|slot| slot.checked_mul(PAGE_BYTES))
        .ok_or(MapRangeError::InvalidRange)?;
    MMIO_HIGH_VIRTUAL_BASE
        .checked_add(slot_offset)
        .ok_or(MapRangeError::InvalidRange)
}

/// Create a revocable mapping for one device-register page.
///
/// A page already mapped through the legacy shared API is rejected. This
/// conservative rule prevents an owner from later unmapping a translation
/// whose users are not represented by the owner token.
#[cfg_attr(
    not(any(not(feature = "qemu-test"), feature = "stage13-12-test")),
    expect(
        dead_code,
        reason = "used by PCI driver lifecycle on freestanding target"
    )
)]
pub fn map_mmio_owned(physical: u64, owner: u32) -> Result<OwnedMmioMapping, MapRangeError> {
    if owner == 0 {
        return Err(MapRangeError::InvalidRange);
    }
    let mut state = PAGING.lock();
    let physical_page = physical & !(Size4KiB::SIZE - 1);
    if state
        .mmio
        .iter()
        .any(|entry| entry.occupied && entry.physical == physical_page)
    {
        return Err(MapRangeError::AlreadyMapped);
    }
    let slot = state
        .mmio
        .iter()
        .position(|entry| !entry.occupied)
        .ok_or(MapRangeError::OutOfFrames)?;
    let virtual_address = mmio_virtual_address(physical_page, slot)?;
    let mapper = state.mapper.as_mut().ok_or(MapRangeError::NotInitialized)?;
    let page = Page::<Size4KiB>::containing_address(VirtAddr::new(virtual_address));
    if mapper.translate_addr(page.start_address()).is_some() {
        return Err(MapRangeError::AlreadyMapped);
    }
    let frame = PhysFrame::containing_address(x86_64::PhysAddr::new(physical_page));
    // SAFETY: held under PAGING; the MMIO `page` was verified unmapped and
    // `frame` is the owner's device-register frame. Mapped non-cacheable,
    // writable and no-execute with a unique-table allocator.
    unsafe {
        mapper.map_to(
            page,
            frame,
            PageTableFlags::PRESENT
                | PageTableFlags::WRITABLE
                | PageTableFlags::NO_CACHE
                | PageTableFlags::NO_EXECUTE,
            &mut *memory::allocator(),
        )
    }
    .map_err(|_| MapRangeError::MappingFailed)?
    .flush();
    let generation = state.mmio[slot].generation.wrapping_add(1).max(1);
    state.mmio[slot] = MmioEntry {
        physical: physical_page,
        virtual_address,
        owner,
        generation,
        occupied: true,
    };
    Ok(OwnedMmioMapping {
        slot: slot as u16,
        generation,
        physical: physical_page,
        virtual_address,
        owner,
    })
}

/// Release one owner-scoped device-register mapping after device quiescence.
#[cfg_attr(
    not(any(not(feature = "qemu-test"), feature = "stage13-12-test")),
    expect(
        dead_code,
        reason = "used by PCI driver lifecycle on freestanding target"
    )
)]
pub fn release_mmio_owned(mapping: OwnedMmioMapping) -> Result<(), MapRangeError> {
    let mut state = PAGING.lock();
    let entry = state
        .mmio
        .get(usize::from(mapping.slot))
        .copied()
        .ok_or(MapRangeError::InvalidRange)?;
    if !entry.occupied
        || entry.owner != mapping.owner
        || entry.generation != mapping.generation
        || entry.physical != mapping.physical
    {
        return Err(MapRangeError::InvalidRange);
    }
    let mapper = state.mapper.as_mut().ok_or(MapRangeError::NotInitialized)?;
    let page = Page::<Size4KiB>::containing_address(VirtAddr::new(mapping.virtual_address));
    let expected = PhysFrame::containing_address(x86_64::PhysAddr::new(mapping.physical));
    if mapper
        .translate_addr(page.start_address())
        .map(PhysFrame::<Size4KiB>::containing_address)
        != Some(expected)
    {
        return Err(MapRangeError::NotMapped);
    }
    let (removed, flush) = mapper.unmap(page).map_err(|_| MapRangeError::NotMapped)?;
    if removed != expected {
        return Err(MapRangeError::InvalidRange);
    }
    flush.flush();
    state.mmio[usize::from(mapping.slot)].occupied = false;
    drop(state);
    crate::smp::shootdown();
    Ok(())
}

/// Revoke every owner-scoped MMIO page before releasing a PCI function.
#[cfg_attr(
    not(any(not(feature = "qemu-test"), feature = "stage13-12-test")),
    expect(
        dead_code,
        reason = "used by PCI driver lifecycle on freestanding target"
    )
)]
pub fn revoke_mmio_owner(owner: u32) -> Result<(), MapRangeError> {
    if owner == 0 {
        return Err(MapRangeError::InvalidRange);
    }
    let mut state = PAGING.lock();
    let mut changed = false;
    for index in 0..MAX_MMIO_MAPPINGS {
        let entry = state.mmio[index];
        if !entry.occupied || entry.owner != owner {
            continue;
        }
        let mapper = state.mapper.as_mut().ok_or(MapRangeError::NotInitialized)?;
        let virtual_address = entry.virtual_address;
        let page = Page::<Size4KiB>::containing_address(VirtAddr::new(virtual_address));
        let expected = PhysFrame::containing_address(x86_64::PhysAddr::new(entry.physical));
        if mapper
            .translate_addr(page.start_address())
            .map(PhysFrame::<Size4KiB>::containing_address)
            != Some(expected)
        {
            return Err(MapRangeError::NotMapped);
        }
        let (removed, flush) = mapper.unmap(page).map_err(|_| MapRangeError::NotMapped)?;
        if removed != expected {
            return Err(MapRangeError::InvalidRange);
        }
        flush.flush();
        state.mmio[index].occupied = false;
        changed = true;
    }
    drop(state);
    if changed {
        crate::smp::shootdown();
    }
    Ok(())
}

/// Replace a shared kernel test mapping, retiring its old frame only after all
/// online CPUs have invalidated cached translations. Used by the SMP regression.
pub fn replace_smp_test_page(address: u64, value: u64) {
    x86_64::instructions::interrupts::without_interrupts(|| {
        let mut state = PAGING.lock();
        let offset = state.physical_memory_offset;
        let mapper = state.mapper.as_mut().expect("paging initialized");
        let mut allocator = memory::allocator();
        let replacement = allocator.allocate_frame().expect("SMP replacement frame");
        // SAFETY: the direct-map address of the freshly allocated `replacement`
        // frame is valid and 8-byte aligned (page-aligned), so the volatile u64
        // write is in bounds.
        unsafe {
            ((offset + replacement.start_address().as_u64()) as *mut u64).write_volatile(value);
        }
        let page = Page::<Size4KiB>::containing_address(VirtAddr::new(address));
        let (old, flush) = mapper.unmap(page).expect("SMP test page mapped");
        flush.ignore();
        // SAFETY: held under PAGING; `page` was just unmapped and `replacement`
        // is the freshly allocated unique frame filled above, mapped with a
        // unique-table allocator.
        unsafe {
            mapper.map_to(
                page,
                replacement,
                PageTableFlags::PRESENT | PageTableFlags::WRITABLE | PageTableFlags::NO_EXECUTE,
                &mut *allocator,
            )
        }
        .expect("SMP remap")
        .flush();
        crate::smp::shootdown();
        assert!(allocator.deallocate_frame(old));
    });
}
pub fn remove_smp_test_page(address: u64) {
    x86_64::instructions::interrupts::without_interrupts(|| {
        let mut state = PAGING.lock();
        let page = Page::<Size4KiB>::containing_address(VirtAddr::new(address));
        let (frame, flush) = state
            .mapper
            .as_mut()
            .unwrap()
            .unmap(page)
            .expect("SMP cleanup");
        flush.flush();
        crate::smp::shootdown();
        assert!(memory::deallocate_frame(frame));
    });
}
