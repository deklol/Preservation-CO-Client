//! Bounded native wire fields; no UI or socket ownership.
use crate::Result;
use encoding_rs::GBK;

pub const EMBEDDED_P: &str = "E7A69EBDF105F2A6BBDEAD7E798F76A209AD73FB466431E2E7352ED262F8C558F10BEFEA977DE9E21DCEE9B04D245F300ECCBBA03E72630556D011023F9E857F";
pub const NATIVE_P: &str = "C87E3BD3B770698EFC62DFD3EA5D80814E07301A564B2271410A349574866DC69EE44E523E85BA371CC5772C97B202B519638962E2EF8CAB127F866929845B43";
pub fn legacy(text: &str) -> Result<Vec<u8>> {
    let (bytes, _, failed) = GBK.encode(text);
    if failed || bytes.len() > 15 || bytes.iter().any(|b| *b == 0 || *b < 32) {
        return Err("Account, password and realm must fit 15 original-client bytes".into());
    }
    Ok(bytes.into_owned())
}
pub fn word(bytes: &[u8], offset: usize) -> Result<u16> {
    Ok(u16::from_le_bytes(
        bytes
            .get(offset..offset + 2)
            .ok_or("Truncated packet word")?
            .try_into()?,
    ))
}
pub fn dword(bytes: &[u8], offset: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(
        bytes
            .get(offset..offset + 4)
            .ok_or("Truncated packet dword")?
            .try_into()?,
    ))
}
pub fn fixed(bytes: &[u8], offset: usize) -> Result<&[u8]> {
    let field = bytes
        .get(offset..offset + 16)
        .ok_or("Truncated fixed text")?;
    Ok(&field[..field
        .iter()
        .position(|b| *b == 0)
        .ok_or("Unterminated fixed text")?])
}
pub fn text(bytes: &[u8]) -> Result<String> {
    GBK.decode_without_bom_handling_and_without_replacement(bytes)
        .map(|s| s.into_owned())
        .ok_or("Invalid original text encoding".into())
}
pub fn frame(bytes: &[u8], footer: &[u8; 8]) -> Result<Option<usize>> {
    if bytes.len() < 4 {
        return Ok(None);
    }
    let length = usize::from(word(bytes, 0)?);
    if !(4..=1024).contains(&length) {
        return Err("Invalid bounded game packet size".into());
    }
    if bytes.len() < length + 8 {
        return Ok(None);
    }
    if &bytes[length..length + 8] != footer {
        return Err("Game packet footer mismatch".into());
    }
    Ok(Some(length + 8))
}
pub fn sized(bytes: &[u8], kind: u16, min: usize) -> Result<()> {
    if bytes.len() < min
        || bytes.len() > 1024
        || usize::from(word(bytes, 0)?) != bytes.len()
        || word(bytes, 2)? != kind
    {
        return Err("Unexpected packet type/size".into());
    }
    Ok(())
}
fn field<'a>(bytes: &mut &'a [u8], max: usize) -> Result<&'a [u8]> {
    let count = dword(bytes, 0)? as usize;
    if count == 0 || count > max {
        return Err("Invalid exchange field size".into());
    }
    let value = bytes.get(4..4 + count).ok_or("Truncated exchange field")?;
    *bytes = &bytes[4 + count..];
    Ok(value)
}
pub struct Greeting {
    pub prime: String,
    pub public: String,
    pub server_iv: [u8; 8],
    pub client_iv: [u8; 8],
}
fn hex_text(bytes: &[u8]) -> Result<String> {
    if !bytes.iter().all(u8::is_ascii_hexdigit) {
        return Err("Invalid DH hex field".into());
    }
    Ok(std::str::from_utf8(bytes)?.to_ascii_uppercase())
}
pub fn greeting(plain: &[u8]) -> Result<Greeting> {
    if plain.len() < 15 || plain.len() > 1035 || dword(plain, 11)? as usize + 11 != plain.len() {
        return Err("Invalid server exchange envelope".into());
    }
    let mut rest = &plain[15..];
    let explicit = field(&mut rest, 256)?.len() % 2 == 0;
    let server_iv = field(&mut rest, 8)?
        .try_into()
        .map_err(|_| "Expected server IV")?;
    let client_iv = field(&mut rest, 8)?
        .try_into()
        .map_err(|_| "Expected client IV")?;
    let prime = if explicit {
        hex_text(field(&mut rest, 128)?)?
    } else {
        EMBEDDED_P.into()
    };
    let generator = if explicit {
        hex_text(field(&mut rest, 8)?)?
    } else {
        "05".into()
    };
    let public = hex_text(field(&mut rest, 128)?)?;
    if rest != b"TQServer"
        || ![NATIVE_P, EMBEDDED_P].contains(&prime.as_str())
        || generator.trim_start_matches('0') != "5"
    {
        return Err("Unsupported native DH parameter profile or marker".into());
    }
    Ok(Greeting {
        prime,
        public,
        server_iv,
        client_iv,
    })
}
pub fn reply(prefix: [u8; 7], junk: &[u8], public: &[u8]) -> Result<Vec<u8>> {
    if junk.is_empty()
        || junk.len() > 256
        || public.is_empty()
        || public.len() > 128
        || !public.iter().all(u8::is_ascii_hexdigit)
    {
        return Err("Invalid client exchange fields".into());
    }
    let mut bytes = prefix.to_vec();
    bytes.extend_from_slice(&[0; 4]);
    for value in [junk, public] {
        bytes.extend_from_slice(&(value.len() as u32).to_le_bytes());
        bytes.extend_from_slice(value);
    }
    bytes.extend_from_slice(b"TQClient");
    let declared = (bytes.len() - 7) as u32;
    bytes[7..11].copy_from_slice(&declared.to_le_bytes());
    Ok(bytes)
}
#[derive(Clone, Debug)]
pub struct UserInfo {
    pub identity: u32,
    pub name: String,
    pub mate: String,
    pub lookface: u32,
    pub level: u8,
    pub profession: u8,
    pub hair: u16,
    pub health: u16,
    pub raw: Vec<u8>,
}

