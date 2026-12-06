//! Read-only NTFS access through a bounded USB partition view.
use alloc::{format, string::String, vec::Vec};
use binrw::io::{self, Read, Seek, SeekFrom};
use ntfs::attribute_value::NtfsAttributeValue;
use ntfs::indexes::NtfsFileNameIndex;
use ntfs::structured_values::NtfsFileAttributeFlags;
use ntfs::{
    Ntfs, NtfsAttributeFlags, NtfsAttributeType, NtfsFile, NtfsFileFlags, NtfsFileReference,
    NtfsIndex, NtfsReadSeek,
};

use crate::block::{BlockDevice, SECTOR_SIZE};
use crate::{config, vfs};

const MAX_RECORD_SIZE: u32 = 16 * 1024;

pub(super) struct Reader<'a> {
    disk: &'a mut dyn BlockDevice,
    length: u64,
    position: u64,
    cached_lba: Option<u64>,
    sector: [u8; SECTOR_SIZE],
    remaining_reads: usize,
    reading_index: bool,
}

impl<'a> Reader<'a> {
    fn new(disk: &'a mut dyn BlockDevice) -> Option<Self> {
        Some(Self {
            length: disk.sector_count().checked_mul(SECTOR_SIZE as u64)?,
            disk,
            position: 0,
            cached_lba: None,
            sector: [0; SECTOR_SIZE],
            remaining_reads: 4096,
            reading_index: false,
        })
    }

    pub(super) fn open(disk: &'a mut dyn BlockDevice) -> Option<(Self, Ntfs)> {
        let mut reader = Self::new(disk)?;
        let volume = reader.read_boot_volume()?;
        Some((reader, volume))
    }

    fn read_boot_volume(&mut self) -> Option<Ntfs> {
        let mut boot = [0; SECTOR_SIZE];
        self.read_exact(&mut boot).ok()?;
        if &boot[3..11] != b"NTFS    " || boot[510..] != [0x55, 0xaa] {
            return None;
        }
        let sector_size = u64::from(u16::from_le_bytes([boot[11], boot[12]]));
        let sectors_per_cluster = u64::from(boot[13]);
        let cluster_size = sector_size.checked_mul(sectors_per_cluster)?;
        for encoding in [boot[64] as i8, boot[68] as i8] {
            let record_size = if encoding.is_negative() {
                1_u64.checked_shl(u32::from(encoding.unsigned_abs()))?
            } else {
                cluster_size.checked_mul(encoding as u64)?
            };
            if !(1024..=u64::from(MAX_RECORD_SIZE)).contains(&record_size)
                || !record_size.is_power_of_two()
            {
                return None;
            }
        }
        let sectors = u64::from_le_bytes(boot[40..48].try_into().ok()?);
        if sector_size != SECTOR_SIZE as u64 || sectors == 0 || sectors > self.length / sector_size
        {
            return None;
        }
        self.length = sectors * sector_size;
        self.seek(SeekFrom::Start(0)).ok()?;
        Ntfs::new(self).ok()
    }

    fn read_index<R>(&mut self, operation: impl FnOnce(&mut Self) -> R) -> R {
        self.reading_index = true;
        let result = operation(self);
        self.reading_index = false;
        result
    }
}

