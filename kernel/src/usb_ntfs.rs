//! Read-only NTFS access through a bounded USB partition view.
use alloc::{format, string::String, vec, vec::Vec};
use binrw::io::{self, Read, Seek, SeekFrom};
use ntfs::attribute_value::{NtfsAttributeValue, NtfsNonResidentAttributeValue};
use ntfs::indexes::NtfsFileNameIndex;
use ntfs::structured_values::NtfsFileAttributeFlags;
use ntfs::{
    Ntfs, NtfsAttributeFlags, NtfsAttributeType, NtfsFile, NtfsFileFlags, NtfsFileReference,
    NtfsIndex, NtfsReadSeek,
};

use crate::block::{BlockDevice, SECTOR_SIZE};
use crate::{config, vfs};

const MAX_RECORD_SIZE: u32 = 16 * 1024;
// The desktop and other USB attachments share the fixed VFS node table.
const MAX_PUBLISHED_ENTRIES: usize = 8;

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
    let blocked = NtfsFileAttributeFlags::REPARSE_POINT | NtfsFileAttributeFlags::ENCRYPTED;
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
    while index < directories.len() && count < MAX_PUBLISHED_ENTRIES {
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
    while *count < MAX_PUBLISHED_ENTRIES {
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
    if attribute.flags().contains(NtfsAttributeFlags::ENCRYPTED) {
        return None;
    }
    if attribute.flags().contains(NtfsAttributeFlags::COMPRESSED)
        && matches!(
            attribute.value(reader).ok()?,
            NtfsAttributeValue::AttributeListNonResident(_)
        )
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
    if attribute.flags().contains(NtfsAttributeFlags::ENCRYPTED) {
        return None;
    }
    let mut value = attribute.value(reader).ok()?;
    let count = usize::try_from(value.len().saturating_sub(offset as u64))
        .ok()?
        .min(output.len());
    if count != 0 {
        if attribute.flags().contains(NtfsAttributeFlags::COMPRESSED) {
            match &value {
                NtfsAttributeValue::NonResident(stream) => {
                    read_compressed(ntfs, reader, stream, offset as u64, &mut output[..count])?;
                    return Some(count);
                }
                NtfsAttributeValue::Resident(_) => {}
                NtfsAttributeValue::AttributeListNonResident(_) => return None,
            }
        }
        value.seek(reader, SeekFrom::Start(offset as u64)).ok()?;
        value.read_exact(reader, &mut output[..count]).ok()?;
    }
    Some(count)
}

fn read_compressed(
    ntfs: &Ntfs,
    reader: &mut Reader<'_>,
    stream: &NtfsNonResidentAttributeValue<'_, '_>,
    offset: u64,
    output: &mut [u8],
) -> Option<()> {
    const CLUSTERS_PER_UNIT: usize = 16;
    let cluster = ntfs.cluster_size() as usize;
    if !(SECTOR_SIZE..=4096).contains(&cluster) {
        return None;
    }
    let unit = cluster * CLUSTERS_PER_UNIT;
    let mut encoded = vec![0; unit];
    let mut decoded = vec![0; unit];
    let mut unit_start = offset / unit as u64 * unit as u64;
    let mut copied = 0;
    let mut runs = stream.data_runs();
    let mut run = runs.next()?.ok()?;
    let mut run_start = 0_u64;
    while copied < output.len() {
        let needed = usize::try_from((stream.len() - unit_start).min(unit as u64)).ok()?;
        let unit_end = unit_start.checked_add(unit as u64)?;
        let mut cursor = unit_start;
        let mut allocated = 0;
        let mut sparse = false;
        while cursor < unit_end {
            let run_end = run_start.checked_add(run.allocated_size())?;
            if run_end <= cursor {
                run_start = run_end;
                let Some(next) = runs.next() else {
                    if cursor >= unit_start + needed as u64 {
                        break;
                    }
                    return None;
                };
                run = next.ok()?;
                continue;
            }
            let end = run_end.min(unit_end);
            let length = usize::try_from(end - cursor).ok()?;
            if let Some(position) = run.data_position().value() {
                if sparse {
                    return None;
                }
                let start = position.get().checked_add(cursor - run_start)?;
                reader.seek(SeekFrom::Start(start)).ok()?;
                reader
                    .read_exact(encoded.get_mut(allocated..allocated + length)?)
                    .ok()?;
                allocated += length;
            } else {
                sparse = true;
            }
            cursor = end;
        }
        let start = usize::try_from(offset.saturating_sub(unit_start)).ok()?;
        let length = (output.len() - copied).min(needed.checked_sub(start)?);
        let target = &mut output[copied..copied + length];
        if allocated == 0 {
            target.fill(0);
        } else if !sparse {
            target.copy_from_slice(encoded.get(start..start + length)?);
        } else {
            let decoded_size = decode_lznt1(&encoded[..allocated], &mut decoded)?;
            if start + length > decoded_size {
                return None;
            }
            target.copy_from_slice(&decoded[start..start + length]);
        }
        copied += length;
        unit_start = unit_end;
    }
    Some(())
}

fn decode_lznt1(input: &[u8], output: &mut [u8]) -> Option<usize> {
    const CHUNK: usize = 4096;
    let mut source = 0;
    let mut written = 0;
    while source < input.len() && written < output.len() {
        let header = u16::from_le_bytes(input.get(source..source + 2)?.try_into().ok()?);
        source += 2;
        if header == 0 {
            break;
        }
        if header & 0x7000 != 0x3000 {
            return None;
        }
        let end = source + usize::from(header & 0x0fff) + 1;
        let chunk = input.get(source..end)?;
        source = end;
        let chunk_start = written;
        if header & 0x8000 == 0 {
            output
                .get_mut(written..written + chunk.len())?
                .copy_from_slice(chunk);
            written += chunk.len();
            continue;
        }
        let mut remaining = chunk;
        while let Some((&flags, rest)) = remaining.split_first() {
            remaining = rest;
            for bit in 0..8 {
                if remaining.is_empty() {
                    break;
                }
                let in_chunk = written - chunk_start;
                if flags & (1 << bit) == 0 {
                    if in_chunk == CHUNK {
                        return None;
                    }
                    *output.get_mut(written)? = remaining[0];
                    remaining = &remaining[1..];
                    written += 1;
                    continue;
                }
                let token = u16::from_le_bytes(remaining.get(..2)?.try_into().ok()?);
                remaining = &remaining[2..];
                let mut shift = 12;
                let mut position = in_chunk.saturating_sub(1);
                while position >= 16 {
                    shift -= 1;
                    position >>= 1;
                }
                let distance = usize::from(token >> shift) + 1;
                let length = usize::from(token & ((1 << shift) - 1)) + 3;
                if distance > in_chunk || length > CHUNK - in_chunk {
                    return None;
                }
                for _ in 0..length {
                    *output.get_mut(written)? = output[written - distance];
                    written += 1;
                }
            }
        }
    }
    Some(written)
}