/// Supplied native server's 40-byte payload plus the four-byte wire header.
/// Keep the complete packet: unknown fields are not inferred from other patches.
#[derive(Clone, Debug)]
pub struct ItemInfo {
    pub identity: u32,
    pub kind: u32,
    pub mode: u8,
    pub slot: u8,
    pub color: u16,
    pub raw: [u8; 44],
}
impl ItemInfo {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        sized(bytes, 1008, 44)?;
        Ok(Self {
            identity: dword(bytes, 4)?,
            kind: dword(bytes, 8)?,
            mode: bytes[16],
            slot: bytes[18],
            color: word(bytes, 40)?,
            raw: bytes
                .try_into()
                .map_err(|_| "Unexpected native item-info size")?,
        })
    }
}

#[derive(Clone, Debug)]
pub struct World {
    pub character: UserInfo,
    pub location: WorldLocation,
    pub items: Vec<ItemInfo>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NpcInfo {
    pub identity: u32,
    pub x: u16,
    pub y: u16,
    pub lookface: u16,
    pub kind: u16,
    pub sort: u16,
    pub name: Option<String>,
    pub raw: Vec<u8>,
}
impl NpcInfo {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        sized(bytes, 2030, 20)?;
        let name = match bytes[19] {
            0 if bytes.len() == 20 => None,
            1 if bytes.len() >= 21 && bytes.len() == 21 + usize::from(bytes[20]) => {
                let raw = &bytes[21..];
                if raw.contains(&0) {
                    return Err("Embedded NUL in NPC name".into());
                }
                Some(text(raw)?)
            }
            _ => return Err("Invalid native NPC name layout".into()),
        };
        let identity = dword(bytes, 4)?;
        if identity == 0 {
            return Err("Invalid NPC identity".into());
        }
        Ok(Self {
            identity,
            x: word(bytes, 8)?,
            y: word(bytes, 10)?,
            lookface: word(bytes, 12)?,
            kind: word(bytes, 14)?,
            sort: word(bytes, 16)?,
            name,
            raw: bytes.to_vec(),
        })
    }
}

