//! Offline field catalog, recovered from the fingerprinted original constructors.
//! This decodes one plaintext packet, excluding its encrypted-transport footer.
use crate::Result;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{ffi::OsString, fs, io::Read, path::Path};

fn word(bytes: &[u8], offset: usize) -> Result<u16> {
    Ok(u16::from_le_bytes(
        bytes
            .get(offset..offset + 2)
            .ok_or("Truncated packet word")?
            .try_into()?,
    ))
}
fn dword(bytes: &[u8], offset: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(
        bytes
            .get(offset..offset + 4)
            .ok_or("Truncated packet dword")?
            .try_into()?,
    ))
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn text(bytes: &[u8], offset: usize) -> Result<&[u8]> {
    let field = bytes
        .get(offset..offset + 16)
        .ok_or("Truncated fixed text field")?;
    let end = field
        .iter()
        .position(|b| *b == 0)
        .ok_or("Unterminated native 16-byte text field")?;
    Ok(&field[..end])
}

pub(crate) fn decode(profile: &str, bytes: &[u8]) -> Result<Value> {
    if profile == "user-info" {
        return user_info(bytes);
    }
    let (kind, length) = match profile {
        "account-ack" | "admission" => (1052, 28),
        "creation" => (1001, 60),
        "walk" => (1005, 12),
        "action" => (1010, 24),
        _ => {
            return Err(
                "Specify account-ack, admission, creation, user-info, walk or action context"
                    .into(),
            );
        }
    };
    if bytes.len() != length || usize::from(word(bytes, 0)?) != length || word(bytes, 2)? != kind {
        return Err("Packet length/type does not match the selected native context; omit the transport footer".into());
    }
    Ok(match profile {
        "account-ack" => {
            json!({"identity":dword(bytes,4)?,"resourceValue":dword(bytes,8)?,"textHex":hex(text(bytes,12)?)})
        }
        "admission" => {
            json!({"identity":dword(bytes,4)?,"token":dword(bytes,8)?,"protocolVersion":word(bytes,12)?,"languageHex":hex(&bytes[14..16]),"clientBytesHex":hex(&bytes[16..22]),"unassignedWord":word(bytes,22)?,"resourceValue":dword(bytes,24)?})
        }
        "creation" => {
            // Preserve native GBK/byte fields without assuming UTF-8. Do not put
            // the third creation string (credential-related) in the report.
            let a = text(bytes, 4)?;
            let b = text(bytes, 20)?;
            let c = text(bytes, 36)?;
            json!({"accountFieldHex":hex(a),"characterNameHex":hex(b),"credentialFieldBytes":c.len(),"credentialFieldRedacted":true,"appearance":word(bytes,52)?,"profession":word(bytes,54)?,"identity":dword(bytes,56)?})
        }
        "walk" => {
            json!({"identity":dword(bytes,4)?,"directionByte":bytes[8],"direction":bytes[8]%8,"modeByte":bytes[9],"unassignedWord":word(bytes,10)?})
        }
        "action" => {
            json!({"timestamp":dword(bytes,4)?,"identity":dword(bytes,8)?,"data":dword(bytes,12)?,"dataLow":word(bytes,12)?,"dataHigh":word(bytes,14)?,"x":word(bytes,16)?,"y":word(bytes,18)?,"direction":word(bytes,20)?,"action":word(bytes,22)?})
        }
        _ => unreachable!(),
    })
}

