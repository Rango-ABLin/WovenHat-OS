use bootloader_api::info::MemoryRegion;

const RSDP_V1_LENGTH: usize = 20;
const RSDP_V2_LENGTH: usize = 36;
const SDT_HEADER_LENGTH: usize = 36;
const MAX_TABLE_LENGTH: usize = 64 * 1024;
const MAX_TABLES: usize = 256;
const MADT_HEADER_LENGTH: usize = SDT_HEADER_LENGTH + 8;
const SRAT_HEADER_LENGTH: usize = SDT_HEADER_LENGTH + 12;
const MAX_MADT_ENTRIES: usize = 256;
const MAX_MADT_ENTRY_LENGTH: usize = u8::MAX as usize;
const MAX_SRAT_MEMORY_AFFINITIES: usize = 16;
const MCFG_HEADER_LENGTH: usize = SDT_HEADER_LENGTH + 8;
const MCFG_ALLOCATION_LENGTH: usize = 16;
pub const MAX_MCFG_ALLOCATIONS: usize = 8;
const MAX_AML_TABLES: usize = 16;
const TPM2_TABLE_LENGTH: usize = SDT_HEADER_LENGTH + 16;
const DMAR_HEADER_LENGTH: usize = SDT_HEADER_LENGTH + 12;
const MAX_DMAR_UNITS: usize = 8;
const MAX_DMAR_RESERVED: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Missing,
    OutOfRange,
    InvalidSignature,
    InvalidChecksum,
    InvalidLength,
    AddressOverflow,
}

/// What ACPI says about turning the machine off and resetting it
/// (Stage 13.20), from the FADT and the `\_S5` object.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Power {
    /// PM1a/PM1b control register I/O ports (0 when absent).
    pub pm1a_control: u16,
    pub pm1b_control: u16,
    /// The SMI command port and the value that hands the machine to ACPI.
    pub smi_command: u16,
    pub acpi_enable: u8,
    /// The FADT reset register, when the firmware says it works:
    /// (address space, address, value).
    pub reset: Option<(u8, u64, u8)>,
    /// `\_S5` sleep types for PM1a and PM1b.
    pub s5: Option<(u8, u8)>,
    /// `\_S3` sleep types for suspend-to-RAM, when firmware advertises it.
    pub s3: Option<(u8, u8)>,
    /// ACPI PM timer I/O port (0 when absent).
    pub pm_timer: u16,
    /// The PM timer counts in 32 bits rather than 24 (FADT flags bit 8).
    pub pm_timer_32: bool,
    /// Validated FACS location and existing firmware waking vectors.
    pub facs: Option<Facs>,
}

/// The bounded FACS fields needed before an S3 transition can be attempted.
/// FACS is not an SDT and therefore has no checksum; its signature, length,
/// and containing firmware memory region are still validated before this is
/// retained.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Facs {
    pub address: u64,
    pub length: u32,
    pub version: u8,
    pub waking_vector_32: u32,
    pub waking_vector_64: u64,
}

/// The power information found at boot.
static POWER: spin::Mutex<Option<Power>> = spin::Mutex::new(None);
static FACS_WAKE_LOCK: spin::Mutex<()> = spin::Mutex::new(());

/// What ACPI discovery found about power-off and reset, if it ran.
pub fn power() -> Option<Power> {
    *POWER.lock()
}

/// Ownership token for the FACS waking-vector mutation. The previous values
/// are retained so an aborted suspend can restore firmware state exactly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FacsWakeVector {
    address: u64,
    previous_32: u32,
    previous_64: u64,
}

fn patch_facs_vectors(bytes: &mut [u8; 64], target: u64) -> Option<(u32, u64)> {
    let target_32 = u32::try_from(target).ok()?;
    let previous_32 = read_u32(bytes, 12);
    let previous_64 = read_u64(bytes, 24);
    bytes[12..16].copy_from_slice(&target_32.to_le_bytes());
    bytes[24..32].copy_from_slice(&target.to_le_bytes());
    Some((previous_32, previous_64))
}

/// Install both ACPI waking-vector forms to the same low physical trampoline.
/// The FACS was range-validated during discovery; the direct physical map is
/// used only for these fixed, volatile firmware fields.
pub(crate) fn install_facs_wake_vector(target: u64) -> Option<FacsWakeVector> {
    if target == 0 || target & 0xfff != 0 {
        return None;
    }
    let power = power()?;
    let facs = power.facs?;
    let offset = crate::paging::physical_memory_offset()?;
    let address = offset.checked_add(facs.address)?;
    let _guard = FACS_WAKE_LOCK.lock();
    let mut bytes = [0_u8; 64];
    // SAFETY: discovery validated the complete 64-byte FACS range and the
    // direct map is the bootloader-provided mapping of firmware memory.
    unsafe {
        for (index, byte) in bytes.iter_mut().enumerate() {
            *byte = (address as *const u8).add(index).read_volatile();
        }
    }
    let (previous_32, previous_64) = patch_facs_vectors(&mut bytes, target)?;
    // SAFETY: the same validated FACS fields are written back as volatile
    // firmware-visible values; interrupts cannot interleave this transaction.
    x86_64::instructions::interrupts::without_interrupts(|| unsafe {
        (address as *mut u32)
            .add(3)
            .write_volatile(u32::from_le_bytes(
                bytes[12..16].try_into().expect("fixed FACS field"),
            ));
        (address as *mut u64)
            .add(3)
            .write_volatile(u64::from_le_bytes(
                bytes[24..32].try_into().expect("fixed FACS field"),
            ));
    });
    Some(FacsWakeVector {
        address: facs.address,
        previous_32,
        previous_64,
    })
}

pub(crate) fn restore_facs_wake_vector(vector: FacsWakeVector) -> bool {
    let Some(offset) = crate::paging::physical_memory_offset() else {
        return false;
    };
    let Some(address) = offset.checked_add(vector.address) else {
        return false;
    };
    let _guard = FACS_WAKE_LOCK.lock();
    // SAFETY: the token was created only after discovery validated this FACS
    // range; restore uses the exact two fields captured by that token.
    x86_64::instructions::interrupts::without_interrupts(|| unsafe {
        (address as *mut u32)
            .add(3)
            .write_volatile(vector.previous_32);
        (address as *mut u64)
            .add(3)
            .write_volatile(vector.previous_64);
    });
    true
}

#[cfg(feature = "stage25-9-test")]
pub fn facs_wake_vector_self_test() -> bool {
    let mut bytes = [0_u8; 64];
    bytes[12..16].copy_from_slice(&0x0009_8000_u32.to_le_bytes());
    bytes[24..32].copy_from_slice(&0x0000_0000_0009_8000_u64.to_le_bytes());
    let Some((previous_32, previous_64)) = patch_facs_vectors(&mut bytes, 0x0008_0000) else {
        return false;
    };
    let installed = read_u32(&bytes, 12) == 0x0008_0000 && read_u64(&bytes, 24) == 0x0008_0000;
    bytes[12..16].copy_from_slice(&previous_32.to_le_bytes());
    bytes[24..32].copy_from_slice(&previous_64.to_le_bytes());
    installed
        && read_u32(&bytes, 12) == 0x0009_8000
        && read_u64(&bytes, 24) == 0x0009_8000
        && patch_facs_vectors(&mut bytes, 0x1_0000_0000).is_none()
}

#[derive(Clone, Copy, Default)]
pub struct MemoryAffinity {
    pub domain: u32,
    pub base: u64,
    pub length: u64,
}