impl Read for Reader<'_> {
    fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
        let mut copied = 0;
        while copied < output.len() && self.position < self.length {
            self.remaining_reads = self
                .remaining_reads
                .checked_sub(1)
                .ok_or(io::ErrorKind::Other)?;
            let lba = self.position / SECTOR_SIZE as u64;
            if self.cached_lba != Some(lba) {
                self.cached_lba = None;
                self.disk
                    .read_sector(lba, &mut self.sector)
                    .map_err(|_| io::ErrorKind::Other)?;
                self.cached_lba = Some(lba);
            }
            let start = (self.position % SECTOR_SIZE as u64) as usize;
            let count = (output.len() - copied).min(SECTOR_SIZE - start);
            output[copied..copied + count].copy_from_slice(&self.sector[start..start + count]);
            self.position += count as u64;
            copied += count;
        }
        // The parser uses these offsets as a slice range after sector fixup.
        // They live in the first sector, before its fixup bytes.
        if self.reading_index && output[..copied].starts_with(b"INDX") {
            let fields = output[..copied]
                .get(24..36)
                .ok_or(io::ErrorKind::InvalidData)?;
            let (words, _) = fields.as_chunks::<4>();
            let first = u32::from_le_bytes(words[0]);
            let used = u32::from_le_bytes(words[1]);
            let allocated = u32::from_le_bytes(words[2]);
            if !(16..=used).contains(&first) || used > allocated || allocated > MAX_RECORD_SIZE - 24
            {
                return Err(io::ErrorKind::InvalidData.into());
            }
        }
        Ok(copied)
    }
}

impl Seek for Reader<'_> {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        let next = match from {
            SeekFrom::Start(position) => Some(position),
            SeekFrom::End(delta) => self.length.checked_add_signed(delta),
            SeekFrom::Current(delta) => self.position.checked_add_signed(delta),
        };
        self.position = next
            .filter(|&position| position <= self.length)
            .ok_or(io::ErrorKind::InvalidInput)?;
        Ok(self.position)
    }
}

fn open_entry<'n>(
    ntfs: &'n Ntfs,
    reader: &mut Reader<'_>,
    entry: NtfsFileReference,
) -> Option<NtfsFile<'n>> {
    if entry.file_record_number() < 16 {
        return None;
    }
    let file = entry.to_file(ntfs, reader).ok()?;
    let blocked = NtfsFileAttributeFlags::REPARSE_POINT
        | NtfsFileAttributeFlags::COMPRESSED
        | NtfsFileAttributeFlags::ENCRYPTED;
    (file.sequence_number() == entry.sequence_number()
        && file.flags().contains(NtfsFileFlags::IN_USE)
        && !file.info().ok()?.file_attributes().intersects(blocked))
    .then_some(file)
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && !matches!(name, "." | "..")
        && !name
            .chars()
            .any(|character| character.is_control() || matches!(character, '/' | '\\' | ':'))
}

fn directory_index<'n, 'f>(
    file: &'f NtfsFile<'n>,
    reader: &mut Reader<'_>,
) -> Option<NtfsIndex<'n, 'f, NtfsFileNameIndex>> {
    if !file.is_directory() {
        return None;
    }
    let mut attributes = file.attributes();
    let mut root = None;
    let mut allocation = None;
    while let Some(item) = attributes.next(reader) {
        let item = item.ok()?;
        let attribute = item.to_attribute().ok()?;
        let kind = attribute.ty().ok();
        if !matches!(
            kind,
            Some(NtfsAttributeType::IndexRoot | NtfsAttributeType::IndexAllocation)
        ) || attribute.name().ok()?.to_string_lossy() != "$I30"
        {
            continue;
        }
        if kind == Some(NtfsAttributeType::IndexAllocation) {
            allocation = Some(item);
            continue;
        }
        let NtfsAttributeValue::Resident(value) = attribute.value(reader).ok()? else {
            return None;
        };
        let bytes = value.data();
        let record_size = u32::from_le_bytes(bytes.get(8..12)?.try_into().ok()?);
        let first_entry = u32::from_le_bytes(bytes.get(16..20)?.try_into().ok()?);
        let used = u32::from_le_bytes(bytes.get(20..24)?.try_into().ok()?);
        if !(1024..=MAX_RECORD_SIZE).contains(&record_size)
            || !record_size.is_power_of_two()
            || !(16..=used).contains(&first_entry)
            || used as usize > bytes.len().checked_sub(16)?
        {
            return None;
        }
        root = Some(item);
    }
    NtfsIndex::new(root?, allocation).ok()
}