fn user_info(bytes: &[u8]) -> Result<Value> {
    // Native server constructor 0x453705, client constructor 0x4e9dbf and
    // receive handler 0x4e9e9e. Server field offsets start after the wire header.
    if !(74..=104).contains(&bytes.len())
        || usize::from(word(bytes, 0)?) != bytes.len()
        || word(bytes, 2)? != 1006
        || bytes[71] != 2
    {
        return Err("Invalid native user-info header or two-string layout".into());
    }
    let mut offset = 72;
    let mut strings = Vec::new();
    for _ in 0..2 {
        let count = usize::from(*bytes.get(offset).ok_or("Missing user-info string length")?);
        offset += 1;
        let value = bytes
            .get(offset..offset + count)
            .ok_or("Truncated user-info string")?;
        // Native GetString uses a 16-byte destination and requires length < 16.
        if count >= 16 || value.contains(&0) {
            return Err("User-info string exceeds native name bounds".into());
        }
        strings.push(hex(value));
        offset += count;
    }
    if offset != bytes.len() {
        return Err("Trailing data after user-info strings; omit the transport footer".into());
    }
    Ok(json!({
        "identity":dword(bytes,4)?,"lookface":dword(bytes,8)?,"hair":word(bytes,12)?,
        "money":dword(bytes,14)?,"conquerPoints":dword(bytes,18)?,
        "experience":u64::from_le_bytes(bytes[22..30].try_into()?),
        "unassigned30To49Hex":hex(&bytes[30..50]),
        "strength":word(bytes,50)?,"agility":word(bytes,52)?,"vitality":word(bytes,54)?,"spirit":word(bytes,56)?,
        "freeAttributes":word(bytes,58)?,"health":word(bytes,60)?,"mana":word(bytes,62)?,
        "pkPoints":i16::from_le_bytes(bytes[64..66].try_into()?),"level":bytes[66],"profession":bytes[67],
        "unassignedByte68":bytes[68],"rebirth":bytes[69],"showName":bytes[70],
        "nameHex":strings[0],"spouseHex":strings[1]
    }))
}