pub const MAX_PCI_ROOT_RESOURCES: usize = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PciRootResourceKind {
    Io,
    Memory,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PciRootResource {
    pub kind: PciRootResourceKind,
    pub base: u64,
    pub length: u64,
    pub translation_offset: u64,
    pub prefetchable: bool,
    pub address_width: u8,
}

impl Default for PciRootResource {
    fn default() -> Self {
        Self {
            kind: PciRootResourceKind::Memory,
            base: 0,
            length: 0,
            translation_offset: 0,
            prefetchable: false,
            address_width: 0,
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct McfgAllocation {
    pub base_address: u64,
    pub segment_group: u16,
    pub start_bus: u8,
    pub end_bus: u8,
}

/// Validated location and interface advertised by the firmware TPM2 table.
/// Presence is inventory only; callers must still perform an authenticated
/// TPM protocol exchange before treating any result as a trust root.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Tpm2Info {
    pub platform_class: u16,
    pub control_area: u64,
    pub start_method: u32,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct AmlTable {
    address: u64,
    length: usize,
}

/// A checksummed VT-d table. These descriptors convey firmware topology
/// only and are never evidence that hardware translation is active.
#[derive(Clone, Copy, Default)]
pub struct Dmar {
    pub address_bits: u8,
    pub flags: u8,
    pub units: [Option<DmarUnit>; MAX_DMAR_UNITS],
    pub reserved: [Option<DmarReserved>; MAX_DMAR_RESERVED],
    pub other_records: usize,
}

#[derive(Clone, Copy)]
pub struct DmarUnit {
    pub segment: u16,
    pub register_base: u64,
    pub include_all: bool,
    pub scopes: DmarScopes,
}

#[derive(Clone, Copy)]
pub struct DmarReserved {
    pub segment: u16,
    pub base: u64,
    pub inclusive_limit: u64,
    pub scopes: DmarScopes,
}

/// Validated range of device-scope records relative to the original table.
#[derive(Clone, Copy)]
pub struct DmarScopes {
    pub table_address: u64,
    pub offset: usize,
    pub length: usize,
}

#[derive(Clone, Copy, Default)]
pub struct Summary {
    pub revision: u8,
    pub tables: u16,
    pub apic: bool,
    pub local_apic_address: u64,
    pub enabled_processors: u16,
    pub processor_ids: [u32; 16],
    /// NUMA proximity domain for each `processor_ids` entry. Zero is the
    /// firmware/default domain when SRAT has no CPU affinity record.
    pub processor_domains: [u32; 16],
    pub numa_domains: u16,
    pub memory_affinities: [MemoryAffinity; MAX_SRAT_MEMORY_AFFINITIES],
    pub memory_affinity_count: usize,
    pub processor_count: usize,
    pub io_apic_address: u32,
    pub io_apic_gsi_base: u32,
    pub isa_gsi: [Option<(u32, u16)>; 16],
    pub io_apics: u16,
    pub interrupt_overrides: u16,
    pub madt_entries: u16,
    pub fadt: bool,
    pub power: Power,
    pub dsdt_address: u64,
    pub dsdt_length: usize,
    // SSDTs extend the DSDT namespace. Retain their validated table bounds so
    // the bounded AML namespace pass can consume every firmware definition
    // block without rescanning the XSDT/RSDT or inventing PCI resources.
    aml_tables: [AmlTable; MAX_AML_TABLES],
    aml_table_count: usize,
    pub hpet: bool,
    pub mcfg: bool,
    pub mcfg_allocations: [McfgAllocation; MAX_MCFG_ALLOCATIONS],
    pub mcfg_allocation_count: usize,
    /// PCI root-bridge resource windows supplied by a firmware namespace
    /// evaluator (ACPI _CRS on ACPI platforms). Raw SDT discovery does not
    /// synthesize these from MCFG or SRAT.
    pub pci_root_resources: [PciRootResource; MAX_PCI_ROOT_RESOURCES],
    pub pci_root_resource_count: usize,
    pub truncated: bool,
    pub tpm2: Option<Tpm2Info>,
    pub dmar: Option<Dmar>,
    pub dmar_invalid: bool,
}

pub fn discover(
    physical_offset: u64,
    rsdp_address: Option<u64>,
    regions: &[MemoryRegion],
) -> Result<Summary, Error> {
    let rsdp_address = rsdp_address.ok_or(Error::Missing)?;
    let mut rsdp = [0_u8; RSDP_V2_LENGTH];
    read_physical(
        physical_offset,
        rsdp_address,
        &mut rsdp[..RSDP_V1_LENGTH],
        regions,
    )?;
    validate_rsdp_v1(&rsdp[..RSDP_V1_LENGTH])?;

    let revision = rsdp[15];
    let (root_address, entry_size, expected_signature) = if revision >= 2 {
        read_physical(physical_offset, rsdp_address, &mut rsdp, regions)?;
        validate_rsdp_v2(&rsdp)?;
        let xsdt = read_u64(&rsdp, 24);
        if xsdt != 0 {
            (xsdt, 8, *b"XSDT")
        } else {
            (u64::from(read_u32(&rsdp, 16)), 4, *b"RSDT")
        }
    } else {
        (u64::from(read_u32(&rsdp, 16)), 4, *b"RSDT")
    };
    if root_address == 0 {
        return Err(Error::OutOfRange);
    }

    let root = read_sdt_header(physical_offset, root_address, regions)?;
    if root.signature != expected_signature {
        return Err(Error::InvalidSignature);
    }
    validate_sdt_checksum(physical_offset, root_address, root.length, regions)?;
    let payload = root.length - SDT_HEADER_LENGTH;
    if !payload.is_multiple_of(entry_size) {
        return Err(Error::InvalidLength);
    }

    let total_tables = payload / entry_size;
    let scanned = core::cmp::min(total_tables, MAX_TABLES);
    let mut summary = Summary {
        revision,
        truncated: total_tables > MAX_TABLES,
        ..Summary::default()
    };
    let mut srat_tables = [(0_u64, 0_usize); 4];
    let mut srat_count = 0_usize;
    for index in 0..scanned {
        let entry_address = root_address
            .checked_add((SDT_HEADER_LENGTH + index * entry_size) as u64)
            .ok_or(Error::AddressOverflow)?;
        let mut bytes = [0_u8; 8];
        read_physical(
            physical_offset,
            entry_address,
            &mut bytes[..entry_size],
            regions,
        )?;
        let table_address = if entry_size == 8 {
            read_u64(&bytes, 0)
        } else {
            u64::from(read_u32(&bytes, 0))
        };
        let table = read_sdt_header(physical_offset, table_address, regions)?;
        validate_sdt_checksum(physical_offset, table_address, table.length, regions)?;
        summary.tables = summary.tables.saturating_add(1);
        match &table.signature {
            b"APIC" => {
                parse_madt(
                    physical_offset,
                    table_address,
                    table.length,
                    regions,
                    &mut summary,
                )?;
                summary.apic = true;
            }
            b"FACP" => {
                // FADT presence is authoritative even when optional DSDT
                // metadata cannot yet be retained.  DSDT discovery is an
                // incremental Stage 13.2 capability and must not turn an
                // otherwise valid ACPI namespace into ACPI-unavailable,
                // because that would discard MCFG/APIC data and change the
                // PCI initialization path.
                summary.fadt = true;
                let _ = parse_fadt(
                    physical_offset,
                    table_address,
                    table.length,
                    regions,
                    &mut summary,
                );
            }
            b"SSDT" => {
                if summary.aml_table_count < summary.aml_tables.len() {
                    summary.aml_tables[summary.aml_table_count] = AmlTable {
                        address: table_address,
                        length: table.length,
                    };
                    summary.aml_table_count += 1;
                } else {
                    summary.truncated = true;
                }
            }
            b"HPET" => summary.hpet = true,
            b"MCFG" => {
                parse_mcfg(
                    physical_offset,
                    table_address,
                    table.length,
                    regions,
                    &mut summary,
                )?;
                summary.mcfg = true;
            }
            b"SRAT" => {
                if srat_count < srat_tables.len() {
                    srat_tables[srat_count] = (table_address, table.length);
                    srat_count += 1;
                } else {
                    summary.truncated = true;
                }
            }
            b"DMAR" => {
                if summary.dmar.is_some() || summary.dmar_invalid {
                    summary.dmar = None;
                    summary.dmar_invalid = true;
                } else {
                    summary.dmar = parse_dmar(table_address, table.length, |offset, buffer| {
                        let address = table_address.checked_add(offset as u64)
                            .ok_or(Error::AddressOverflow)?;
                        read_physical(physical_offset, address, buffer, regions)
                    }).ok();
                    summary.dmar_invalid = summary.dmar.is_none();
                }
            }
            b"TPM2" => {
                let mut tpm2 = [0_u8; TPM2_TABLE_LENGTH];
                read_physical(physical_offset, table_address, &mut tpm2, regions)?;
                if let Some(info) = parse_tpm2(&tpm2) {
                    summary.tpm2 = Some(info);
                } else {
                    // A malformed TPM table is never a trust source. Keep
                    // the rest of ACPI usable for non-security devices.
                    summary.truncated = true;
                }
            }
            _ => {}
        }
    }
    for (address, length) in srat_tables.into_iter().take(srat_count) {
        parse_srat(physical_offset, address, length, regions, &mut summary)?;
    }

    // Consume the checksum-validated DSDT directly from its validated physical
    // mapping. Publication remains transactional: the namespace walker stages
    // every qualified root resource and copies only after complete success.
    if summary.dsdt_address != 0 && summary.dsdt_length >= SDT_HEADER_LENGTH {
        let table = AmlTable {
            address: summary.dsdt_address,
            length: summary.dsdt_length,
        };
        // PCI-root AML is an optional Stage 13.2 enrichment.  A firmware
        // namespace construct that the bounded evaluator does not yet support
        // must fail closed for aperture publication without discarding the
        // independently validated MADT/APIC topology used to start APs.
        if let Ok(body) = aml_table_body(physical_offset, table, regions) {
            let mut resources = [PciRootResource::default(); MAX_PCI_ROOT_RESOURCES];
            if let Ok((_, count)) = aml_namespace_walk(
                body,
                &summary.mcfg_allocations[..summary.mcfg_allocation_count],
                &mut resources,
            ) {
                summary.pci_root_resources[..count].copy_from_slice(&resources[..count]);
                summary.pci_root_resource_count = count;
            }
        }
    }
    // Stage 13.20: \_S5, from the DSDT or else an SSDT.
    let dsdt = (summary.dsdt_address != 0).then_some(AmlTable {
        address: summary.dsdt_address,
        length: summary.dsdt_length,
    });
    let find_sleep = |state| {
        dsdt.into_iter()
            .chain(
                summary.aml_tables[..summary.aml_table_count]
                    .iter()
                    .copied(),
            )
            .find_map(|table| {
                aml_table_body(physical_offset, table, regions)
                    .ok()
                    .and_then(|body| aml_sleep(body, state))
            })
    };
    summary.power.s5 = find_sleep(5);
    summary.power.s3 = find_sleep(3);
    *POWER.lock() = Some(summary.power);
    Ok(summary)
}

/// Read-only firmware routing for a PCI requester. This does not represent
/// a lease, an active domain or permission to map the reserved addresses.
#[derive(Clone, Copy)]
pub struct DmarRoute {
    pub unit_base: u64,
    pub reserved_count: usize,
    pub reserved: [Option<(u64, u64)>; MAX_DMAR_RESERVED],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DmarRouteError {
    MissingRequester,
    NoUnit,
    AmbiguousUnit,
    InvalidScope,
}

pub fn dmar_route(
    dmar: &Dmar,
    requester: super::pci::Address,
    physical_offset: u64,
    regions: &[MemoryRegion],
) -> Result<DmarRoute, DmarRouteError> {
    let mut ancestry = [super::pci::topology::FunctionAddress::default(); super::pci::topology::MAX_FUNCTIONS];
    let depth = super::pci::requester_path(requester, &mut ancestry)
        .ok_or(DmarRouteError::MissingRequester)?;
    resolve_dmar_route(dmar, &ancestry[..depth], |address, bytes| {
        read_physical(physical_offset, address, bytes, regions)
    })
}

fn resolve_dmar_route(
    dmar: &Dmar,
    ancestry: &[super::pci::topology::FunctionAddress],
    mut read: impl FnMut(u64, &mut [u8]) -> Result<(), Error>,
) -> Result<DmarRoute, DmarRouteError> {
    let segment = ancestry.last().ok_or(DmarRouteError::MissingRequester)?.segment;
    let mut explicit = None;
    let mut fallback = None;
    for unit in dmar.units.iter().flatten().filter(|unit| unit.segment == segment) {
        if unit.include_all {
            fallback = Some(unit.register_base);
        }
        if dmar_scope_contains(unit.scopes, ancestry, &mut read, false)?
            && explicit.replace(unit.register_base).is_some()
        {
            return Err(DmarRouteError::AmbiguousUnit);
        }
    }
    let mut route = DmarRoute {
        unit_base: explicit.or(fallback).ok_or(DmarRouteError::NoUnit)?,
        reserved_count: 0,
        reserved: [None; MAX_DMAR_RESERVED],
    };
    for range in dmar.reserved.iter().flatten().filter(|range| range.segment == segment) {
        if dmar_scope_contains(range.scopes, ancestry, &mut read, true)? {
            route.reserved[route.reserved_count] = Some((range.base, range.inclusive_limit));
            route.reserved_count += 1;
        }
    }
    Ok(route)
}

fn dmar_scope_contains(
    scopes: DmarScopes,
    ancestry: &[super::pci::topology::FunctionAddress],
    read: &mut impl FnMut(u64, &mut [u8]) -> Result<(), Error>,
    reserved: bool,
) -> Result<bool, DmarRouteError> {
    const HEADER_SIZE: usize = 6;
    let mut address = scopes.table_address.checked_add(scopes.offset as u64)
        .ok_or(DmarRouteError::InvalidScope)?;
    let mut remaining = scopes.length;
    let mut matched = false;
    while remaining != 0 {
        let mut header = [0; HEADER_SIZE];
        if remaining < HEADER_SIZE {
            return Err(DmarRouteError::InvalidScope);
        }
        read(address, &mut header).map_err(|_| DmarRouteError::InvalidScope)?;
        let size = usize::from(header[1]);
        if size < HEADER_SIZE + 2 || size > remaining || !(size - HEADER_SIZE).is_multiple_of(2) {
            return Err(DmarRouteError::InvalidScope);
        }
        match header[0] {
            1 | 2 => {
                let mut hops = [0; u8::MAX as usize - HEADER_SIZE];
                let hops = &mut hops[..size - HEADER_SIZE];
                let first_hop = address.checked_add(HEADER_SIZE as u64)
                    .ok_or(DmarRouteError::InvalidScope)?;
                read(first_hop, hops).map_err(|_| DmarRouteError::InvalidScope)?;
                let (hops, _) = hops.as_chunks::<2>();
                if hops.iter().any(|hop| hop[0] > 31 || hop[1] > 7) {
                    return Err(DmarRouteError::InvalidScope);
                }
                if let Some(start) = ancestry.iter().position(|node| node.bus == header[5]) {
                    let path = &ancestry[start..];
                    let count = hops.len();
                    // An endpoint scope ends at the requester. A bridge
                    // scope also covers the complete subordinate hierarchy.
                    let length_matches = if header[0] == 1 { path.len() == count }
                        else { path.len() >= count };
                    matched |= length_matches && path.iter().zip(hops)
                        .all(|(node, hop)| node.device == hop[0] && node.function == hop[1]);
                }
            }
            3..=5 if !reserved => {}
            _ => return Err(DmarRouteError::InvalidScope),
        }
        address = address.checked_add(size as u64).ok_or(DmarRouteError::InvalidScope)?;
        remaining -= size;
    }
    Ok(matched)
}

fn dmar_u16(bytes: &[u8], start: usize) -> u16 {
    u16::from_le_bytes([bytes[start], bytes[start + 1]])
}

fn parse_dmar(
    table_address: u64,
    length: usize,
    mut read: impl FnMut(usize, &mut [u8]) -> Result<(), Error>,
) -> Result<Dmar, Error> {
    if !(DMAR_HEADER_LENGTH..=MAX_TABLE_LENGTH).contains(&length) {
        return Err(Error::InvalidLength);
    }
    let mut header = [0; 2];
    read(SDT_HEADER_LENGTH, &mut header)?;
    if !(31..=63).contains(&header[0]) {
        return Err(Error::OutOfRange);
    }
    let mut result = Dmar {
        address_bits: header[0] + 1,
        flags: header[1],
        ..Dmar::default()
    };
    let mut offset = DMAR_HEADER_LENGTH;
    while offset < length {
        let mut record_header = [0; 4];
        if length - offset < record_header.len() {
            return Err(Error::InvalidLength);
        }
        read(offset, &mut record_header)?;
        let kind = dmar_u16(&record_header, 0);
        let size = usize::from(dmar_u16(&record_header, 2));
        if size < record_header.len() || size > length - offset {
            return Err(Error::InvalidLength);
        }
        let end = offset + size;
        match kind {
            0 => {
                const FIXED: usize = 16;
                if size < FIXED { return Err(Error::InvalidLength); }
                let mut fields = [0; FIXED];
                read(offset, &mut fields)?;
                let register_base = read_u64(&fields, 8);
                let segment = dmar_u16(&fields, 6);
                let include_all = fields[4] & 1 != 0;
                if register_base == 0 || !register_base.is_multiple_of(4096)
                    || result.units.iter().flatten().any(|unit| {
                        unit.register_base == register_base
                            || (include_all && unit.include_all && unit.segment == segment)
                    })
                {
                    return Err(Error::OutOfRange);
                }
                let scopes = {
                    validate_dmar_scopes(&mut read, offset + FIXED, end)?;
                    DmarScopes { table_address, offset: offset + FIXED, length: size - FIXED }
                };
                let slot = result.units.iter_mut().find(|slot| slot.is_none())
                    .ok_or(Error::OutOfRange)?;
                *slot = Some(DmarUnit { segment, register_base, include_all, scopes });
            }
            1 => {
                const FIXED: usize = 24;
                if size <= FIXED { return Err(Error::InvalidLength); }
                let mut fields = [0; FIXED];
                read(offset, &mut fields)?;
                let base = read_u64(&fields, 8);
                let inclusive_limit = read_u64(&fields, 16);
                if base > inclusive_limit || !base.is_multiple_of(4096)
                    || inclusive_limit & 4095 != 4095
                {
                    return Err(Error::OutOfRange);
                }
                validate_dmar_scopes(&mut read, offset + FIXED, end)?;
                let slot = result.reserved.iter_mut().find(|slot| slot.is_none())
                    .ok_or(Error::OutOfRange)?;
                *slot = Some(DmarReserved {
                    segment: dmar_u16(&fields, 6),
                    base,
                    inclusive_limit,
                    scopes: DmarScopes { table_address, offset: offset + FIXED, length: size - FIXED },
                });
            }
            _ => result.other_records += 1,
        }
        offset = end;
    }
    if result.units[0].is_none() {
        return Err(Error::Missing);
    }
    Ok(result)
}

fn validate_dmar_scopes(
    read: &mut impl FnMut(usize, &mut [u8]) -> Result<(), Error>,
    mut offset: usize,
    end: usize,
) -> Result<(), Error> {
    const FIXED: usize = 6;
    while offset < end {
        if end - offset < FIXED { return Err(Error::InvalidLength); }
        let mut header = [0; FIXED];
        read(offset, &mut header)?;
        let size = usize::from(header[1]);
        if size < FIXED + 2 || size > end - offset || !(size - FIXED).is_multiple_of(2) {
            return Err(Error::InvalidLength);
        }
        for path in (offset + FIXED..offset + size).step_by(2) {
            let mut hop = [0; 2];
            read(path, &mut hop)?;
            if hop[0] > 31 || hop[1] > 7 { return Err(Error::OutOfRange); }
        }
        offset += size;
    }
    Ok(())
}

fn parse_tpm2(bytes: &[u8; TPM2_TABLE_LENGTH]) -> Option<Tpm2Info> {
    if &bytes[..4] != b"TPM2"
        || (u32::from_le_bytes(bytes[4..8].try_into().ok()?) as usize) < TPM2_TABLE_LENGTH
    {
        return None;
    }
    let control_area = u64::from_le_bytes(bytes[40..48].try_into().ok()?);
    let start_method = u32::from_le_bytes(bytes[48..52].try_into().ok()?);
    (control_area != 0).then_some(Tpm2Info {
        platform_class: u16::from_le_bytes(bytes[36..38].try_into().ok()?),
        control_area,
        start_method,
    })
}

fn parse_fadt(
    physical_offset: u64,
    address: u64,
    length: usize,
    regions: &[MemoryRegion],
    summary: &mut Summary,
) -> Result<(), Error> {
    // The FADT itself is authoritative, but its DSDT pointer may target an
    // ACPI reclaim/NVS range that the boot memory-region filter does not expose
    // to this early parser. Retain DSDT metadata only when the referenced table
    // is safely readable; absence here must not make otherwise-valid ACPI fatal.
    if length < 44 {
        return Err(Error::InvalidLength);
    }
    let mut dsdt32 = [0_u8; 4];
    read_physical(
        physical_offset,
        address.checked_add(40).ok_or(Error::AddressOverflow)?,
        &mut dsdt32,
        regions,
    )?;
    let legacy = u64::from(read_u32(&dsdt32, 0));
    let extended = if length >= 148 {
        let mut x_dsdt = [0_u8; 8];
        read_physical(
            physical_offset,
            address.checked_add(140).ok_or(Error::AddressOverflow)?,
            &mut x_dsdt,
            regions,
        )?;
        read_u64(&x_dsdt, 0)
    } else {
        0
    };
    read_fadt_power(
        physical_offset,
        address,
        length,
        regions,
        &mut summary.power,
    )?;
    let dsdt = if extended != 0 { extended } else { legacy };
    if dsdt == 0 {
        return Ok(());
    }
    let header = match read_sdt_header(physical_offset, dsdt, regions) {
        Ok(header) => header,
        Err(Error::OutOfRange) => return Ok(()),
        Err(error) => return Err(error),
    };
    if header.signature != *b"DSDT" {
        return Err(Error::InvalidSignature);
    }
    validate_sdt_checksum(physical_offset, dsdt, header.length, regions)?;
    summary.dsdt_address = dsdt;
    summary.dsdt_length = header.length;
    Ok(())
}

/// The FADT's PM1 control blocks, SMI command and reset register. The
/// extended (GAS) PM1 addresses are preferred when they are system I/O.
fn read_fadt_power(
    physical_offset: u64,
    address: u64,
    length: usize,
    regions: &[MemoryRegion],
    power: &mut Power,
) -> Result<(), Error> {
    let mut fadt = [0_u8; 244];
    let available = length.min(fadt.len());
    read_physical(physical_offset, address, &mut fadt[..available], regions)?;
    let port = |value: u32| u16::try_from(value).unwrap_or(0);
    let facs_address = if available >= 140 {
        let extended = read_u64(&fadt, 132);
        if extended != 0 {
            extended
        } else {
            u64::from(read_u32(&fadt, 36))
        }
    } else if available >= 40 {
        u64::from(read_u32(&fadt, 36))
    } else {
        0
    };
    if facs_address != 0 {
        power.facs = read_facs(physical_offset, facs_address, regions);
    }
    if available >= 72 {
        power.smi_command = port(read_u32(&fadt, 48));
        power.acpi_enable = fadt[52];
        power.pm1a_control = port(read_u32(&fadt, 64));
        power.pm1b_control = port(read_u32(&fadt, 68));
    }
    if available >= 80 {
        power.pm_timer = port(read_u32(&fadt, 76));
    }
    if available >= 116 {
        power.pm_timer_32 = read_u32(&fadt, 112) & (1 << 8) != 0;
    }
    // X_PM_TMR_BLK, when it is system I/O.
    if available >= 220 && fadt[208] == 1 {
        if let Ok(io) = u16::try_from(read_u64(&fadt, 212)) {
            if io != 0 {
                power.pm_timer = io;
            }
        }
    }
    // RESET_REG_SUP (flags bit 10): the reset register is usable.
    if available >= 129 && read_u32(&fadt, 112) & (1 << 10) != 0 {
        let reset = read_u64(&fadt, 120);
        if reset != 0 {
            power.reset = Some((fadt[116], reset, fadt[128]));
        }
    }
    // X_PM1a/X_PM1b_CNT_BLK: generic addresses, used when in system I/O.
    for (offset, slot) in [
        (172usize, &mut power.pm1a_control),
        (184, &mut power.pm1b_control),
    ] {
        if available >= offset + 12 && fadt[offset] == 1 {
            let extended = read_u64(&fadt, offset + 4);
            if let Ok(io) = u16::try_from(extended) {
                if io != 0 {
                    *slot = io;
                }
            }
        }
    }
    Ok(())
}

fn read_facs(physical_offset: u64, address: u64, regions: &[MemoryRegion]) -> Option<Facs> {
    let mut header = [0_u8; 8];
    read_physical(physical_offset, address, &mut header, regions).ok()?;
    let length = read_u32(&header, 4);
    if length < 64 {
        return None;
    }
    validate_range(address, usize::try_from(length).ok()?, regions).ok()?;
    let mut bytes = [0_u8; 64];
    read_physical(physical_offset, address, &mut bytes, regions).ok()?;
    parse_facs(address, &bytes)
}

fn parse_facs(address: u64, bytes: &[u8; 64]) -> Option<Facs> {
    if &bytes[..4] != b"FACS" {
        return None;
    }
    let length = read_u32(bytes, 4);
    if length < 64 {
        return None;
    }
    Some(Facs {
        address,
        length,
        version: bytes[32],
        waking_vector_32: read_u32(bytes, 12),
        waking_vector_64: read_u64(bytes, 24),
    })
}

/// The sleep types of `\_S5`, from `Name (_S5, Package () { a, b, ... })`
/// anywhere in a definition block. Each element may be Zero, One, or a
/// byte, word or dword constant.
fn aml_sleep(body: &[u8], state: u8) -> Option<(u8, u8)> {
    let name = match state {
        3 => *b"_S3_",
        5 => *b"_S5_",
        _ => return None,
    };
    fn integer(bytes: &[u8], offset: usize) -> Option<(u64, usize)> {
        match *bytes.get(offset)? {
            0x00 => Some((0, 1)),
            0x01 => Some((1, 1)),
            0xff => Some((u64::MAX, 1)),
            0x0a => Some((u64::from(*bytes.get(offset + 1)?), 2)),
            0x0b => Some((
                u64::from(u16::from_le_bytes(
                    bytes.get(offset + 1..offset + 3)?.try_into().ok()?,
                )),
                3,
            )),
            0x0c => Some((
                u64::from(u32::from_le_bytes(
                    bytes.get(offset + 1..offset + 5)?.try_into().ok()?,
                )),
                5,
            )),
            _ => None,
        }
    }
    let mut start = 0;
    while let Some(found) = body[start..].windows(4).position(|window| window == name) {
        let at = start + found;
        start = at + 4;
        // NameOp, optionally with a root prefix, before the name.
        let named = at >= 1
            && (body[at - 1] == 0x08 || (at >= 2 && body[at - 1] == b'\\' && body[at - 2] == 0x08));
        if !named || body.get(at + 4) != Some(&0x12) {
            continue;
        }
        let Ok((package_length, length_bytes)) = decode_aml_pkg_length(body, at + 5) else {
            continue;
        };
        let _ = package_length;
        let elements = at + 5 + length_bytes + 1;
        let Some((a, used)) = integer(body, elements) else {
            continue;
        };
        let Some((b, _)) = integer(body, elements + used) else {
            continue;
        };
        return Some(((a & 0x7) as u8, (b & 0x7) as u8));
    }
    None
}

fn parse_mcfg(
    physical_offset: u64,
    address: u64,
    length: usize,
    regions: &[MemoryRegion],
    summary: &mut Summary,
) -> Result<(), Error> {
    if length < MCFG_HEADER_LENGTH {
        return Err(Error::InvalidLength);
    }
    let payload = length - MCFG_HEADER_LENGTH;
    if !payload.is_multiple_of(MCFG_ALLOCATION_LENGTH) {
        return Err(Error::InvalidLength);
    }
    for index in 0..payload / MCFG_ALLOCATION_LENGTH {
        let entry_address = address
            .checked_add((MCFG_HEADER_LENGTH + index * MCFG_ALLOCATION_LENGTH) as u64)
            .ok_or(Error::AddressOverflow)?;
        let mut entry = [0_u8; MCFG_ALLOCATION_LENGTH];
        read_physical(physical_offset, entry_address, &mut entry, regions)?;
        let allocation = decode_mcfg_allocation(&entry)?;
        if summary.mcfg_allocations[..summary.mcfg_allocation_count]
            .iter()
            .any(|existing| {
                existing.segment_group == allocation.segment_group
                    && existing.start_bus <= allocation.end_bus
                    && allocation.start_bus <= existing.end_bus
            })
        {
            return Err(Error::InvalidLength);
        }
        if summary.mcfg_allocation_count < summary.mcfg_allocations.len() {
            summary.mcfg_allocations[summary.mcfg_allocation_count] = allocation;
            summary.mcfg_allocation_count += 1;
        } else {
            summary.truncated = true;
        }
    }
    Ok(())
}

fn decode_mcfg_allocation(entry: &[u8; MCFG_ALLOCATION_LENGTH]) -> Result<McfgAllocation, Error> {
    let base_address = read_u64(entry, 0);
    let segment_group = u16::from_le_bytes([entry[8], entry[9]]);
    let start_bus = entry[10];
    let end_bus = entry[11];
    if base_address == 0 || base_address & ((1 << 20) - 1) != 0 || start_bus > end_bus {
        return Err(Error::InvalidLength);
    }
    let buses = u64::from(end_bus) - u64::from(start_bus) + 1;
    let bytes = buses.checked_mul(1 << 20).ok_or(Error::AddressOverflow)?;
    base_address
        .checked_add(bytes)
        .ok_or(Error::AddressOverflow)?;
    Ok(McfgAllocation {
        base_address,
        segment_group,
        start_bus,
        end_bus,
    })
}

fn parse_srat(
    physical_offset: u64,
    address: u64,
    length: usize,
    regions: &[MemoryRegion],
    summary: &mut Summary,
) -> Result<(), Error> {
    if length < SRAT_HEADER_LENGTH {
        return Err(Error::InvalidLength);
    }
    let mut offset = SRAT_HEADER_LENGTH;
    let mut entries = 0_usize;
    while offset < length {
        if entries == MAX_MADT_ENTRIES {
            summary.truncated = true;
            break;
        }
        let entry_address = address
            .checked_add(offset as u64)
            .ok_or(Error::AddressOverflow)?;
        let mut header = [0_u8; 2];
        read_physical(physical_offset, entry_address, &mut header, regions)?;
        let entry_length = header[1] as usize;
        if entry_length < 2
            || offset
                .checked_add(entry_length)
                .is_none_or(|end| end > length)
        {
            return Err(Error::InvalidLength);
        }
        let mut entry = [0_u8; MAX_MADT_ENTRY_LENGTH];
        read_physical(
            physical_offset,
            entry_address,
            &mut entry[..entry_length],
            regions,
        )?;
        update_srat_summary(&entry[..entry_length], summary)?;
        entries += 1;
        offset += entry_length;
    }
    Ok(())
}

fn update_srat_summary(entry: &[u8], summary: &mut Summary) -> Result<(), Error> {
    if entry.len() < 2 || entry[1] as usize != entry.len() {
        return Err(Error::InvalidLength);
    }
    if entry[0] == 1 {
        if entry.len() < 40 {
            return Err(Error::InvalidLength);
        }
        let domain = read_u32(entry, 2);
        let base = read_u64(entry, 8);
        let length = read_u64(entry, 16);
        if entry[28] & 1 == 0 || length == 0 || base.checked_add(length).is_none() {
            return Ok(());
        }
        if summary.memory_affinity_count < summary.memory_affinities.len() {
            summary.memory_affinities[summary.memory_affinity_count] = MemoryAffinity {
                domain,
                base,
                length,
            };
            summary.memory_affinity_count += 1;
        } else {
            summary.truncated = true;
        }
        return Ok(());
    }
    let (id, domain, enabled) = match entry[0] {
        // Processor Local APIC affinity: proximity-domain low byte at 2,
        // APIC ID at 3, flags at 4, and the high three domain bytes at 9..12.
        0 => {
            if entry.len() < 16 {
                return Err(Error::InvalidLength);
            }
            let domain = u32::from(entry[2])
                | (u32::from(entry[9]) << 8)
                | (u32::from(entry[10]) << 16)
                | (u32::from(entry[11]) << 24);
            (u32::from(entry[3]), domain, read_u32(entry, 4) & 1 != 0)
        }
        // x2APIC affinity: proximity domain at 4, x2APIC ID at 8, flags at 12.
        2 => {
            if entry.len() < 24 {
                return Err(Error::InvalidLength);
            }
            (
                read_u32(entry, 8),
                read_u32(entry, 4),
                read_u32(entry, 12) & 1 != 0,
            )
        }
        _ => return Ok(()),
    };
    if !enabled {
        return Ok(());
    }
    let Some(index) = summary.processor_ids[..summary.processor_count]
        .iter()
        .position(|candidate| *candidate == id)
    else {
        return Ok(());
    };
    summary.processor_domains[index] = domain;
    let mut domains = 0_u16;
    for (position, candidate) in summary.processor_domains[..summary.processor_count]
        .iter()
        .copied()
        .enumerate()
    {
        if !summary.processor_domains[..position].contains(&candidate) {
            domains = domains.saturating_add(1);
        }
    }
    summary.numa_domains = domains.max(1);
    Ok(())
}

fn parse_madt(
    physical_offset: u64,
    address: u64,
    length: usize,
    regions: &[MemoryRegion],
    summary: &mut Summary,
) -> Result<(), Error> {
    if length < MADT_HEADER_LENGTH {
        return Err(Error::InvalidLength);
    }
    let mut fixed = [0_u8; 8];
    read_physical(
        physical_offset,
        address
            .checked_add(SDT_HEADER_LENGTH as u64)
            .ok_or(Error::AddressOverflow)?,
        &mut fixed,
        regions,
    )?;
    summary.local_apic_address = u64::from(read_u32(&fixed, 0));

    let mut offset = MADT_HEADER_LENGTH;
    let mut entries = 0_usize;
    while offset < length {
        if entries == MAX_MADT_ENTRIES {
            summary.truncated = true;
            break;
        }
        let entry_address = address
            .checked_add(offset as u64)
            .ok_or(Error::AddressOverflow)?;
        let mut header = [0_u8; 2];
        read_physical(physical_offset, entry_address, &mut header, regions)?;
        let entry_length = header[1] as usize;
        if entry_length < 2
            || offset
                .checked_add(entry_length)
                .is_none_or(|end| end > length)
        {
            return Err(Error::InvalidLength);
        }
        let mut entry = [0_u8; MAX_MADT_ENTRY_LENGTH];
        read_physical(
            physical_offset,
            entry_address,
            &mut entry[..entry_length],
            regions,
        )?;
        update_madt_summary(&entry[..entry_length], summary)?;
        entries += 1;
        offset += entry_length;
    }
    summary.madt_entries = entries as u16;
    Ok(())
}

fn update_madt_summary(entry: &[u8], summary: &mut Summary) -> Result<(), Error> {
    if entry.len() < 2 || entry[1] as usize != entry.len() {
        return Err(Error::InvalidLength);
    }
    match entry[0] {
        0 => {
            if entry.len() < 8 {
                return Err(Error::InvalidLength);
            }
            if read_u32(entry, 4) & 3 != 0 {
                summary.enabled_processors = summary.enabled_processors.saturating_add(1);
                let id = if entry[0] == 0 {
                    u32::from(entry[3])
                } else {
                    read_u32(entry, 4)
                };
                if summary.processor_ids[..summary.processor_count].contains(&id) {
                    return Err(Error::InvalidLength);
                }
                if summary.processor_count < summary.processor_ids.len() {
                    summary.processor_ids[summary.processor_count] = id;
                    summary.processor_count += 1;
                } else {
                    summary.truncated = true;
                }
            }
        }
        1 => {
            if entry.len() < 12 {
                return Err(Error::InvalidLength);
            }
            summary.io_apics = summary.io_apics.saturating_add(1);
            if summary.io_apics == 1 {
                summary.io_apic_address = read_u32(entry, 4);
                summary.io_apic_gsi_base = read_u32(entry, 8);
            }
        }
        2 => {
            if entry.len() < 10 {
                return Err(Error::InvalidLength);
            }
            summary.interrupt_overrides = summary.interrupt_overrides.saturating_add(1);
            if entry[2] == 0 && entry[3] < 16 {
                summary.isa_gsi[entry[3] as usize] =
                    Some((read_u32(entry, 4), u16::from_le_bytes([entry[8], entry[9]])));
            }
        }
        5 => {
            if entry.len() < 12 {
                return Err(Error::InvalidLength);
            }
            summary.local_apic_address = read_u64(entry, 4);
        }
        9 => {
            if entry.len() < 16 {
                return Err(Error::InvalidLength);
            }
            if read_u32(entry, 8) & 3 != 0 {
                summary.enabled_processors = summary.enabled_processors.saturating_add(1);
                let id = if entry[0] == 0 {
                    u32::from(entry[3])
                } else {
                    read_u32(entry, 4)
                };
                if summary.processor_ids[..summary.processor_count].contains(&id) {
                    return Err(Error::InvalidLength);
                }
                if summary.processor_count < summary.processor_ids.len() {
                    summary.processor_ids[summary.processor_count] = id;
                    summary.processor_count += 1;
                } else {
                    summary.truncated = true;
                }
            }
        }
        _ => {}
    }
    Ok(())
}
struct SdtHeader {
    signature: [u8; 4],
    length: usize,
}

fn read_sdt_header(
    physical_offset: u64,
    address: u64,
    regions: &[MemoryRegion],
) -> Result<SdtHeader, Error> {
    let mut header = [0_u8; SDT_HEADER_LENGTH];
    read_physical(physical_offset, address, &mut header, regions)?;
    let length = read_u32(&header, 4) as usize;
    if !(SDT_HEADER_LENGTH..=MAX_TABLE_LENGTH).contains(&length) {
        return Err(Error::InvalidLength);
    }
    let mut signature = [0_u8; 4];
    signature.copy_from_slice(&header[..4]);
    Ok(SdtHeader { signature, length })
}

fn validate_sdt_checksum(
    physical_offset: u64,
    address: u64,
    length: usize,
    regions: &[MemoryRegion],
) -> Result<(), Error> {
    validate_range(address, length, regions)?;
    let virtual_address = physical_offset
        .checked_add(address)
        .ok_or(Error::AddressOverflow)?;
    let mut sum = 0_u8;
    for index in 0..length {
        let pointer = (virtual_address as *const u8).wrapping_add(index);
        // SAFETY: `validate_range` confirmed `[address, address+length)` lies in
        // a reported memory region, so this direct-map byte (`index < length`)
        // is mapped and valid to read.
        sum = sum.wrapping_add(unsafe { pointer.read_volatile() });
    }
    if sum == 0 {
        Ok(())
    } else {
        Err(Error::InvalidChecksum)
    }
}

fn read_physical(
    physical_offset: u64,
    address: u64,
    output: &mut [u8],
    regions: &[MemoryRegion],
) -> Result<(), Error> {
    validate_range(address, output.len(), regions)?;
    let virtual_address = physical_offset
        .checked_add(address)
        .ok_or(Error::AddressOverflow)?;
    for (index, byte) in output.iter_mut().enumerate() {
        let pointer = (virtual_address as *const u8).wrapping_add(index);
        // SAFETY: `validate_range` confirmed `[address, address+output.len())`
        // lies in a reported memory region, so this direct-map byte
        // (`index < output.len()`) is mapped and valid to read.
        *byte = unsafe { pointer.read_volatile() };
    }
    Ok(())
}

fn validate_range(address: u64, length: usize, regions: &[MemoryRegion]) -> Result<(), Error> {
    let end = address
        .checked_add(length as u64)
        .ok_or(Error::AddressOverflow)?;
    if length == 0
        || !regions
            .iter()
            .any(|region| address >= region.start && end <= region.end)
    {
        return Err(Error::OutOfRange);
    }
    Ok(())
}

fn validate_rsdp_v1(bytes: &[u8]) -> Result<(), Error> {
    if bytes.len() < RSDP_V1_LENGTH || &bytes[..8] != b"RSD PTR " {
        return Err(Error::InvalidSignature);
    }
    checksum(&bytes[..RSDP_V1_LENGTH])
}

fn validate_rsdp_v2(bytes: &[u8; RSDP_V2_LENGTH]) -> Result<(), Error> {
    if read_u32(bytes, 20) as usize != RSDP_V2_LENGTH {
        return Err(Error::InvalidLength);
    }
    checksum(bytes)
}

fn checksum(bytes: &[u8]) -> Result<(), Error> {
    if bytes.iter().fold(0_u8, |sum, byte| sum.wrapping_add(*byte)) == 0 {
        Ok(())
    } else {
        Err(Error::InvalidChecksum)
    }
}

fn read_u32(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap_or([0; 4]))
}

fn read_u64(bytes: &[u8], offset: usize) -> u64 {
    u64::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap_or([0; 8]))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct AmlPackage {
    body_offset: usize,
    end_offset: usize,
}

fn decode_aml_pkg_length(bytes: &[u8], offset: usize) -> Result<(usize, usize), Error> {
    let lead = *bytes.get(offset).ok_or(Error::InvalidLength)?;
    let follow = usize::from(lead >> 6);
    if follow > 3 {
        return Err(Error::InvalidLength);
    }
    let encoded = bytes
        .get(
            offset
                ..offset
                    .checked_add(follow + 1)
                    .ok_or(Error::AddressOverflow)?,
        )
        .ok_or(Error::InvalidLength)?;
    let mut length = if follow == 0 {
        usize::from(lead & 0x3f)
    } else {
        usize::from(lead & 0x0f)
    };
    for index in 0..follow {
        length |= usize::from(encoded[index + 1]) << (4 + index * 8);
    }
    if length < follow + 1 {
        return Err(Error::InvalidLength);
    }
    Ok((length, follow + 1))
}

fn aml_package(bytes: &[u8], pkg_offset: usize) -> Result<AmlPackage, Error> {
    let (length, length_bytes) = decode_aml_pkg_length(bytes, pkg_offset)?;
    let end_offset = pkg_offset
        .checked_add(length)
        .ok_or(Error::AddressOverflow)?;
    if end_offset > bytes.len() {
        return Err(Error::InvalidLength);
    }
    Ok(AmlPackage {
        body_offset: pkg_offset
            .checked_add(length_bytes)
            .ok_or(Error::AddressOverflow)?,
        end_offset,
    })
}

fn aml_name_seg(bytes: &[u8], offset: usize) -> Result<([u8; 4], usize), Error> {
    let name = bytes
        .get(offset..offset.checked_add(4).ok_or(Error::AddressOverflow)?)
        .ok_or(Error::InvalidLength)?;
    fn valid_lead(byte: u8) -> bool {
        byte == b'_' || byte.is_ascii_uppercase()
    }
    fn valid_tail(byte: u8) -> bool {
        valid_lead(byte) || byte.is_ascii_digit()
    }
    if !valid_lead(name[0]) || !name[1..].iter().copied().all(valid_tail) {
        return Err(Error::InvalidSignature);
    }
    Ok(([name[0], name[1], name[2], name[3]], offset + 4))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct AmlName {
    rooted: bool,
    parents: u8,
    segments: [[u8; 4]; 8],
    segment_count: usize,
}

fn aml_name_string(bytes: &[u8], mut offset: usize) -> Result<(AmlName, usize), Error> {
    let mut name = AmlName::default();
    match bytes.get(offset).copied().ok_or(Error::InvalidLength)? {
        b'\\' => {
            name.rooted = true;
            offset += 1;
        }
        b'^' => {
            while bytes.get(offset) == Some(&b'^') {
                name.parents = name.parents.checked_add(1).ok_or(Error::InvalidLength)?;
                offset += 1;
            }
        }
        _ => {}
    }

    let lead = *bytes.get(offset).ok_or(Error::InvalidLength)?;
    let (count, mut next) = match lead {
        0x00 => return Ok((name, offset + 1)),
        0x2e => (2_usize, offset + 1),
        0x2f => {
            let count = usize::from(*bytes.get(offset + 1).ok_or(Error::InvalidLength)?);
            if count == 0 {
                return Err(Error::InvalidLength);
            }
            (count, offset + 2)
        }
        _ => (1_usize, offset),
    };
    if count > name.segments.len() {
        return Err(Error::InvalidLength);
    }
    for slot in name.segments.iter_mut().take(count) {
        let (segment, after) = aml_name_seg(bytes, next)?;
        *slot = segment;
        next = after;
    }
    name.segment_count = count;
    Ok((name, next))
}

fn aml_skip_data_ref_object(bytes: &[u8], offset: usize) -> Result<usize, Error> {
    let opcode = *bytes.get(offset).ok_or(Error::InvalidLength)?;
    match opcode {
        // ZeroOp, OneOp, OnesOp.
        0x00 | 0x01 | 0xff => Ok(offset + 1),
        // Byte/Word/DWord/QWord integer prefixes.
        0x0a => offset
            .checked_add(2)
            .filter(|end| *end <= bytes.len())
            .ok_or(Error::InvalidLength),
        0x0b => offset
            .checked_add(3)
            .filter(|end| *end <= bytes.len())
            .ok_or(Error::InvalidLength),
        0x0c => offset
            .checked_add(5)
            .filter(|end| *end <= bytes.len())
            .ok_or(Error::InvalidLength),
        0x0e => offset
            .checked_add(9)
            .filter(|end| *end <= bytes.len())
            .ok_or(Error::InvalidLength),
        // StringPrefix: NUL-terminated AML string.
        0x0d => {
            let mut end = offset.checked_add(1).ok_or(Error::AddressOverflow)?;
            while *bytes.get(end).ok_or(Error::InvalidLength)? != 0 {
                end = end.checked_add(1).ok_or(Error::AddressOverflow)?;
            }
            Ok(end + 1)
        }
        // BufferOp and PackageOp carry a bounded PkgLength.  We do not
        // evaluate their contents here; skipping the complete package is
        // sufficient for namespace discovery and prevents byte scanning.
        0x11 | 0x12 => Ok(aml_package(bytes, offset + 1)?.end_offset),
        // VarPackageOp has the same package envelope.
        0x13 => Ok(aml_package(bytes, offset + 1)?.end_offset),
        _ => Err(Error::InvalidSignature),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct AmlPath {
    segments: [[u8; 4]; 16],
    count: usize,
}

const MAX_AML_NAMESPACE_RECORDS: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AmlNamespaceKind {
    Scope,
    Device,
    Name,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct AmlNamespaceRecord {
    path: AmlPath,
    kind: AmlNamespaceKind,
    pci_root: bool,
    segment_group: Option<u16>,
    base_bus: Option<u8>,
    resource_template: Option<(usize, usize)>,
}

fn aml_record(
    records: &mut [Option<AmlNamespaceRecord>; MAX_AML_NAMESPACE_RECORDS],
    record_count: &mut usize,
    path: AmlPath,
    kind: AmlNamespaceKind,
) -> Result<(), Error> {
    if *record_count >= records.len() {
        return Err(Error::InvalidLength);
    }
    records[*record_count] = Some(AmlNamespaceRecord {
        path,
        kind,
        pci_root: false,
        segment_group: None,
        base_bus: None,
        resource_template: None,
    });
    *record_count += 1;
    Ok(())
}

fn aml_resolve_name(base: AmlPath, name: AmlName) -> Result<AmlPath, Error> {
    let mut path = if name.rooted {
        AmlPath::default()
    } else {
        base
    };
    let parents = usize::from(name.parents);
    if parents > path.count {
        return Err(Error::InvalidSignature);
    }
    path.count -= parents;
    if path.count + name.segment_count > path.segments.len() {
        return Err(Error::InvalidLength);
    }
    for segment in name.segments.into_iter().take(name.segment_count) {
        path.segments[path.count] = segment;
        path.count += 1;
    }
    Ok(path)
}

fn aml_eisa_id(bytes: &[u8], offset: usize) -> Option<u32> {
    match bytes.get(offset).copied()? {
        0x0c => bytes
            .get(offset + 1..offset + 5)
            .map(|raw| u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]])),
        _ => None,
    }
}

fn aml_static_integer(bytes: &[u8], offset: usize) -> Option<u64> {
    match bytes.get(offset).copied()? {
        0x00 => Some(0),
        0x01 => Some(1),
        0xff => Some(u64::MAX),
        0x0a => bytes.get(offset + 1).copied().map(u64::from),
        0x0b => bytes
            .get(offset + 1..offset + 3)
            .map(|raw| u64::from(u16::from_le_bytes([raw[0], raw[1]]))),
        0x0c => bytes
            .get(offset + 1..offset + 5)
            .map(|raw| u64::from(u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]))),
        0x0e => bytes.get(offset + 1..offset + 9).map(|raw| {
            u64::from_le_bytes([
                raw[0], raw[1], raw[2], raw[3], raw[4], raw[5], raw[6], raw[7],
            ])
        }),
        _ => None,
    }
}

fn aml_static_buffer(bytes: &[u8], offset: usize) -> Result<Option<&[u8]>, Error> {
    if bytes.get(offset) != Some(&0x11) {
        return Ok(None);
    }
    let package = aml_package(bytes, offset + 1)?;
    let size = aml_static_integer(bytes, package.body_offset).ok_or(Error::InvalidSignature)?;
    let data_offset = aml_skip_data_ref_object(bytes, package.body_offset)?;
    if data_offset > package.end_offset {
        return Err(Error::InvalidLength);
    }
    let data = bytes
        .get(data_offset..package.end_offset)
        .ok_or(Error::InvalidLength)?;
    if size != data.len() as u64 {
        return Err(Error::InvalidLength);
    }
    Ok(Some(data))
}

fn aml_is_pci_root_id(id: u32) -> bool {
    // AML EISAID("PNP0A03") / EISAID("PNP0A08") integer encodings.
    id == 0x030ad041 || id == 0x080ad041
}

fn aml_name_is(path: AmlPath, segment: [u8; 4]) -> bool {
    path.count != 0 && path.segments[path.count - 1] == segment
}

fn aml_parent_path(mut path: AmlPath) -> Option<AmlPath> {
    if path.count == 0 {
        return None;
    }
    path.count -= 1;
    Some(path)
}

fn aml_has_device(
    records: &[Option<AmlNamespaceRecord>; MAX_AML_NAMESPACE_RECORDS],
    record_count: usize,
    path: AmlPath,
) -> bool {
    records
        .iter()
        .take(record_count)
        .flatten()
        .any(|record| record.kind == AmlNamespaceKind::Device && record.path == path)
}

fn aml_mark_pci_root(
    records: &mut [Option<AmlNamespaceRecord>; MAX_AML_NAMESPACE_RECORDS],
    record_count: usize,
    path: AmlPath,
) -> Result<(), Error> {
    let record = records
        .iter_mut()
        .take(record_count)
        .flatten()
        .find(|record| record.kind == AmlNamespaceKind::Device && record.path == path)
        .ok_or(Error::InvalidSignature)?;
    record.pci_root = true;
    Ok(())
}

fn aml_set_root_number(
    records: &mut [Option<AmlNamespaceRecord>; MAX_AML_NAMESPACE_RECORDS],
    record_count: usize,
    path: AmlPath,
    segment: bool,
    number: u64,
) -> Result<(), Error> {
    let record = records
        .iter_mut()
        .take(record_count)
        .flatten()
        .find(|record| record.kind == AmlNamespaceKind::Device && record.path == path)
        .ok_or(Error::InvalidSignature)?;
    if segment {
        let value = u16::try_from(number).map_err(|_| Error::InvalidLength)?;
        if record.segment_group.replace(value).is_some() {
            return Err(Error::InvalidSignature);
        }
    } else {
        let value = u8::try_from(number).map_err(|_| Error::InvalidLength)?;
        if record.base_bus.replace(value).is_some() {
            return Err(Error::InvalidSignature);
        }
    }
    Ok(())
}

fn aml_set_resource_template(
    records: &mut [Option<AmlNamespaceRecord>; MAX_AML_NAMESPACE_RECORDS],
    record_count: usize,
    path: AmlPath,
    bytes: &[u8],
    template: &[u8],
) -> Result<(), Error> {
    let start = template.as_ptr() as usize - bytes.as_ptr() as usize;
    let end = start
        .checked_add(template.len())
        .ok_or(Error::AddressOverflow)?;
    if end > bytes.len() {
        return Err(Error::InvalidLength);
    }
    let record = records
        .iter_mut()
        .take(record_count)
        .flatten()
        .find(|record| record.kind == AmlNamespaceKind::Device && record.path == path)
        .ok_or(Error::InvalidSignature)?;
    if record.resource_template.replace((start, end)).is_some() {
        return Err(Error::InvalidSignature);
    }
    Ok(())
}

fn aml_namespace_walk(
    bytes: &[u8],
    mcfg_allocations: &[McfgAllocation],
    output: &mut [PciRootResource; MAX_PCI_ROOT_RESOURCES],
) -> Result<(usize, usize), Error> {
    fn walk(
        bytes: &[u8],
        mut offset: usize,
        end: usize,
        scope: AmlPath,
        objects: &mut usize,
        records: &mut [Option<AmlNamespaceRecord>; MAX_AML_NAMESPACE_RECORDS],
        record_count: &mut usize,
    ) -> Result<(), Error> {
        while offset < end {
            match bytes.get(offset).copied().ok_or(Error::InvalidLength)? {
                0x10 => {
                    let package = aml_package(bytes, offset + 1)?;
                    if package.end_offset > end {
                        return Err(Error::InvalidLength);
                    }
                    let (name, body) = aml_name_string(bytes, package.body_offset)?;
                    let child = aml_resolve_name(scope, name)?;
                    *objects = objects.checked_add(1).ok_or(Error::AddressOverflow)?;
                    aml_record(records, record_count, child, AmlNamespaceKind::Scope)?;
                    walk(
                        bytes,
                        body,
                        package.end_offset,
                        child,
                        objects,
                        records,
                        record_count,
                    )?;
                    offset = package.end_offset;
                }
                0x5b if bytes.get(offset + 1) == Some(&0x82) => {
                    let package = aml_package(bytes, offset + 2)?;
                    if package.end_offset > end {
                        return Err(Error::InvalidLength);
                    }
                    let (name, body) = aml_name_string(bytes, package.body_offset)?;
                    let child = aml_resolve_name(scope, name)?;
                    *objects = objects.checked_add(1).ok_or(Error::AddressOverflow)?;
                    aml_record(records, record_count, child, AmlNamespaceKind::Device)?;
                    walk(
                        bytes,
                        body,
                        package.end_offset,
                        child,
                        objects,
                        records,
                        record_count,
                    )?;
                    offset = package.end_offset;
                }
                0x08 => {
                    let (name, value) = aml_name_string(bytes, offset + 1)?;
                    let path = aml_resolve_name(scope, name)?;
                    // Recognize static PCI-root IDs only when their owning
                    // Device is already present. Unresolved AML names must not
                    // make otherwise valid ACPI topology unavailable.
                    let pci_root_identity = (aml_name_is(path, *b"_HID")
                        || aml_name_is(path, *b"_CID"))
                        && aml_eisa_id(bytes, value).is_some_and(aml_is_pci_root_id);
                    if pci_root_identity {
                        if let Some(owner) = aml_parent_path(path)
                            .filter(|owner| aml_has_device(records, *record_count, *owner))
                        {
                            aml_mark_pci_root(records, *record_count, owner)?;
                        }
                    }
                    if aml_name_is(path, *b"_CRS") {
                        if let Some(owner) = aml_parent_path(path)
                            .filter(|owner| aml_has_device(records, *record_count, *owner))
                        {
                            // Retain only the bounded static ResourceTemplate on
                            // its owning Device. Root identity may legally appear
                            // later in the same Device, so root qualification and
                            // descriptor validation happen after the namespace pass.
                            if let Some(resource_template) = aml_static_buffer(bytes, value)? {
                                aml_set_resource_template(
                                    records,
                                    *record_count,
                                    owner,
                                    bytes,
                                    resource_template,
                                )?;
                            }
                        }
                    }
                    if aml_name_is(path, *b"_SEG") || aml_name_is(path, *b"_BBN") {
                        if let Some(owner) = aml_parent_path(path)
                            .filter(|owner| aml_has_device(records, *record_count, *owner))
                        {
                            let number =
                                aml_static_integer(bytes, value).ok_or(Error::InvalidSignature)?;
                            aml_set_root_number(
                                records,
                                *record_count,
                                owner,
                                aml_name_is(path, *b"_SEG"),
                                number,
                            )?;
                        }
                    }
                    match aml_skip_data_ref_object(bytes, value) {
                        Ok(next) if next <= end => {
                            *objects = objects.checked_add(1).ok_or(Error::AddressOverflow)?;
                            aml_record(records, record_count, path, AmlNamespaceKind::Name)?;
                            offset = next;
                        }
                        Ok(_) => return Err(Error::InvalidLength),
                        Err(Error::InvalidSignature) => break,
                        Err(error) => return Err(error),
                    }
                }
                _ => break,
            }
        }
        Ok(())
    }
    let mut objects = 0_usize;
    let mut records = [None; MAX_AML_NAMESPACE_RECORDS];
    let mut record_count = 0_usize;
    walk(
        bytes,
        0,
        bytes.len(),
        AmlPath::default(),
        &mut objects,
        &mut records,
        &mut record_count,
    )?;
    debug_assert_eq!(objects, record_count);

    // Qualification is deliberately a second phase. AML declaration order
    // must not decide whether a root bridge's _CRS is authoritative. Stage
    // every qualified root window privately so a later malformed root cannot
    // partially publish resources from an earlier root.
    let mut staged = [PciRootResource::default(); MAX_PCI_ROOT_RESOURCES];
    let mut staged_count = 0_usize;
    for record in records.iter().take(record_count).flatten() {
        if record.kind != AmlNamespaceKind::Device || !record.pci_root {
            continue;
        }
        // ACPI defines an omitted _SEG/_BBN for a PCI root bridge as segment
        // zero / bus zero.  Publish _CRS apertures only when that root identity
        // is owned by a validated MCFG allocation.  This prevents resources
        // from an unrelated AML root from becoming BAR-allocation authority.
        let segment_group = record.segment_group.unwrap_or(0);
        let base_bus = record.base_bus.unwrap_or(0);
        if !mcfg_allocations.iter().any(|allocation| {
            allocation.segment_group == segment_group
                && allocation.start_bus <= base_bus
                && base_bus <= allocation.end_bus
        }) {
            continue;
        }
        if let Some((start, end)) = record.resource_template {
            let template = bytes.get(start..end).ok_or(Error::InvalidLength)?;
            let mut resources = [PciRootResource::default(); MAX_PCI_ROOT_RESOURCES];
            let count = decode_pci_root_resource_template(template, &mut resources)?;
            let next = staged_count
                .checked_add(count)
                .ok_or(Error::AddressOverflow)?;
            if next > staged.len() {
                return Err(Error::InvalidLength);
            }
            staged[staged_count..next].copy_from_slice(&resources[..count]);
            staged_count = next;
        }
    }
    output[..staged_count].copy_from_slice(&staged[..staged_count]);
    Ok((objects, staged_count))
}

fn aml_table_body(
    physical_offset: u64,
    table: AmlTable,
    regions: &[MemoryRegion],
) -> Result<&[u8], Error> {
    if table.length < SDT_HEADER_LENGTH {
        return Err(Error::InvalidLength);
    }
    let body_length = table.length - SDT_HEADER_LENGTH;
    if body_length == 0 {
        return Err(Error::InvalidLength);
    }
    let body_address = table
        .address
        .checked_add(SDT_HEADER_LENGTH as u64)
        .ok_or(Error::AddressOverflow)?;
    validate_range(body_address, body_length, regions)?;
    let virtual_address = physical_offset
        .checked_add(body_address)
        .ok_or(Error::AddressOverflow)?;
    // ACPI tables are firmware-owned, checksum-validated before retention, and
    // remain mapped during early HAL discovery. Borrow the validated body
    // directly instead of copying up to 64 KiB onto the kernel stack.
    // SAFETY: `validate_range` confirmed `[body_address, body_address+body_length)`
    // lies in a reported region, so `virtual_address` (its direct map) is valid
    // for `body_length` read-only bytes that stay mapped for the borrow.
    Ok(unsafe { core::slice::from_raw_parts(virtual_address as *const u8, body_length) })
}

fn decode_pci_root_resource_template(
    bytes: &[u8],
    output: &mut [PciRootResource; MAX_PCI_ROOT_RESOURCES],
) -> Result<usize, Error> {
    // Decode into private staging first. A malformed descriptor, checksum,
    // missing EndTag, or capacity failure must not expose a partially
    // validated firmware aperture set to the caller.
    let mut staged = [PciRootResource::default(); MAX_PCI_ROOT_RESOURCES];
    let mut offset = 0_usize;
    let mut count = 0_usize;
    let mut saw_end_tag = false;
    while offset < bytes.len() {
        let tag = bytes[offset];
        let item_len = if tag & 0x80 != 0 {
            let header_end = offset.checked_add(3).ok_or(Error::AddressOverflow)?;
            let header = bytes.get(offset..header_end).ok_or(Error::InvalidLength)?;
            3_usize
                .checked_add(usize::from(u16::from_le_bytes([header[1], header[2]])))
                .ok_or(Error::AddressOverflow)?
        } else {
            1_usize
                .checked_add(usize::from(tag & 0x07))
                .ok_or(Error::AddressOverflow)?
        };
        let end = offset.checked_add(item_len).ok_or(Error::AddressOverflow)?;
        let item = bytes.get(offset..end).ok_or(Error::InvalidLength)?;

        if tag & 0x80 == 0 && tag >> 3 == 0x0f {
            if item.len() != 2 || end != bytes.len() {
                return Err(Error::InvalidLength);
            }
            // A zero EndTag checksum means the ResourceTemplate checksum is
            // not used. Otherwise the entire template must sum to zero.
            if item[1] != 0 && bytes.iter().copied().fold(0_u8, u8::wrapping_add) != 0 {
                return Err(Error::InvalidChecksum);
            }
            saw_end_tag = true;
            break;
        }

        if tag & 0x80 != 0 {
            if let Some(resource) = decode_address_space_resource(item)? {
                if count == staged.len() {
                    return Err(Error::InvalidLength);
                }
                staged[count] = resource;
                count += 1;
            }
        }
        offset = end;
    }
    if !saw_end_tag {
        return Err(Error::InvalidLength);
    }
    output[..count].copy_from_slice(&staged[..count]);
    Ok(count)
}

fn decode_address_space_resource(bytes: &[u8]) -> Result<Option<PciRootResource>, Error> {
    if bytes.len() < 3 || bytes[0] & 0x80 == 0 {
        return Err(Error::InvalidLength);
    }
    let payload_len = usize::from(u16::from_le_bytes([bytes[1], bytes[2]]));
    if bytes.len() != payload_len.checked_add(3).ok_or(Error::AddressOverflow)? {
        return Err(Error::InvalidLength);
    }
    let width = match bytes[0] {
        0x88 if payload_len >= 13 => 2_usize,
        0x87 if payload_len >= 23 => 4_usize,
        0x8a if payload_len >= 43 => 8_usize,
        0x8b if payload_len >= 53 => 8_usize,
        _ => return Ok(None),
    };
    let resource_type = bytes[3];
    if resource_type == 2 {
        return Ok(None);
    }
    let kind = match resource_type {
        0 => PciRootResourceKind::Memory,
        1 => PciRootResourceKind::Io,
        _ => return Ok(None),
    };
    if bytes[4] & 0xf0 != 0 {
        return Err(Error::InvalidLength);
    }
    // ACPI 6.6 defines General Flags bit 0 as Consumer/Producer only
    // for the Extended Address Space descriptor (0x8B). The legacy
    // Word/DWord/QWord forms explicitly define that bit as ignored.
    if bytes[0] == 0x8b && bytes[4] & 0x01 != 0 {
        return Ok(None);
    }
    let type_flags = bytes[5];
    // Memory-to-I/O and sparse/dense I/O translations require semantics that
    // WovenHat's BAR allocator does not yet implement.
    if type_flags & 0x20 != 0 {
        return Err(Error::InvalidLength);
    }
    fn field(bytes: &[u8], offset: usize, width: usize) -> Result<u64, Error> {
        let end = offset.checked_add(width).ok_or(Error::AddressOverflow)?;
        let source = bytes.get(offset..end).ok_or(Error::InvalidLength)?;
        let mut value = 0_u64;
        for (shift, byte) in source.iter().copied().enumerate() {
            value |= u64::from(byte) << (shift * 8);
        }
        Ok(value)
    }
    let granularity = field(bytes, 6, width)?;
    let minimum = field(bytes, 6 + width, width)?;
    let maximum = field(bytes, 6 + width * 2, width)?;
    let translation_offset = field(bytes, 6 + width * 3, width)?;
    let length = field(bytes, 6 + width * 4, width)?;
    if length == 0 || minimum.checked_add(length).is_none() {
        return Err(Error::InvalidLength);
    }
    let inclusive_end = minimum
        .checked_add(length - 1)
        .ok_or(Error::AddressOverflow)?;
    // _CRS describes the bridge's current configuration. Only fixed windows
    // are authoritative enough for BAR allocation, and their alignment must
    // satisfy the descriptor's granularity mask.
    let min_fixed = bytes[4] & 0x04 != 0;
    let max_fixed = bytes[4] & 0x08 != 0;
    if !min_fixed
        || !max_fixed
        || inclusive_end > maximum
        || minimum & granularity != 0
        || maximum & granularity != granularity
    {
        return Err(Error::InvalidLength);
    }
    Ok(Some(PciRootResource {
        kind,
        base: minimum,
        length,
        translation_offset,
        prefetchable: matches!(kind, PciRootResourceKind::Memory)
            && ((type_flags >> 1) & 0x3) == 0x3,
        address_width: (width * 8) as u8,
    }))
}

fn dmar_route_self_test() -> bool {
    use super::pci::topology::FunctionAddress;

    let bridge = FunctionAddress { bus: 0, device: 4, ..FunctionAddress::default() };
    let endpoint = FunctionAddress { bus: 1, device: 2, ..FunctionAddress::default() };
    let unrelated = FunctionAddress { device: 8, ..FunctionAddress::default() };
    let mut scopes = [
        2, 8, 0, 0, 0, 0, 4, 0, // Subtree under the primary bus bridge.
        1, 10, 0, 0, 0, 0, 4, 0, 2, 0, // Exact endpoint reservation.
    ];
    let subtree = DmarScopes { table_address: 0, offset: 0, length: 8 };
    let exact = DmarScopes { table_address: 0, offset: 8, length: 10 };
    let mut dmar = Dmar::default();
    let unit = DmarUnit { segment: 0, include_all: false, register_base: 0xfed9_0000, scopes: subtree };
    dmar.units[0] = Some(unit);
    dmar.units[1] = Some(DmarUnit {
        register_base: 0xfeda_0000, include_all: true,
        scopes: DmarScopes { length: 0, ..subtree }, ..unit
    });
    dmar.reserved[0] = Some(DmarReserved {
        segment: 0, base: 0x1000, inclusive_limit: 0x1fff, scopes: exact,
    });
    let read = |data: &[u8], address: u64, bytes: &mut [u8]| {
        let start = usize::try_from(address).map_err(|_| Error::OutOfRange)?;
        let end = start.checked_add(bytes.len()).ok_or(Error::OutOfRange)?;
        bytes.copy_from_slice(data.get(start..end).ok_or(Error::OutOfRange)?);
        Ok(())
    };
    let resolve = |dmar: &Dmar, path: &[FunctionAddress], data: &[u8]| {
        resolve_dmar_route(dmar, path, |address, bytes| read(data, address, bytes))
    };
    let explicit = resolve(&dmar, &[bridge, endpoint], &scopes).is_ok_and(|route| {
        route.unit_base == unit.register_base && route.reserved[..route.reserved_count] == [Some((0x1000, 0x1fff))]
    });
    let fallback = resolve(&dmar, &[unrelated], &scopes).is_ok_and(|route| {
        route.unit_base == 0xfeda_0000 && route.reserved_count == 0
    });
    dmar.units[2] = Some(DmarUnit { register_base: 0xfedb_0000, ..unit });
    let ambiguous = matches!(
        resolve(&dmar, &[bridge, endpoint], &scopes), Err(DmarRouteError::AmbiguousUnit)
    );
    dmar.units[2] = None;
    scopes[1] = 0;
    explicit && fallback && ambiguous && matches!(
        resolve(&dmar, &[bridge, endpoint], &scopes), Err(DmarRouteError::InvalidScope)
    )
}

fn dmar_self_test() -> bool {
    let mut bytes = [0u8; DMAR_HEADER_LENGTH + 24 + 32];
    bytes[SDT_HEADER_LENGTH] = 47;
    let unit = DMAR_HEADER_LENGTH;
    bytes[unit + 2] = 24;
    bytes[unit + 4] = 1;
    bytes[unit + 8..unit + 16].copy_from_slice(&0xfed9_0000u64.to_le_bytes());
    bytes[unit + 16..unit + 24].copy_from_slice(&[1, 8, 0, 0, 0, 0, 2, 0]);
    let reserved = unit + 24;
    bytes[reserved] = 1;
    bytes[reserved + 2] = 32;
    bytes[reserved + 8..reserved + 16].copy_from_slice(&0x1000u64.to_le_bytes());
    bytes[reserved + 16..reserved + 24].copy_from_slice(&0x1fffu64.to_le_bytes());
    bytes[reserved + 24..reserved + 32].copy_from_slice(&[1, 8, 0, 0, 0, 0, 2, 0]);
    let parse = |input: &[u8]| {
        parse_dmar(0x1000, input.len(), |offset, output| {
            output.copy_from_slice(input.get(offset..offset + output.len()).ok_or(Error::OutOfRange)?);
            Ok(())
        })
    };
    let Ok(decoded) = parse(&bytes) else { return false; };
    let valid = decoded.address_bits == 48
        && decoded.units[0].is_some_and(|unit| unit.include_all && unit.register_base == 0xfed9_0000)
        && decoded.reserved[0].is_some_and(|range| range.base == 0x1000 && range.inclusive_limit == 0x1fff);
    let rejects_truncation = parse(&bytes[..bytes.len() - 1]).is_err();
    bytes[unit + 22] = 32;
    valid && rejects_truncation && parse(&bytes).is_err()
}

pub fn self_test() -> bool {
    if !dmar_self_test() || !dmar_route_self_test() {
        return false;
    }
    let mut rsdp = [0_u8; RSDP_V2_LENGTH];
    rsdp[..8].copy_from_slice(b"RSD PTR ");
    rsdp[15] = 2;
    rsdp[20..24].copy_from_slice(&(RSDP_V2_LENGTH as u32).to_le_bytes());
    rsdp[24..32].copy_from_slice(&0x1234_5000_u64.to_le_bytes());
    rsdp[8] = 0_u8.wrapping_sub(
        rsdp[..RSDP_V1_LENGTH]
            .iter()
            .fold(0_u8, |sum, byte| sum.wrapping_add(*byte)),
    );
    rsdp[32] = 0_u8.wrapping_sub(rsdp.iter().fold(0_u8, |sum, byte| sum.wrapping_add(*byte)));
    let valid =
        validate_rsdp_v1(&rsdp[..RSDP_V1_LENGTH]).is_ok() && validate_rsdp_v2(&rsdp).is_ok();
    rsdp[9] ^= 1;
    let checksum_rejected =
        validate_rsdp_v1(&rsdp[..RSDP_V1_LENGTH]) == Err(Error::InvalidChecksum);

    let mut tpm2 = [0_u8; TPM2_TABLE_LENGTH];
    tpm2[..4].copy_from_slice(b"TPM2");
    tpm2[4..8].copy_from_slice(&(TPM2_TABLE_LENGTH as u32).to_le_bytes());
    tpm2[40..48].copy_from_slice(&0xfed4_0000_u64.to_le_bytes());
    tpm2[48..52].copy_from_slice(&6_u32.to_le_bytes());
    let tpm2_valid = parse_tpm2(&tpm2)
        == Some(Tpm2Info {
            platform_class: 0,
            control_area: 0xfed4_0000,
            start_method: 6,
        });
    tpm2[40..48].fill(0);
    let tpm2_zero_address_rejected = parse_tpm2(&tpm2).is_none();

    let mut facs = [0_u8; 64];
    facs[..4].copy_from_slice(b"FACS");
    facs[4..8].copy_from_slice(&64_u32.to_le_bytes());
    facs[12..16].copy_from_slice(&0x0009_8000_u32.to_le_bytes());
    facs[24..32].copy_from_slice(&0x0000_0000_0009_8000_u64.to_le_bytes());
    facs[32] = 2;
    let facs_valid = parse_facs(0x0010_0000, &facs)
        == Some(Facs {
            address: 0x0010_0000,
            length: 64,
            version: 2,
            waking_vector_32: 0x0009_8000,
            waking_vector_64: 0x0000_0000_0009_8000,
        });
    facs[4..8].copy_from_slice(&63_u32.to_le_bytes());
    let facs_short_rejected = parse_facs(0x0010_0000, &facs).is_none();
    facs[4..8].copy_from_slice(&64_u32.to_le_bytes());
    facs[..4].copy_from_slice(b"BAD!");
    let facs_signature_rejected = parse_facs(0x0010_0000, &facs).is_none();

    let mut topology = Summary {
        local_apic_address: 0xfee0_0000,
        ..Summary::default()
    };
    let local_apic = [0_u8, 8, 0, 1, 1, 0, 0, 0];
    let io_apic = [1_u8, 12, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let interrupt_override = [2_u8, 10, 0, 1, 1, 0, 0, 0, 0, 0];
    let mut address_override = [0_u8; 12];
    address_override[0] = 5;
    address_override[1] = 12;
    address_override[4..12].copy_from_slice(&0xfee0_1000_u64.to_le_bytes());
    let topology_valid = update_madt_summary(&local_apic, &mut topology).is_ok()
        && update_madt_summary(&io_apic, &mut topology).is_ok()
        && update_madt_summary(&interrupt_override, &mut topology).is_ok()
        && update_madt_summary(&address_override, &mut topology).is_ok()
        && topology.enabled_processors == 1
        && topology.io_apics == 1
        && topology.interrupt_overrides == 1
        && topology.local_apic_address == 0xfee0_1000;
    let malformed_rejected =
        update_madt_summary(&[0, 7, 0, 0, 0, 0, 0], &mut topology) == Err(Error::InvalidLength);

    let mut srat = [0_u8; 16];
    srat[0] = 0;
    srat[1] = 16;
    srat[2] = 3;
    srat[3] = 0;
    srat[4] = 1;
    topology.processor_ids[0] = 0;
    topology.processor_count = 1;
    let srat_valid = update_srat_summary(&srat, &mut topology).is_ok()
        && topology.processor_domains[0] == 3
        && topology.numa_domains == 1;
    let mut memory_affinity = [0_u8; 40];
    memory_affinity[0] = 1;
    memory_affinity[1] = 40;
    memory_affinity[2..6].copy_from_slice(&3_u32.to_le_bytes());
    memory_affinity[8..16].copy_from_slice(&0x20_0000_u64.to_le_bytes());
    memory_affinity[16..24].copy_from_slice(&0x10_0000_u64.to_le_bytes());
    memory_affinity[28] = 1;
    let memory_affinity_valid = update_srat_summary(&memory_affinity, &mut topology).is_ok()
        && topology.memory_affinity_count == 1
        && topology.memory_affinities[0].domain == 3
        && topology.memory_affinities[0].base == 0x20_0000
        && topology.memory_affinities[0].length == 0x10_0000;

    let mut aml_resources = [PciRootResource::default(); MAX_PCI_ROOT_RESOURCES];
    let aml_scope = [0x10, 0x05, b'_', b'S', b'B', b'_'];
    let aml_scope_walk = aml_namespace_walk(&aml_scope, &[], &mut aml_resources) == Ok((1, 0));
    let aml_device = [0x5b, 0x82, 0x05, b'P', b'C', b'I', b'0'];
    let aml_device_walk = aml_namespace_walk(&aml_device, &[], &mut aml_resources) == Ok((1, 0));
    let aml_nested = [
        0x10, 0x0c, b'_', b'S', b'B', b'_', 0x5b, 0x82, 0x05, b'P', b'C', b'I', b'0',
    ];
    let aml_nested_walk = aml_namespace_walk(&aml_nested, &[], &mut aml_resources) == Ok((2, 0));
    let aml_root_device_hid = [
        0x5b, 0x82, 0x0f, b'P', b'C', b'I', b'0', 0x08, b'_', b'H', b'I', b'D', 0x0c, 0x41, 0xd0,
        0x0a, 0x03,
    ];
    let aml_root_device_hid_walk =
        aml_namespace_walk(&aml_root_device_hid, &[], &mut aml_resources) == Ok((2, 0));
    let aml_unowned_root_hid = [0x08, b'_', b'H', b'I', b'D', 0x0c, 0x41, 0xd0, 0x0a, 0x03];
    let aml_unowned_root_hid_walk =
        aml_namespace_walk(&aml_unowned_root_hid, &[], &mut aml_resources) == Ok((1, 0));

    let aml_pkg_short = decode_aml_pkg_length(&[0x05], 0) == Ok((5, 1));
    let aml_pkg_multi = decode_aml_pkg_length(&[0x41, 0x02], 0) == Ok((33, 2));
    let aml_pkg_bounds = aml_package(&[0x04, 0xaa, 0xbb, 0xcc], 0)
        == Ok(AmlPackage {
            body_offset: 1,
            end_offset: 4,
        });
    let aml_name_valid = aml_name_seg(b"_CRS", 0) == Ok((*b"_CRS", 4));
    let aml_name_rejects_lower = aml_name_seg(b"_crs", 0) == Err(Error::InvalidSignature);
    // A bounded AML fixture for the sleep-state objects. The package contains
    // two byte constants, matching the ACPI `_S3`/`_S5` sleep-type shape.
    let aml_sleep_fixture = [
        0x08, b'_', b'S', b'3', b'_', 0x12, 0x07, 0x02, 0x0a, 0x03, 0x0a, 0x04,
    ];
    let aml_sleep_discovery = aml_sleep(&aml_sleep_fixture, 3) == Some((3, 4))
        && aml_sleep(&aml_sleep_fixture, 5).is_none()
        && aml_sleep(&aml_sleep_fixture, 4).is_none();

    let mut template = [0_u8; 44];
    template[0] = 0x87;
    template[1..3].copy_from_slice(&23_u16.to_le_bytes());
    template[3] = 0;
    template[4] = 0x0c;
    template[5] = 0x06;
    template[10..14].copy_from_slice(&0x8000_0000_u32.to_le_bytes());
    template[14..18].copy_from_slice(&0x8fff_ffff_u32.to_le_bytes());
    template[22..26].copy_from_slice(&0x1000_0000_u32.to_le_bytes());
    template[26] = 0x88;
    template[27..29].copy_from_slice(&13_u16.to_le_bytes());
    template[29] = 1;
    template[30] = 0x0c;
    template[34..36].copy_from_slice(&0x1000_u16.to_le_bytes());
    template[36..38].copy_from_slice(&0x1fff_u16.to_le_bytes());
    template[40..42].copy_from_slice(&0x1000_u16.to_le_bytes());
    template[42] = 0x79;
    template[43] = 0;
    let mut decoded_resources = [PciRootResource::default(); MAX_PCI_ROOT_RESOURCES];
    let resource_template_valid =
        decode_pci_root_resource_template(&template, &mut decoded_resources).is_ok_and(|count| {
            count == 2
                && decoded_resources[0].kind == PciRootResourceKind::Memory
                && decoded_resources[1].kind == PciRootResourceKind::Io
        });
    let missing_end_tag_rejected =
        decode_pci_root_resource_template(&template[..42], &mut decoded_resources)
            == Err(Error::InvalidLength);
    let sentinel = PciRootResource {
        kind: PciRootResourceKind::Io,
        base: 0x55aa,
        length: 1,
        translation_offset: 0,
        prefetchable: false,
        address_width: 16,
    };
    let mut transactional_output = [sentinel; MAX_PCI_ROOT_RESOURCES];
    let transactional_decode =
        decode_pci_root_resource_template(&template[..42], &mut transactional_output)
            == Err(Error::InvalidLength)
            && transactional_output
                .iter()
                .all(|resource| *resource == sentinel);

    let mut dword_memory = [0_u8; 26];
    dword_memory[0] = 0x87;
    dword_memory[1..3].copy_from_slice(&23_u16.to_le_bytes());
    dword_memory[3] = 0;
    dword_memory[4] = 0x0c;
    dword_memory[5] = 0x06;
    dword_memory[10..14].copy_from_slice(&0x8000_0000_u32.to_le_bytes());
    dword_memory[14..18].copy_from_slice(&0x8fff_ffff_u32.to_le_bytes());
    dword_memory[22..26].copy_from_slice(&0x1000_0000_u32.to_le_bytes());
    let dword_memory_valid = decode_address_space_resource(&dword_memory).is_ok_and(|resource| {
        resource.is_some_and(|resource| {
            resource.kind == PciRootResourceKind::Memory
                && resource.base == 0x8000_0000
                && resource.length == 0x1000_0000
                && resource.prefetchable
                && resource.address_width == 32
        })
    });
    let mut word_io = [0_u8; 16];
    word_io[0] = 0x88;
    word_io[1..3].copy_from_slice(&13_u16.to_le_bytes());
    word_io[3] = 1;
    word_io[4] = 0x0c;
    word_io[8..10].copy_from_slice(&0x1000_u16.to_le_bytes());
    word_io[10..12].copy_from_slice(&0x1fff_u16.to_le_bytes());
    word_io[14..16].copy_from_slice(&0x1000_u16.to_le_bytes());
    let word_io_valid = decode_address_space_resource(&word_io).is_ok_and(|resource| {
        resource.is_some_and(|resource| {
            resource.kind == PciRootResourceKind::Io
                && resource.base == 0x1000
                && resource.length == 0x1000
                && !resource.prefetchable
                && resource.address_width == 16
        })
    });

    let mut mcfg_entry = [0_u8; MCFG_ALLOCATION_LENGTH];
    mcfg_entry[..8].copy_from_slice(&0xe000_0000_u64.to_le_bytes());
    mcfg_entry[10] = 0;
    mcfg_entry[11] = 0xff;
    let mcfg_valid = decode_mcfg_allocation(&mcfg_entry).is_ok_and(|allocation| {
        allocation.base_address == 0xe000_0000
            && allocation.segment_group == 0
            && allocation.start_bus == 0
            && allocation.end_bus == 0xff
    });
    mcfg_entry[10] = 2;
    mcfg_entry[11] = 1;
    let malformed_mcfg_rejected = decode_mcfg_allocation(&mcfg_entry) == Err(Error::InvalidLength);

    valid
        && checksum_rejected
        && tpm2_valid
        && tpm2_zero_address_rejected
        && facs_valid
        && facs_short_rejected
        && facs_signature_rejected
        && topology_valid
        && malformed_rejected
        && srat_valid
        && memory_affinity_valid
        && aml_scope_walk
        && aml_device_walk
        && aml_nested_walk
        && aml_root_device_hid_walk
        && aml_unowned_root_hid_walk
        && aml_pkg_short
        && aml_pkg_multi
        && aml_pkg_bounds
        && aml_name_valid
        && aml_name_rejects_lower
        && aml_sleep_discovery
        && resource_template_valid
        && missing_end_tag_rejected
        && transactional_decode
        && dword_memory_valid
        && word_io_valid
        && mcfg_valid
        && malformed_mcfg_rejected
}
