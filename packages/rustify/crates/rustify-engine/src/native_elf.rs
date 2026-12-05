
const MAX_FILE: usize = 64 * 1024 * 1024;
const MAX_SECTIONS: usize = 4096;
const MAX_SYMBOLS: usize = 100_000;
const MAX_OWNED_BYTES: usize = 64 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElfError {
    Unsupported,
    Malformed,
    Limit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function {
    pub symbol_index: usize,
    pub name: Vec<u8>,
    pub declared_size: u64,
    pub file_offset: Option<usize>,
    pub bytes: Option<Vec<u8>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inventory {
    pub symbol_table_present: bool,
    pub functions: Vec<Function>,
}

#[derive(Clone, Copy)]
struct Section {
    kind: u32,
    flags: u64,
    address: u64,
    offset: usize,
    size: usize,
    link: usize,
    entry_size: usize,
}

fn slice(data: &[u8], start: usize, len: usize) -> Result<&[u8], ElfError> {
    let end = start.checked_add(len).ok_or(ElfError::Malformed)?;
    data.get(start..end).ok_or(ElfError::Malformed)
}

fn array<const N: usize>(data: &[u8], start: usize) -> Result<[u8; N], ElfError> {
    slice(data, start, N)?
        .try_into()
        .map_err(|_| ElfError::Malformed)
}

fn u16_at(data: &[u8], start: usize) -> Result<u16, ElfError> {
    Ok(u16::from_le_bytes(array(data, start)?))
}

fn u32_at(data: &[u8], start: usize) -> Result<u32, ElfError> {
    Ok(u32::from_le_bytes(array(data, start)?))
}

fn u64_at(data: &[u8], start: usize) -> Result<u64, ElfError> {
    Ok(u64::from_le_bytes(array(data, start)?))
}

fn size(value: u64) -> Result<usize, ElfError> {
    usize::try_from(value).map_err(|_| ElfError::Limit)
}

fn section(data: &[u8]) -> Result<Section, ElfError> {
    Ok(Section {
        kind: u32_at(data, 4)?,
        flags: u64_at(data, 8)?,
        address: u64_at(data, 16)?,
        offset: size(u64_at(data, 24)?)?,
        size: size(u64_at(data, 32)?)?,
        link: size(u64::from(u32_at(data, 40)?))?,
        entry_size: size(u64_at(data, 56)?)?,
    })
}

fn charge(owned: &mut usize, n: usize) -> Result<(), ElfError> {
    *owned = owned.checked_add(n).ok_or(ElfError::Limit)?;
    if *owned > MAX_OWNED_BYTES {
        return Err(ElfError::Limit);
    }
    Ok(())
}

pub fn inspect(data: &[u8]) -> Result<Inventory, ElfError> {
    if data.len() > MAX_FILE {
        return Err(ElfError::Limit);
    }
    if slice(data, 0, 4)? != b"\x7fELF" {
        return Err(ElfError::Unsupported);
    }
    let header = slice(data, 0, 64)?;
    if header[4..7] != [2, 1, 1] || u16_at(header, 18)? != 62 {
        return Err(ElfError::Unsupported);
    }
    if u32_at(header, 20)? != 1 || u16_at(header, 52)? != 64 {
        return Err(ElfError::Malformed);
    }
    let file_type = u16_at(header, 16)?;
    if !matches!(file_type, 1..=3) {
        return Err(ElfError::Unsupported);
    }
    let table = size(u64_at(header, 40)?)?;
    let count = usize::from(u16_at(header, 60)?);
    let empty = || Inventory {
        symbol_table_present: false,
        functions: vec![],
    };
    if table == 0 && count == 0 {
        return Ok(empty());
    }
    if table == 0 || count == 0 || u16_at(header, 58)? != 64 {
        return Err(ElfError::Unsupported);
    }
    if count > MAX_SECTIONS {
        return Err(ElfError::Limit);
    }
    let table_bytes = slice(data, table, count * 64)?;
    let sections = table_bytes
        .chunks_exact(64)
        .map(section)
        .collect::<Result<Vec<_>, _>>()?;
    let mut tables = sections.iter().filter(|row| row.kind == 2);
    let Some(symbols) = tables.next() else {
        return Ok(empty());
    };
    if tables.next().is_some() || symbols.entry_size != 24 || symbols.size % 24 != 0 {
        return Err(ElfError::Unsupported);
    }
    let count = symbols.size / 24;
    if count > MAX_SYMBOLS {
        return Err(ElfError::Limit);
    }
    let strings = sections.get(symbols.link).ok_or(ElfError::Malformed)?;
    if strings.kind != 3 {
        return Err(ElfError::Malformed);
    }
    let strings = slice(data, strings.offset, strings.size)?;
    let raw = slice(data, symbols.offset, symbols.size)?;
    let mut functions = Vec::new();
    let mut owned = 0;
    for (symbol_index, row) in raw.chunks_exact(24).enumerate() {
        if row[4] & 0x0f != 2 {
            continue;
        }
        let name_start = size(u64::from(u32_at(row, 0)?))?;
        let name_tail = strings.get(name_start..).ok_or(ElfError::Malformed)?;
        let name_end = name_tail
            .iter()
            .position(|&byte| byte == 0)
            .ok_or(ElfError::Malformed)?;
        charge(&mut owned, name_end)?;
        let name = name_tail[..name_end].to_vec();
        let section_index = usize::from(u16_at(row, 6)?);
        let value = u64_at(row, 8)?;
        let declared_size = u64_at(row, 16)?;
        let mut function = Function {
            symbol_index,
            name,
            declared_size,
            file_offset: None,
            bytes: None,
        };
        if section_index == 0xffff {
            return Err(ElfError::Unsupported);
        }
        if section_index != 0 && section_index < 0xff00 {
            let target = sections.get(section_index).ok_or(ElfError::Malformed)?;
            if declared_size != 0 && target.kind == 1 && target.flags & 4 != 0 {
                let relative = if file_type == 1 {
                    value
                } else {
                    value
                        .checked_sub(target.address)
                        .ok_or(ElfError::Malformed)?
                };
                let relative = size(relative)?;
                let length = size(declared_size)?;
                let section_bytes = slice(data, target.offset, target.size)?;
                let body = slice(section_bytes, relative, length)?;
                charge(&mut owned, length)?;
                function.file_offset = Some(
                    target
                        .offset
                        .checked_add(relative)
                        .ok_or(ElfError::Malformed)?,
                );
                function.bytes = Some(body.to_vec());
            }
        }
        functions.push(function);
    }
    Ok(Inventory {
        symbol_table_present: true,
        functions,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header() -> Vec<u8> {
        let mut data = vec![0; 64];
        data[..7].copy_from_slice(b"\x7fELF\x02\x01\x01");
        data[16..18].copy_from_slice(&1u16.to_le_bytes());
        data[18..20].copy_from_slice(&62u16.to_le_bytes());
        data[20..24].copy_from_slice(&1u32.to_le_bytes());
        data[52..54].copy_from_slice(&64u16.to_le_bytes());
        data
    }

    #[test]
    fn sectionless_is_not_complete_discovery() {
        let result = inspect(&header()).unwrap();
        assert!(!result.symbol_table_present);
        assert!(result.functions.is_empty());
    }

    #[test]
    fn invalid_format_and_truncated_header_are_distinct() {
        assert_eq!(inspect(b"nope"), Err(ElfError::Unsupported));
        assert_eq!(inspect(b"\x7fELF"), Err(ElfError::Malformed));
        let mut data = header();
        data[5] = 2;
        assert_eq!(inspect(&data), Err(ElfError::Unsupported));
    }

    #[test]
    fn truncated_section_table_refused() {
        let mut data = header();
        data[40..48].copy_from_slice(&64u64.to_le_bytes());
        data[58..60].copy_from_slice(&64u16.to_le_bytes());
        data[60..62].copy_from_slice(&2u16.to_le_bytes());
        assert_eq!(inspect(&data), Err(ElfError::Malformed));
    }
}