pub fn run(args: &[OsString]) -> Result<()> {
    if args.len() != 4 {
        return Err("inspect-packet <repo> <account-ack|admission|creation|user-info|walk|action> <plaintext.bin> <new-private-report.json>".into());
    }
    let root = Path::new(&args[0]).canonicalize()?;
    let profile = args[1].to_str().ok_or("Invalid packet context")?;
    let input = Path::new(&args[2]).canonicalize()?;
    let output = Path::new(&args[3]);
    if !input.starts_with(&root)
        || output.exists()
        || !output
            .parent()
            .ok_or("Missing report parent")?
            .canonicalize()?
            .starts_with(root.join("private-validation").canonicalize()?)
    {
        return Err("Use repository-local input and a new private-validation report path".into());
    }
    let mut bytes = Vec::new();
    fs::File::open(&input)?.take(1025).read_to_end(&mut bytes)?;
    if bytes.len() > 1024 {
        return Err("Plaintext packet exceeds research bound".into());
    }
    let fields = decode(profile, &bytes)?;
    let report = json!({"schema":1,"profile":profile,"sourceSha256":format!("{:x}",Sha256::digest(&bytes)),"declaredLength":bytes.len(),"packetType":word(&bytes,2)?,"plaintextOnly":true,"fullSessionVerified":false,"provenance":"unattested plaintext input; native static field layout only","fields":fields});
    let file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)?;
    serde_json::to_writer_pretty(file, &report)?;
    println!("Decoded one {profile} packet; private report saved; full session remains unverified");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Independently written byte literals: do not encode using the decoder's offsets.
    const ADMISSION: [u8; 28] = [
        28, 0, 28, 4, 0x78, 0x56, 0x34, 0x12, 0xef, 0xcd, 0xab, 0x90, 123, 0, b'E', b'N', 1, 2, 3,
        4, 5, 6, 0xaa, 0xbb, 0x44, 0x33, 0x22, 0x11,
    ];
    const WALK: [u8; 12] = [12, 0, 237, 3, 0x78, 0x56, 0x34, 0x12, 7, 1, 0xaa, 0xbb];
    const ACTION: [u8; 24] = [
        24, 0, 242, 3, 0xef, 0xcd, 0xab, 0x90, 0x78, 0x56, 0x34, 0x12, 0x44, 0x33, 0x22, 0x11,
        0xae, 1, 0x7c, 1, 6, 0, 137, 0,
    ];
    const USER_INFO: [u8; 82] = [
        82, 0, 238, 3, 0x78, 0x56, 0x34, 0x12, 0xeb, 3, 0, 0, 0x8e, 3, 0xef, 0xcd, 0xab, 0x89,
        0x40, 0x4b, 0x4c, 0, 0x88, 0x77, 0x66, 0x55, 0x44, 0x33, 0x22, 0x11, 0xa0, 0xa1, 0xa2,
        0xa3, 0xa4, 0xa5, 0xa6, 0xa7, 0xa8, 0xa9, 0xaa, 0xab, 0xac, 0xad, 0xae, 0xaf, 0xb0, 0xb1,
        0xb2, 0xb3, 189, 0, 75, 0, 110, 0, 0, 0, 23, 0, 0x34, 0x12, 0xcd, 0xab, 0x85, 0xff, 130,
        15, 0x7e, 0, 1, 2, 4, b'H', b'e', b'r', b'o', 4, b'M', b'a', b't', b'e',
    ];

    #[test]
    fn user_info_keeps_wide_values_signed_pk_raw_fields_and_names() {
        let fields = decode("user-info", &USER_INFO).unwrap();
        assert_eq!(fields["identity"], 0x12345678);
        assert_eq!(fields["lookface"], 1003);
        assert_eq!(fields["hair"], 910);
        assert_eq!(fields["money"], 0x89abcdef_u32);
        assert_eq!(fields["conquerPoints"], 5_000_000);
        assert_eq!(fields["experience"], 0x1122334455667788_u64);
        assert_eq!(fields["strength"], 189);
        assert_eq!(fields["agility"], 75);
        assert_eq!(fields["vitality"], 110);
        assert_eq!(fields["freeAttributes"], 23);
        assert_eq!(fields["health"], 0x1234);
        assert_eq!(fields["mana"], 0xabcd);
        assert_eq!(fields["pkPoints"], -123);
        assert_eq!(fields["level"], 130);
        assert_eq!(fields["profession"], 15);
        assert_eq!(fields["unassignedByte68"], 0x7e);
        assert_eq!(
            fields["unassigned30To49Hex"],
            "a0a1a2a3a4a5a6a7a8a9aaabacadaeafb0b1b2b3"
        );
        assert_eq!(fields["nameHex"], "4865726f");
        let mut legacy = USER_INFO;
        legacy[73] = 0xff;
        assert_eq!(decode("user-info", &legacy).unwrap()["nameHex"], "ff65726f");
    }

    #[test]
    fn user_info_rejects_every_prefix_bad_strings_footer_and_extra_bytes() {
        for end in 0..USER_INFO.len() {
            assert!(decode("user-info", &USER_INFO[..end]).is_err());
            if end >= 2 {
                let mut shortened = USER_INFO[..end].to_vec();
                shortened[..2].copy_from_slice(&(end as u16).to_le_bytes());
                assert!(decode("user-info", &shortened).is_err());
            }
        }
        for (offset, value) in [(2, 0), (71, 3), (72, 255), (73, 0), (77, 16)] {
            let mut invalid = USER_INFO;
            invalid[offset] = value;
            assert!(decode("user-info", &invalid).is_err());
        }
        let mut footer = USER_INFO.to_vec();
        footer.extend_from_slice(b"TQServer");
        assert!(decode("user-info", &footer).is_err());
        let length = footer.len() as u16;
        footer[..2].copy_from_slice(&length.to_le_bytes());
        assert!(decode("user-info", &footer).is_err());
        let mut empty_names = USER_INFO[..71].to_vec();
        empty_names.extend_from_slice(&[2, 0, 0]);
        empty_names[..2].copy_from_slice(&74_u16.to_le_bytes());
        assert_eq!(decode("user-info", &empty_names).unwrap()["spouseHex"], "");
    }

    #[test]
    fn admission_and_account_ack_require_distinct_contexts() {
        let value = decode("admission", &ADMISSION).unwrap();
        assert_eq!(value["identity"], 0x12345678u32);
        assert_eq!(value["token"], 0x90abcdefu32);
        assert_eq!(value["protocolVersion"], 123);
        assert_eq!(value["languageHex"], "454e");
        assert_eq!(value["clientBytesHex"], "010203040506");
        assert_eq!(value["unassignedWord"], 0xbbaa);
        assert_eq!(value["resourceValue"], 0x11223344);
        let ack = b"\x1c\0\x1c\x04\x78\x56\x34\x12\x44\x33\x22\x11res.dat\0\0\0\0\0\0\0\0\0";
        assert_eq!(
            decode("account-ack", ack).unwrap()["textHex"],
            "7265732e646174"
        );
        // Same size and type cannot establish which 1052 layout is in use.
        assert_ne!(decode("admission", ack).unwrap()["protocolVersion"], 123);
        assert!(decode("automatic", ack).is_err());
    }

    #[test]
    fn movement_layouts_keep_raw_flags_and_full_width_fields() {
        let walk = decode("walk", &WALK).unwrap();
        assert_eq!(walk["identity"], 0x12345678u32);
        assert_eq!(walk["directionByte"], 7);
        let mut noisy = WALK;
        noisy[8] = 0xf7;
        assert_eq!(decode("walk", &noisy).unwrap()["direction"], 7);
        assert_eq!(walk["modeByte"], 1);
        assert_eq!(walk["unassignedWord"], 0xbbaa);
        let action = decode("action", &ACTION).unwrap();
        assert_eq!(action["timestamp"], 0x90abcdefu32);
        assert_eq!(action["identity"], 0x12345678u32);
        assert_eq!(action["data"], 0x11223344);
        assert_eq!(action["dataLow"], 0x3344);
        assert_eq!(action["dataHigh"], 0x1122);
        assert_eq!(
            (action["x"].as_u64(), action["y"].as_u64()),
            (Some(430), Some(380))
        );
        assert_eq!(action["direction"], 6);
        assert_eq!(action["action"], 137);
    }

    #[test]
    fn all_prefixes_wrong_headers_and_transport_footers_are_rejected() {
        for (profile, packet) in [
            ("admission", &ADMISSION[..]),
            ("walk", &WALK[..]),
            ("action", &ACTION[..]),
        ] {
            for length in 0..packet.len() {
                assert!(decode(profile, &packet[..length]).is_err());
            }
            for index in 0..4 {
                let mut bad = packet.to_vec();
                bad[index] ^= 0x80;
                assert!(decode(profile, &bad).is_err());
            }
            let mut extra = packet.to_vec();
            extra.extend_from_slice(b"TQClient");
            assert!(decode(profile, &extra).is_err());
        }
    }

    #[test]
    fn creation_preserves_legacy_bytes_and_redacts_third_string() {
        let mut packet = [0u8; 60];
        packet[..4].copy_from_slice(&[60, 0, 233, 3]);
        packet[4..7].copy_from_slice(&[0xd4, 0xc2, 0]);
        packet[20..24].copy_from_slice(b"New\0");
        packet[36..43].copy_from_slice(b"secret\0");
        packet[52..60].copy_from_slice(&[0xec, 3, 10, 0, 0x78, 0x56, 0x34, 0x12]);
        let value = decode("creation", &packet).unwrap();
        assert_eq!(value["accountFieldHex"], "d4c2");
        assert_eq!(value["appearance"], 1004);
        assert_eq!(value["profession"], 10);
        assert_eq!(value["identity"], 0x12345678u32);
        assert_eq!(value["credentialFieldBytes"], 6);
        assert!(!value.to_string().contains("secret"));
        for offset in [4, 20, 36] {
            let mut bad = packet;
            bad[offset..offset + 16].fill(b'x');
            assert!(decode("creation", &bad).is_err());
        }
        for length in 0..60 {
            assert!(decode("creation", &packet[..length]).is_err());
        }
    }
}