/// Native 24-byte MsgAction. Its meaning depends on the subtype and direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Action {
    pub timestamp: u32,
    pub identity: u32,
    pub data: u32,
    pub x: u16,
    pub y: u16,
    pub facing: u16,
    pub subtype: u16,
}
impl Action {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        sized(bytes, 1010, 24)?;
        if bytes.len() != 24 {
            return Err("Unexpected native action size".into());
        }
        Ok(Self {
            timestamp: dword(bytes, 4)?,
            identity: dword(bytes, 8)?,
            data: dword(bytes, 12)?,
            x: word(bytes, 16)?,
            y: word(bytes, 18)?,
            facing: word(bytes, 20)?,
            subtype: word(bytes, 22)?,
        })
    }
    pub fn encode(self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(24);
        for value in [24_u16, 1010] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        for value in [self.timestamp, self.identity, self.data] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        for value in [self.x, self.y, self.facing, self.subtype] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        bytes
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldLocation {
    pub map: u32,
    pub x: u16,
    pub y: u16,
    pub facing: u16,
}
pub fn user_info(bytes: &[u8]) -> Result<UserInfo> {
    sized(bytes, 1006, 74)?;
    if bytes.len() > 104 || bytes[71] != 2 {
        return Err("Invalid user-info string layout".into());
    }
    let mut offset = 72;
    let mut names = Vec::new();
    for _ in 0..2 {
        let count = usize::from(*bytes.get(offset).ok_or("Missing name length")?);
        offset += 1;
        let value = bytes
            .get(offset..offset + count)
            .ok_or("Truncated user name")?;
        if count > 15 || value.contains(&0) {
            return Err("Invalid original name bound".into());
        }
        names.push(text(value)?);
        offset += count;
    }
    if offset != bytes.len() {
        return Err("Trailing user-info bytes".into());
    }
    Ok(UserInfo {
        identity: dword(bytes, 4)?,
        name: names.remove(0),
        mate: names.remove(0),
        lookface: dword(bytes, 8)?,
        level: bytes[66],
        profession: bytes[67],
        hair: word(bytes, 12)?,
        health: word(bytes, 60)?,
        raw: bytes.to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_wire_never_silently_replaces_future_unicode_input() {
        for text in ["مرحبا", "👋🏽", "👨‍👩‍👧‍👦", "🇪🇬"] {
            assert!(legacy(text).is_err());
            assert!(crate::dialog::answer(1, text, 127).is_err());
        }
        let bytes = legacy("中文").unwrap();
        assert_eq!(self::text(&bytes).unwrap(), "中文");
        assert_eq!(legacy("admin").unwrap(), b"admin");
    }
    fn unhex(text: &str) -> Vec<u8> {
        text.as_bytes()
            .chunks_exact(2)
            .map(|b| u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16).unwrap())
            .collect()
    }
    #[test]
    fn native_npc_strings_begin_at_19_and_require_exact_bounds() {
        let mut raw = vec![0; 25];
        raw[..2].copy_from_slice(&25_u16.to_le_bytes());
        raw[2..4].copy_from_slice(&2030_u16.to_le_bytes());
        raw[4..8].copy_from_slice(&968_u32.to_le_bytes());
        raw[8..10].copy_from_slice(&437_u16.to_le_bytes());
        raw[10..12].copy_from_slice(&444_u16.to_le_bytes());
        raw[12..14].copy_from_slice(&76_u16.to_le_bytes());
        raw[18] = 0xab; // Unknown byte is not a string count.
        raw[19] = 1;
        raw[20] = 4;
        raw[21..].copy_from_slice(b"Shop");
        let npc = NpcInfo::decode(&raw).unwrap();
        assert_eq!(
            (npc.identity, npc.x, npc.y, npc.lookface),
            (968, 437, 444, 76)
        );
        assert_eq!(npc.name.as_deref(), Some("Shop"));
        assert_eq!(npc.raw, raw);
        for end in 0..raw.len() {
            assert!(NpcInfo::decode(&raw[..end]).is_err());
        }
        raw[19] = 2;
        assert!(NpcInfo::decode(&raw).is_err());
        raw[19] = 1;
        raw[20] = 3;
        assert!(NpcInfo::decode(&raw).is_err());
        raw[20] = 4;
        raw[21] = 0;
        assert!(NpcInfo::decode(&raw).is_err());
    }
    #[test]
    fn native_greetings_and_user_info_match_independent_fixtures() {
        let fixture: serde_json::Value =
            serde_json::from_str(include_str!("../../../tools/protocol/vectors.json")).unwrap();
        for vector in fixture["vectors"].as_array().unwrap() {
            let plain = unhex(
                vector["directions"][0]["bootstrapPlainHex"]
                    .as_str()
                    .unwrap(),
            );
            let hello = greeting(&plain).unwrap();
            assert_eq!(hello.prime, vector["primeHex"]);
            assert_eq!(hello.public, vector["serverPublicHex"]);
            for end in 0..plain.len() {
                assert!(greeting(&plain[..end]).is_err());
            }
            let info = unhex(vector["directions"][0]["packetsHex"][0].as_str().unwrap());
            let info = user_info(&info).unwrap();
            assert_eq!(info.name, "Hero");
            assert_eq!(info.identity, 0x12345678);
            assert_eq!(info.level, 130);
        }
    }
    #[test]
    fn fragmented_frames_require_directional_footer_and_correct_size() {
        let bytes = b"\x06\x00\xed\x03hiTQServer";
        for end in 0..bytes.len() {
            assert!(frame(&bytes[..end], b"TQServer").unwrap().is_none());
        }
        assert_eq!(frame(bytes, b"TQServer").unwrap(), Some(bytes.len()));
        assert!(frame(bytes, b"TQClient").is_err());
        assert!(frame(b"\x01\0\0\0", b"TQServer").is_err());
    }
    #[test]
    fn native_item_payload_keeps_full_identity_slot_dye_and_unknown_bytes() {
        let mut bytes = [0xab; 44];
        bytes[..2].copy_from_slice(&44_u16.to_le_bytes());
        bytes[2..4].copy_from_slice(&1008_u16.to_le_bytes());
        bytes[4..8].copy_from_slice(&0xfedcba98_u32.to_le_bytes());
        bytes[8..12].copy_from_slice(&480339_u32.to_le_bytes());
        bytes[16] = 1;
        bytes[18] = 4;
        bytes[40..42].copy_from_slice(&3_u16.to_le_bytes());
        let item = ItemInfo::decode(&bytes).unwrap();
        assert_eq!(
            (item.identity, item.kind, item.mode, item.slot, item.color),
            (0xfedcba98, 480339, 1, 4, 3)
        );
        assert_eq!(item.raw, bytes);
        for end in 0..bytes.len() {
            assert!(ItemInfo::decode(&bytes[..end]).is_err());
        }
        let mut extended = bytes.to_vec();
        extended.extend_from_slice(&[0; 8]);
        extended[..2].copy_from_slice(&52_u16.to_le_bytes());
        assert!(ItemInfo::decode(&extended).is_err());
        bytes[2..4].copy_from_slice(&1009_u16.to_le_bytes());
        assert!(ItemInfo::decode(&bytes).is_err());
    }
}
