//! Bounded on-disk PE32 import reader. RVAs are never treated as file offsets.
use std::io::{Error, ErrorKind, Result};

fn invalid() -> Error {
    Error::new(
        ErrorKind::InvalidData,
        "Unsupported or malformed x86 PE image",
    )
}
fn word(bytes: &[u8], at: usize) -> Result<u16> {
    Ok(u16::from_le_bytes(
        bytes
            .get(at..at + 2)
            .ok_or_else(invalid)?
            .try_into()
            .unwrap(),
    ))
}
fn dword(bytes: &[u8], at: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(
        bytes
            .get(at..at + 4)
            .ok_or_else(invalid)?
            .try_into()
            .unwrap(),
    ))
}

pub struct Image<'a> {
    bytes: &'a [u8],
    sections: usize,
    count: usize,
    optional: usize,
    pub size: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketApi {
    Connect,
    Send,
    Recv,
    Close,
}
impl SocketApi {
    pub fn index(self) -> usize {
        self as usize
    }
    fn identify(entry: u32, name: Option<&[u8]>) -> Option<Self> {
        match (entry, name) {
            (0x80000004, _) | (_, Some(b"connect")) => Some(Self::Connect),
            (0x80000013, _) | (_, Some(b"send")) => Some(Self::Send),
            (0x80000010, _) | (_, Some(b"recv")) => Some(Self::Recv),
            (0x80000003, _) | (_, Some(b"closesocket")) => Some(Self::Close),
            _ => None,
        }
    }
}

impl<'a> Image<'a> {
    pub fn parse(bytes: &'a [u8]) -> Result<Self> {
        if bytes.len() > 64 * 1024 * 1024 || bytes.get(..2) != Some(b"MZ") {
            return Err(invalid());
        }
        let pe = dword(bytes, 0x3c)? as usize;
        if pe > bytes.len().saturating_sub(24)
            || bytes.get(pe..pe + 4) != Some(b"PE\0\0")
            || word(bytes, pe + 4)? != 0x14c
        {
            return Err(invalid());
        }
        let optional = pe + 24;
        let optional_size = word(bytes, pe + 20)? as usize;
        let count = word(bytes, pe + 6)? as usize;
        let sections = optional + optional_size;
        if optional_size < 112
            || count == 0
            || count > 96
            || word(bytes, optional)? != 0x10b
            || dword(bytes, optional + 92)? < 2
            || sections + count * 40 > bytes.len()
        {
            return Err(invalid());
        }
        let size = dword(bytes, optional + 56)?;
        if size == 0 || size > 256 * 1024 * 1024 {
            return Err(invalid());
        }
        Ok(Self {
            bytes,
            sections,
            count,
            optional,
            size,
        })
    }

    fn offset(&self, rva: u32, length: usize) -> Result<usize> {
        for index in 0..self.count {
            let at = self.sections + index * 40;
            let start = dword(self.bytes, at + 12)?;
            let raw_size = dword(self.bytes, at + 16)?;
            if let Some(delta) = rva.checked_sub(start) {
                if u64::from(delta) + length as u64 <= u64::from(raw_size) {
                    let offset = u64::from(dword(self.bytes, at + 20)?) + u64::from(delta);
                    if offset + length as u64 <= self.bytes.len() as u64 {
                        return Ok(offset as usize);
                    }
                }
            }
        }
        Err(invalid())
    }

    fn string(&self, rva: u32) -> Result<&[u8]> {
        let at = self.offset(rva, 1)?;
        let tail = &self.bytes[at..self.bytes.len().min(at + 256)];
        let end = tail
            .iter()
            .position(|byte| *byte == 0)
            .ok_or_else(invalid)?;
        self.offset(rva, end + 1)?;
        Ok(&tail[..end])
    }

    /// IAT slot RVAs for Winsock connect, including the ordinal-4 import.
    pub fn connect_slots(&self) -> Result<Vec<u32>> {
        Ok(self
            .socket_slots()?
            .into_iter()
            .filter_map(|(rva, api)| (api == SocketApi::Connect).then_some(rva))
            .collect())
    }

