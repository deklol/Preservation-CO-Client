//! Read-only extraction of the original executable's first RT_GROUP_ICON.
use std::{error::Error, io};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
fn invalid() -> Box<dyn Error> {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "Invalid bounded PE icon resource",
    )
    .into()
}
fn word(b: &[u8], p: usize) -> Result<u16> {
    Ok(u16::from_le_bytes(
        b.get(p..p.checked_add(2).ok_or_else(invalid)?)
            .ok_or_else(invalid)?
            .try_into()?,
    ))
}
fn dword(b: &[u8], p: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(
        b.get(p..p.checked_add(4).ok_or_else(invalid)?)
            .ok_or_else(invalid)?
            .try_into()?,
    ))
}
pub fn for_size(ico: &[u8], size: u16) -> Result<Vec<u8>> {
    if word(ico, 0)? != 0 || word(ico, 2)? != 1 {
        return Err(invalid());
    }
    let count = word(ico, 4)? as usize;
    if !(1..=32).contains(&count) {
        return Err(invalid());
    }
    let index = (0..count)
        .min_by_key(|i| {
            let width = ico
                .get(6 + i * 16)
                .copied()
                .map_or(0, |w| if w == 0 { 256 } else { u16::from(w) });
            width.abs_diff(size)
        })
        .ok_or_else(invalid)?;
    let entry = 6 + index * 16;
    let length = dword(ico, entry + 8)? as usize;
    let offset = dword(ico, entry + 12)? as usize;
    if length > 4 * 1024 * 1024 || offset < 6 + count * 16 {
        return Err(invalid());
    }
    let data = ico
        .get(offset..offset.checked_add(length).ok_or_else(invalid)?)
        .ok_or_else(invalid)?;
    let mut out = vec![0, 0, 1, 0, 1, 0];
    out.extend_from_slice(ico.get(entry..entry + 16).ok_or_else(invalid)?);
    out[18..22].copy_from_slice(&22_u32.to_le_bytes());
    out.extend_from_slice(data);
    Ok(out)
}
pub fn extract(b: &[u8]) -> Result<Vec<u8>> {
    if b.len() > 512 * 1024 * 1024 || b.get(..2) != Some(b"MZ") {
        return Err(invalid());
    }
    let pe = dword(b, 0x3c)? as usize;
    if b.get(pe..pe.checked_add(4).ok_or_else(invalid)?) != Some(b"PE\0\0") {
        return Err(invalid());
    }
    let sections = word(b, pe + 6)? as usize;
    if sections > 96 {
        return Err(invalid());
    }
    let optional = pe + 24;
    let optional_size = word(b, pe + 20)? as usize;
    let directories = match word(b, optional)? {
        0x10b => optional + 96,
        0x20b => optional + 112,
        _ => return Err(invalid()),
    };
    let resource_rva = dword(b, directories + 16)?;
    let resource_size = dword(b, directories + 20)? as usize;
    if resource_size == 0 || resource_size > 16 * 1024 * 1024 {
        return Err(invalid());
    }
    let map = |rva: u32, length: usize| -> Result<usize> {
        for i in 0..sections {
            let s = optional + optional_size + i * 40;
            let start = dword(b, s + 12)?;
            let raw = dword(b, s + 16)?;
            if rva >= start && u64::from(rva - start) + length as u64 <= u64::from(raw) {
                let offset = dword(b, s + 20)? as usize + (rva - start) as usize;
                b.get(offset..offset.checked_add(length).ok_or_else(invalid)?)
                    .ok_or_else(invalid)?;
                return Ok(offset);
            }
        }
        Err(invalid())
    };
    let base = map(resource_rva, resource_size)?;
    let resources = &b[base..base + resource_size];
    let directory = |offset: usize, id: Option<u32>| -> Result<u32> {
        let count =
            usize::from(word(resources, offset + 12)?) + usize::from(word(resources, offset + 14)?);
        if count > 4096 {
            return Err(invalid());
        }
        for i in 0..count {
            let p = offset + 16 + i * 8;
            let name = dword(resources, p)?;
            if id.is_none_or(|id| name == id) {
                return dword(resources, p + 4);
            }
        }
        Err(invalid())
    };
    let data = |kind: u32, id: Option<u32>| -> Result<&[u8]> {
        let k = directory(0, Some(kind))?;
        if k & 0x8000_0000 == 0 {
            return Err(invalid());
        }
        let name = directory((k & 0x7fff_ffff) as usize, id)?;
        if name & 0x8000_0000 == 0 {
            return Err(invalid());
        }
        let entry = directory((name & 0x7fff_ffff) as usize, None)?;
        if entry & 0x8000_0000 != 0 {
            return Err(invalid());
        }
        let entry = entry as usize;
        let size = dword(resources, entry + 4)? as usize;
        if size > 4 * 1024 * 1024 {
            return Err(invalid());
        }
        let offset = map(dword(resources, entry)?, size)?;
        Ok(&b[offset..offset + size])
    };
    let group = data(14, None)?;
    let count = word(group, 4)? as usize;
    if word(group, 0)? != 0 || word(group, 2)? != 1 || !(1..=32).contains(&count) {
        return Err(invalid());
    }
    let mut result = vec![0, 0, 1, 0, count as u8, 0];
    result.resize(6 + count * 16, 0);
    for i in 0..count {
        let p = 6 + i * 14;
        let source = group.get(p..p + 14).ok_or_else(invalid)?;
        let image = data(3, Some(u32::from(word(source, 12)?)))?;
        if dword(source, 8)? as usize != image.len() {
            return Err(invalid());
        }
        let offset = result.len() as u32;
        let e = 6 + i * 16;
        result[e..e + 12].copy_from_slice(&source[..12]);
        result[e + 12..e + 16].copy_from_slice(&offset.to_le_bytes());
        result.extend_from_slice(image);
    }
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn title_and_taskbar_select_their_native_sizes() {
        let mut ico = vec![0; 40];
        ico[2] = 1;
        ico[4] = 2;
        for (i, size) in [16_u8, 32].into_iter().enumerate() {
            let p = 6 + i * 16;
            ico[p] = size;
            ico[p + 1] = size;
            ico[p + 8] = 1;
            ico[p + 12] = (38 + i) as u8;
            ico[38 + i] = (i + 1) as u8;
        }
        assert_eq!(*for_size(&ico, 16).unwrap().last().unwrap(), 1);
        assert_eq!(*for_size(&ico, 32).unwrap().last().unwrap(), 2);
        for end in 0..ico.len() {
            assert!(for_size(&ico[..end], 32).is_err());
        }
    }
    #[test]
    fn malformed_pe_offsets_are_rejected_without_panics() {
        for n in [0, 2, 63, 64, 128, 512] {
            let mut b = vec![0; n];
            if n >= 2 {
                b[..2].copy_from_slice(b"MZ");
            }
            assert!(extract(&b).is_err());
        }
        let mut b = vec![0; 64];
        b[..2].copy_from_slice(b"MZ");
        b[60..64].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(extract(&b).is_err());
    }
}