pub(super) fn publish(ntfs: &Ntfs, reader: &mut Reader<'_>, path: &str) -> Option<usize> {
    let root = ntfs.root_directory(reader).ok()?;
    let mut directories = Vec::new();
    let mut count = 0;
    publish_directory(ntfs, reader, &root, path, &mut directories, &mut count)?;
    // Breadth-first publication gives root entries priority over subtrees.
    let mut index = 0;
    while index < directories.len() && count < config::MAX_VFS_NODES {
        let (reference, path) = directories[index].clone();
        index += 1;
        if let Some(file) = open_entry(ntfs, reader, reference) {
            let _ = publish_directory(ntfs, reader, &file, &path, &mut directories, &mut count);
        }
    }
    Some(count)
}

fn publish_directory(
    ntfs: &Ntfs,
    reader: &mut Reader<'_>,
    directory: &NtfsFile<'_>,
    path: &str,
    directories: &mut Vec<(NtfsFileReference, String)>,
    count: &mut usize,
) -> Option<()> {
    let index = directory_index(directory, reader)?;
    let mut entries = index.entries();
    while *count < config::MAX_VFS_NODES {
        let Some(entry) = reader.read_index(|reader| entries.next(reader)) else {
            break;
        };
        let entry = entry.ok()?;
        let reference = entry.file_reference();
        let Some(key) = entry.key().and_then(Result::ok) else {
            continue;
        };
        let Ok(name) = key.name().to_string() else {
            continue;
        };
        if !valid_name(&name) || path.len() + 1 + name.len() >= config::MAX_PATH_SIZE {
            continue;
        }
        let Some(file) = open_entry(ntfs, reader, reference) else {
            continue;
        };
        let child = format!("{path}/{name}");
        if file.is_directory() {
            match vfs::mkdir(&child) {
                Ok(()) => directories.push((reference, child)),
                Err(vfs::Error::Full) => return Some(()),
                Err(_) => continue,
            }
        } else {
            let Some(size) = file_size(&file, reader) else {
                continue;
            };
            match vfs::create_disk_file_with_writable(&child, size, false) {
                Ok(()) => {}
                Err(vfs::Error::Full) => return Some(()),
                Err(_) => continue,
            }
        }
        *count += 1;
    }
    Some(())
}

fn file_size(file: &NtfsFile<'_>, reader: &mut Reader<'_>) -> Option<usize> {
    let item = file.data(reader, "")?.ok()?;
    let attribute = item.to_attribute().ok()?;
    if attribute
        .flags()
        .intersects(NtfsAttributeFlags::COMPRESSED | NtfsAttributeFlags::ENCRYPTED)
    {
        return None;
    }
    usize::try_from(attribute.value_length()).ok()
}

pub(super) fn read(
    ntfs: &Ntfs,
    reader: &mut Reader<'_>,
    path: &str,
    offset: usize,
    output: &mut [u8],
) -> Option<usize> {
    let mut file = ntfs.root_directory(reader).ok()?;
    for component in path.split('/') {
        let index = directory_index(&file, reader)?;
        let mut entries = index.entries();
        let reference = loop {
            let entry = reader.read_index(|reader| entries.next(reader))?.ok()?;
            if entry
                .key()
                .and_then(Result::ok)
                .and_then(|name| name.name().to_string().ok())
                .is_some_and(|name| name == component)
            {
                break entry.file_reference();
            }
        };
        file = open_entry(ntfs, reader, reference)?;
    }
    if file.is_directory() {
        return None;
    }
    let item = file.data(reader, "")?.ok()?;
    let attribute = item.to_attribute().ok()?;
    if attribute
        .flags()
        .intersects(NtfsAttributeFlags::COMPRESSED | NtfsAttributeFlags::ENCRYPTED)
    {
        return None;
    }
    let mut value = attribute.value(reader).ok()?;
    let count = usize::try_from(value.len().saturating_sub(offset as u64))
        .ok()?
        .min(output.len());
    if count != 0 {
        value.seek(reader, SeekFrom::Start(offset as u64)).ok()?;
        value.read_exact(reader, &mut output[..count]).ok()?;
    }
    Some(count)
}