    pub fn socket_slots(&self) -> Result<Vec<(u32, SocketApi)>> {
        let imports = dword(self.bytes, self.optional + 104)?;
        let size = dword(self.bytes, self.optional + 108)?;
        if imports == 0 && size == 0 {
            return Ok(Vec::new());
        }
        if !(20..=65536).contains(&size) {
            return Err(invalid());
        }
        let mut slots = Vec::new();
        for index in 0..size / 20 {
            let at = self.offset(imports.checked_add(index * 20).ok_or_else(invalid)?, 20)?;
            let lookup = dword(self.bytes, at)?;
            let name = dword(self.bytes, at + 12)?;
            let iat = dword(self.bytes, at + 16)?;
            if self.bytes[at..at + 20].iter().all(|byte| *byte == 0) {
                return Ok(slots);
            }
            let dll = self.string(name)?;
            if !dll.eq_ignore_ascii_case(b"wsock32.dll") && !dll.eq_ignore_ascii_case(b"ws2_32.dll")
            {
                continue;
            }
            // A bound IAT without an original lookup table is not safe to guess.
            if lookup == 0 || iat == 0 {
                return Err(invalid());
            }
            let mut terminated = false;
            for item in 0..4096u32 {
                let delta = item * 4;
                let entry = dword(
                    self.bytes,
                    self.offset(lookup.checked_add(delta).ok_or_else(invalid)?, 4)?,
                )?;
                if entry == 0 {
                    terminated = true;
                    break;
                }
                let name = if entry & 0x80000000 != 0 {
                    None
                } else {
                    Some(self.string(entry.checked_add(2).ok_or_else(invalid)?)?)
                };
                if let Some(api) = SocketApi::identify(entry, name) {
                    let slot = iat.checked_add(delta).ok_or_else(invalid)?;
                    if slot % 4 != 0
                        || slot
                            .checked_add(4)
                            .filter(|end| *end <= self.size)
                            .is_none()
                    {
                        return Err(invalid());
                    }
                    slots.push((slot, api));
                }
            }
            if !terminated {
                return Err(invalid());
            }
        }
        Err(invalid())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn put(b: &mut [u8], at: usize, n: u32) {
        b[at..at + 4].copy_from_slice(&n.to_le_bytes());
    }
    fn fixture() -> Vec<u8> {
        let mut b = vec![0; 1024];
        b[..2].copy_from_slice(b"MZ");
        put(&mut b, 0x3c, 0x80);
        b[0x80..0x84].copy_from_slice(b"PE\0\0");
        b[0x84..0x86].copy_from_slice(&0x14cu16.to_le_bytes());
        b[0x86] = 1;
        b[0x94] = 0xe0;
        b[0x98..0x9a].copy_from_slice(&0x10bu16.to_le_bytes());
        put(&mut b, 0x98 + 56, 0x2000);
        put(&mut b, 0x98 + 92, 16);
        put(&mut b, 0x98 + 104, 0x1000);
        put(&mut b, 0x98 + 108, 40);
        put(&mut b, 0x178 + 12, 0x1000);
        put(&mut b, 0x178 + 16, 512);
        put(&mut b, 0x178 + 20, 512);
        put(&mut b, 512, 0x1040);
        put(&mut b, 524, 0x1060);
        put(&mut b, 528, 0x1080);
        put(&mut b, 576, 0x80000004);
        b[608..620].copy_from_slice(b"WSOCK32.dll\0");
        b
    }
    #[test]
    fn ordinal_and_named_imports() {
        let mut b = fixture();
        assert_eq!(
            Image::parse(&b).unwrap().connect_slots().unwrap(),
            vec![0x1080]
        );
        put(&mut b, 576, 0x10a0);
        b[674..682].copy_from_slice(b"connect\0");
        assert_eq!(
            Image::parse(&b).unwrap().connect_slots().unwrap(),
            vec![0x1080]
        );
    }
    #[test]
    fn malformed_inputs_are_rejected_without_panics() {
        let b = fixture();
        for end in 0..b.len() {
            let _ = Image::parse(&b[..end]).and_then(|p| p.connect_slots());
        }
        let mut b = b;
        put(&mut b, 528, u32::MAX);
        assert!(Image::parse(&b).unwrap().connect_slots().is_err());
        put(&mut b, 0x3c, u32::MAX);
        assert!(Image::parse(&b).is_err());
    }
    #[test]
    fn trace_imports_match_winsock_names_and_ordinals() {
        for (ordinal, name, api) in [
            (4, b"connect".as_slice(), SocketApi::Connect),
            (19, b"send".as_slice(), SocketApi::Send),
            (16, b"recv".as_slice(), SocketApi::Recv),
            (3, b"closesocket".as_slice(), SocketApi::Close),
        ] {
            let mut bytes = fixture();
            put(&mut bytes, 576, 0x80000000 | ordinal);
            assert_eq!(
                Image::parse(&bytes).unwrap().socket_slots().unwrap(),
                vec![(0x1080, api)]
            );
            put(&mut bytes, 576, 0x10a0);
            bytes[674..674 + name.len()].copy_from_slice(name);
            assert_eq!(
                Image::parse(&bytes).unwrap().socket_slots().unwrap(),
                vec![(0x1080, api)]
            );
        }
    }
}
