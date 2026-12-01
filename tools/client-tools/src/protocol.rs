//! Offline protocol evidence checks. No sockets or changes to the game client.
use crate::Result;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{ffi::OsString, fs, io::Read, path::Path};

const CLIENT: &str = "97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89";
const SERVER: &str = "38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351";
const PRIME: &str = "E7A69EBDF105F2A6BBDEAD7E798F76A209AD73FB466431E2E7352ED262F8C558F10BEFEA977DE9E21DCEE9B04D245F300ECCBBA03E72630556D011023F9E857F";
fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn bounded(path: &Path, limit: u64) -> Result<Vec<u8>> {
    if fs::metadata(path)?.len() > limit {
        return Err("Protocol input exceeds bound".into());
    }
    let bytes = fs::read(path)?;
    if bytes.len() as u64 > limit {
        return Err("Protocol input changed beyond bound".into());
    }
    Ok(bytes)
}
#[derive(Clone)]
struct Blowfish {
    words: [u32; 1042],
}
impl Blowfish {
    fn f(&self, x: u32) -> u32 {
        let b = x.to_be_bytes();
        (self.words[18 + b[0] as usize].wrapping_add(self.words[274 + b[1] as usize])
            ^ self.words[530 + b[2] as usize])
            .wrapping_add(self.words[786 + b[3] as usize])
    }
    fn block(&self, block: [u8; 8]) -> [u8; 8] {
        let mut left = u32::from_be_bytes(block[..4].try_into().unwrap());
        let mut right = u32::from_be_bytes(block[4..].try_into().unwrap());
        for i in 0..16 {
            left ^= self.words[i];
            right ^= self.f(left);
            std::mem::swap(&mut left, &mut right);
        }
        std::mem::swap(&mut left, &mut right);
        right ^= self.words[16];
        left ^= self.words[17];
        let mut result = [0; 8];
        result[..4].copy_from_slice(&left.to_be_bytes());
        result[4..].copy_from_slice(&right.to_be_bytes());
        result
    }
    fn keyed(mut self, key: &[u8]) -> Result<Self> {
        // Native BF_set_key caps at 0x48, including the 64-byte DH path.
        if key.is_empty() || key.len() > 72 {
            return Err("Invalid Blowfish key length".into());
        }
        for i in 0..18 {
            let mut word = 0;
            for j in 0..4 {
                word = (word << 8) | u32::from(key[(i * 4 + j) % key.len()]);
            }
            self.words[i] ^= word;
        }
        let mut block = [0; 8];
        for i in (0..1042).step_by(2) {
            block = self.block(block);
            self.words[i] = u32::from_be_bytes(block[..4].try_into()?);
            self.words[i + 1] = u32::from_be_bytes(block[4..].try_into()?);
        }
        Ok(self)
    }
}
struct Cfb {
    cipher: Blowfish,
    iv: [u8; 8],
    index: usize,
}
#[cfg(test)]
impl Cfb {
    fn encrypt(&mut self, bytes: &mut [u8]) {
        for byte in bytes {
            if self.index == 0 {
                self.iv = self.cipher.block(self.iv);
            }
            *byte ^= self.iv[self.index];
            self.iv[self.index] = *byte;
            self.index = (self.index + 1) & 7;
        }
    }
}

// Plaintext shape verified at native receive 0x493bf5. Ciphering precedes this
// parser, and its eight footer bytes must also advance the direction's cipher.
#[derive(Debug, PartialEq)]
struct Frame<'a> {
    kind: u16,
    body: &'a [u8],
    consumed: usize,
}
fn frame<'a>(bytes: &'a [u8], footer: &[u8; 8]) -> Result<Option<Frame<'a>>> {
    if bytes.len() < 4 {
        return Ok(None);
    }
    let length = u16::from_le_bytes(bytes[..2].try_into()?) as usize;
    if !(4..=1024).contains(&length) {
        return Err("Invalid native packet size".into());
    }
    if bytes.len() < length + 8 {
        return Ok(None);
    }
    if &bytes[length..length + 8] != footer {
        return Err("Native packet footer mismatch".into());
    }
    Ok(Some(Frame {
        kind: u16::from_le_bytes(bytes[2..4].try_into()?),
        body: &bytes[4..length],
        consumed: length + 8,
    }))
}
impl Cfb {
    fn decrypt(&mut self, bytes: &mut [u8]) {
        for byte in bytes {
            if self.index == 0 {
                self.iv = self.cipher.block(self.iv);
            }
            let encrypted = *byte;
            *byte ^= self.iv[self.index];
            self.iv[self.index] = encrypted;
            self.index = (self.index + 1) & 7;
        }
    }
}
fn seed(root: &Path) -> Result<Blowfish> {
    let bytes = bounded(&root.join("assets/5065/Conquer.exe"), 64 * 1024 * 1024)?;
    if sha(&bytes) != CLIENT {
        return Err("Original 5065 client identity mismatch".into());
    }
    if bytes.get(0x135a34..0x135a44) != Some(crate::lab_account::PASSWORD_KEY.as_slice())
        || crate::lab_account::rc5_encrypt([0; 16], [0; 16])[..8]
            != [0x21, 0xa5, 0xdb, 0xee, 0x15, 0x4b, 0x8f, 0x6d]
    {
        return Err("Native password key or RC5 known-answer mismatch".into());
    }
    let table = bytes
        .get(0x136bc0..0x136bc0 + 1042 * 4)
        .ok_or("Missing native initial table")?;
    let mut words = [0; 1042];
    for (word, chunk) in words.iter_mut().zip(table.chunks_exact(4)) {
        *word = u32::from_le_bytes(chunk.try_into()?);
    }
    let initial = Blowfish { words };
    if initial.clone().keyed(&[0; 8])?.block([0; 8])
        != [0x4e, 0xf9, 0x97, 0x45, 0x61, 0x98, 0xdd, 0x78]
    {
        return Err("Blowfish known-answer check failed".into());
    }
    Ok(initial)
}
fn take<'a>(bytes: &mut &'a [u8], count: usize) -> Result<&'a [u8]> {
    if count > bytes.len() {
        return Err("Truncated bounded protocol field".into());
    }
    let (value, rest) = bytes.split_at(count);
    *bytes = rest;
    Ok(value)
}
fn field<'a>(bytes: &mut &'a [u8], max: usize) -> Result<&'a [u8]> {
    let length = u32::from_le_bytes(take(bytes, 4)?.try_into()?) as usize;
    if length == 0 || length > max {
        return Err("Invalid protocol field length".into());
    }
    take(bytes, length)
}
fn hello(cipher: &Blowfish, wire: &[u8]) -> Result<Value> {
    if wire.len() < 15 {
        return Err("Incomplete initial server greeting".into());
    }
    let mut stream = Cfb {
        cipher: cipher.clone().keyed(b"DR654dt34trg4UI6")?,
        iv: [0; 8],
        index: 0,
    };
    let mut prefix = wire[..15].to_vec();
    stream.decrypt(&mut prefix);
    let declared = u32::from_le_bytes(prefix[11..15].try_into()?) as usize;
    if !(12..=1024).contains(&declared) {
        return Err("Invalid native greeting size".into());
    }
    let total = declared.checked_add(11).ok_or("Greeting size overflow")?;
    if wire.len() < total {
        return Err("Truncated complete greeting".into());
    }
    let mut plain = wire[..total].to_vec();
    let mut whole = Cfb {
        cipher: cipher.clone().keyed(b"DR654dt34trg4UI6")?,
        iv: [0; 8],
        index: 0,
    };
    whole.decrypt(&mut plain);
    let mut remaining = &plain[15..];
    let junk = field(&mut remaining, 256)?;
    let first_iv = field(&mut remaining, 8)?;
    let second_iv = field(&mut remaining, 8)?;
    if first_iv.len() != 8 || second_iv.len() != 8 {
        return Err("Expected two eight-byte IV fields".into());
    }
    // Server 0x4953e5 and client 0x4e34ce agree on junk-length parity.
    let explicit_parameters = junk.len() % 2 == 0;
    let p = if explicit_parameters {
        field(&mut remaining, 128)?
    } else {
        PRIME.as_bytes()
    };
    let g = if explicit_parameters {
        field(&mut remaining, 8)?
    } else {
        b"05"
    };
    let public = field(&mut remaining, 128)?;
    if p.is_empty()
        || !p.iter().all(u8::is_ascii_hexdigit)
        || g.is_empty()
        || !g.iter().all(u8::is_ascii_hexdigit)
        || public.is_empty()
        || !public.iter().all(u8::is_ascii_hexdigit)
        || remaining != b"TQServer"
    {
        return Err("Native greeting field/marker mismatch".into());
    }
    // Verify feedback continuity at every possible TCP split of this real input.
    for split in 0..=total {
        let mut fragment = wire[..total].to_vec();
        let mut c = Cfb {
            cipher: cipher.clone().keyed(b"DR654dt34trg4UI6")?,
            iv: [0; 8],
            index: 0,
        };
        c.decrypt(&mut fragment[..split]);
        c.decrypt(&mut fragment[split..]);
        if fragment != plain {
            return Err("CFB split continuity mismatch".into());
        }
    }
    Ok(
        json!({"verified":true,"bytes":total,"declaredLength":declared,"junkBytes":junk.len(),"explicitDhParameters":explicit_parameters,"ivFieldsInWireOrder":[hex(first_iv),hex(second_iv)],"prime":String::from_utf8_lossy(p),"generator":String::from_utf8_lossy(g),"publicKey":String::from_utf8_lossy(public),"ciphertextSha256":sha(&wire[..total]),"plaintextSha256":sha(&plain),"allTcpSplitsVerified":true,"ivDirection":"first=server-to-client, second=client-to-server; paired native static wrappers","postExchangeVerified":false}),
    )
}
fn client_reply(cipher: &Blowfish, wire: &[u8]) -> Result<Value> {
    if wire.len() < 11 {
        return Err("No complete client exchange reply observed".into());
    }
    let keyed = cipher.clone().keyed(b"DR654dt34trg4UI6")?;
    let mut c = Cfb {
        cipher: keyed.clone(),
        iv: [0; 8],
        index: 0,
    };
    let mut prefix = wire[..11].to_vec();
    c.decrypt(&mut prefix);
    let length = u32::from_le_bytes(prefix[7..11].try_into()?) as usize;
    if !(12..=1024).contains(&length) || wire.len() < length + 7 {
        return Err("Invalid/truncated client exchange reply".into());
    }
    let mut plain = wire[..length + 7].to_vec();
    let mut c = Cfb {
        cipher: keyed,
        iv: [0; 8],
        index: 0,
    };
    c.decrypt(&mut plain);
    let mut remaining = &plain[11..];
    let junk = field(&mut remaining, 256)?;
    let public = field(&mut remaining, 128)?;
    if !public.iter().all(u8::is_ascii_hexdigit) || remaining != b"TQClient" {
        return Err("Client exchange field/marker mismatch".into());
    }
    Ok(
        json!({"verified":true,"bytes":length+7,"junkBytes":junk.len(),"publicKey":String::from_utf8_lossy(public),"plaintextSha256":sha(&plain),"ciphertextSha256":sha(&wire[..length+7]),"postExchangeVerified":false}),
    )
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
type Session = (u32, Vec<u8>, Vec<u8>);
fn journal(bytes: &[u8]) -> Result<Vec<Session>> {
    let mut input = bytes;
    if take(&mut input, 8)? != b"COWIRE01" {
        return Err("Invalid capture journal version".into());
    }
    let mut sessions: Vec<Session> = Vec::new();
    let mut active = None;
    while !input.is_empty() {
        let h = take(&mut input, 16)?;
        let direction = u32::from_le_bytes(h[..4].try_into()?);
        let socket = u32::from_le_bytes(h[8..12].try_into()?);
        let count = u32::from_le_bytes(h[12..16].try_into()?) as usize;
        let payload = take(&mut input, count)?;
        match direction {
            3 if count == 0 => {
                if active.is_some() {
                    return Err("Overlapping game sockets require review".into());
                }
                sessions.push((socket, Vec::new(), Vec::new()));
                active = Some(sessions.len() - 1);
            }
            1 | 2 => {
                let index = active.ok_or("Game data without connect record")?;
                if sessions[index].0 != socket {
                    return Err("Socket identity changed".into());
                }
                if direction == 1 {
                    sessions[index].1.extend_from_slice(payload);
                } else {
                    sessions[index].2.extend_from_slice(payload);
                }
            }
            4 if count == 0 => {
                let index = active.ok_or("Close without connection")?;
                if sessions[index].0 != socket {
                    return Err("Close socket mismatch".into());
                }
                active = None;
            }
            _ => return Err("Invalid journal event".into()),
        }
    }
    Ok(sessions)
}
pub fn run(args: &[OsString]) -> Result<()> {
    if args.len() != 3 {
        return Err("verify-protocol <repo> <wire.bin-or-capture.zip> <new-private-output>".into());
    }
    let root = Path::new(&args[0]).canonicalize()?;
    let input = Path::new(&args[1]).canonicalize()?;
    if !input.starts_with(&root) {
        return Err("Use repository-local protocol inputs".into());
    }
    let output = Path::new(&args[2]);
    if output.exists()
        || !output
            .parent()
            .ok_or("Output parent missing")?
            .canonicalize()?
            .starts_with(root.join("private-validation").canonicalize()?)
    {
        return Err("Use a new private-validation output directory".into());
    }
    let initial = seed(&root)?;
    let bytes = bounded(&input, 4 * 1024 * 1024)?;
    let (wire, provenance) = if input.extension().is_some_and(|x| x == "zip") {
        let receipt: Value =
            serde_json::from_slice(&bounded(&input.with_extension("receipt.json"), 4096)?)?;
        if receipt["authenticated"] != true
            || receipt["peer"] != "10.50.65.2"
            || receipt["sha256"] != sha(&bytes)
        {
            return Err("Capture transfer receipt mismatch".into());
        }
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&bytes))?;
        if archive.len() != 3 {
            return Err("Expected wire/trace/manifest only".into());
        }
        let mut entries = std::collections::BTreeMap::new();
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i)?;
            let name = entry.name()?.into_owned();
            if !["wire.bin", "trace.log", "manifest.json"].contains(&name.as_str())
                || entry.size() > 2097160
                || entries.contains_key(&name)
            {
                return Err("Unexpected capture archive entry".into());
            }
            let mut data = Vec::new();
            entry.by_ref().take(2097161).read_to_end(&mut data)?;
            if data.len() > 2097160 {
                return Err("Capture entry exceeds bound".into());
            }
            entries.insert(name, data);
        }
        let manifest: Value = serde_json::from_slice(&entries["manifest.json"])?;
        if manifest["clientSha256"] != CLIENT
            || manifest["serverSha256"] != SERVER
            || manifest["accountTrafficCaptured"] != false
            || manifest["wireSha256"] != sha(&entries["wire.bin"])
            || manifest["traceSha256"] != sha(&entries["trace.log"])
            || !String::from_utf8_lossy(&entries["trace.log"])
                .contains("wire_dropped=0 account_bytes_excluded=true")
        {
            return Err("Capture provenance mismatch or dropped journal records".into());
        }
        (entries.remove("wire.bin").unwrap(), manifest)
    } else {
        (
            bytes,
            json!({"source":"unattested raw input; complete-session provenance unavailable"}),
        )
    };
    let sessions = if wire.starts_with(b"COWIRE01") {
        journal(&wire)?
    } else {
        vec![(0, Vec::new(), wire.clone())]
    };
    let mut results = Vec::new();
    for (socket, client, server) in &sessions {
        let greeting = match hello(&initial, server) {
            Ok(value) => value,
            Err(error) => json!({"verified":false,"error":error.to_string()}),
        };
        let reply = match client_reply(&initial, client) {
            Ok(value) => value,
            Err(error) => json!({"verified":false,"error":error.to_string()}),
        };
        results.push(json!({"socket":socket,"clientBytes":client.len(),"serverBytes":server.len(),"greeting":greeting,"clientReply":reply,"clientStreamSha256":sha(client),"serverStreamSha256":sha(server)}));
    }
    let bootstrap_verified = results
        .iter()
        .any(|result| result["greeting"]["verified"] == true);
    fs::create_dir(output)?;
    fs::write(
        output.join("report.json"),
        serde_json::to_vec_pretty(
            &json!({"schema":1,"sourceSha256":sha(&wire),"provenance":provenance,"blowfishKnownAnswerPassed":true,"sessions":results,"bootstrapVerified":bootstrap_verified,"fullProtocolVerified":false}),
        )?,
    )?;
    fs::write(output.join("wire.bin"), wire)?;
    println!(
        "Offline protocol evidence saved: {} sessions; see report.json for verified fields and remaining gaps",
        sessions.len()
    );
    if !bootstrap_verified {
        return Err("No complete verified greeting; diagnostic evidence retained".into());
    }
    Ok(())
}
pub fn frames(args: &[OsString]) -> Result<()> {
    if args.len() != 4 {
        return Err(
            "verify-frames <repo> <client|server> <decrypted.bin> <new-private-report.json>".into(),
        );
    }
    let root = Path::new(&args[0]).canonicalize()?;
    let footer = match args[1].to_str() {
        Some("client") => b"TQClient",
        Some("server") => b"TQServer",
        _ => return Err("Specify the sending endpoint: client or server".into()),
    };
    let input = Path::new(&args[2]).canonicalize()?;
    if !input.starts_with(&root) {
        return Err("Use repository-local decrypted inputs".into());
    }
    let bytes = bounded(&input, 4 * 1024 * 1024)?;
    let output = Path::new(&args[3]);
    if output.exists()
        || !output
            .parent()
            .ok_or("Missing output parent")?
            .canonicalize()?
            .starts_with(root.join("private-validation").canonicalize()?)
    {
        return Err("Use a new private-validation report path".into());
    }
    if bytes.is_empty() {
        return Err("No decrypted packet data".into());
    }
    let mut offset = 0;
    let mut records = Vec::new();
    while offset < bytes.len() {
        let value = frame(&bytes[offset..], footer)?.ok_or("Incomplete decrypted frame")?;
        records.push(json!({"offset":offset,"kind":value.kind,"declaredLength":value.body.len()+4,"wireLength":value.consumed,"bodyHex":hex(value.body)}));
        offset += value.consumed;
    }
    let file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(output)?;
    serde_json::to_writer_pretty(
        file,
        &json!({"schema":1,"sourceSha256":sha(&bytes),"sender":args[1].to_str(),"plaintextOnly":true,"packets":records}),
    )?;
    println!("Verified {} complete decrypted frames", records.len());
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn malformed_lengths_and_events_are_rejected() {
        assert!(field(&mut &b"\xff\xff\xff\xff"[..], 128).is_err());
        assert!(journal(b"COWIRE01x").is_err());
        let mut bad = b"COWIRE01".to_vec();
        bad.extend_from_slice(&[1, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0]);
        assert!(journal(&bad).is_err());
        for length in 0..24 {
            assert!(journal(&bad[..length]).is_err() || length == 8);
        }
    }
    #[test]
    fn journal_keeps_direction_and_recycled_sockets_separate() {
        let mut bytes = b"COWIRE01".to_vec();
        for (kind, payload) in [
            (3, &b""[..]),
            (2, &b"abc"[..]),
            (1, &b"de"[..]),
            (4, &b""[..]),
            (3, &b""[..]),
            (2, &b"f"[..]),
        ] {
            for word in [kind, 0, 8, payload.len() as u32] {
                bytes.extend_from_slice(&word.to_le_bytes());
            }
            bytes.extend_from_slice(payload);
        }
        let sessions = journal(&bytes).unwrap();
        assert_eq!(sessions.len(), 2);
        assert_eq!(sessions[0].1, b"de");
        assert_eq!(sessions[0].2, b"abc");
        assert_eq!(sessions[1].2, b"f");
    }
    #[test]
    fn framing_handles_all_prefixes_coalescing_bounds_and_direction() {
        let packet = b"\x06\x00\xcd\xabhiTQClient";
        for end in 0..packet.len() {
            assert!(frame(&packet[..end], b"TQClient").unwrap().is_none());
        }
        let mut coalesced = packet.to_vec();
        coalesced.extend_from_slice(packet);
        let first = frame(&coalesced, b"TQClient").unwrap().unwrap();
        assert_eq!(first.kind, 0xabcd);
        assert_eq!(first.body, b"hi");
        assert_eq!(first.consumed, packet.len());
        assert_eq!(
            frame(&coalesced[first.consumed..], b"TQClient")
                .unwrap()
                .unwrap(),
            first
        );
        assert!(frame(packet, b"TQServer").is_err());
        for length in [0u16, 3, 1025, u16::MAX] {
            let mut bytes = packet.to_vec();
            bytes[..2].copy_from_slice(&length.to_le_bytes());
            assert!(frame(&bytes, b"TQClient").is_err());
        }
    }
    fn synthetic_greeting(explicit: bool) -> Vec<u8> {
        let mut bytes = vec![0; 15];
        let mut append = |value: &[u8]| {
            bytes.extend_from_slice(&(value.len() as u32).to_le_bytes());
            bytes.extend_from_slice(value);
        };
        append(if explicit {
            b"123456789012"
        } else {
            b"12345678901"
        });
        append(b"12345678");
        append(b"abcdefgh");
        if explicit {
            append(b"ABCD");
            append(b"05");
        }
        append(b"012345");
        bytes.extend_from_slice(b"TQServer");
        let length = (bytes.len() - 11) as u32;
        bytes[11..15].copy_from_slice(&length.to_le_bytes());
        bytes
    }
    #[test]
    fn both_native_dh_modes_and_truncated_greetings() {
        // Synthetic table checks protocol shape; the real original table/KAT is
        // checked by verify-protocol, independently of these parser regressions.
        let initial = Blowfish { words: [0; 1042] };
        for explicit in [false, true] {
            let plain = synthetic_greeting(explicit);
            let mut wire = plain.clone();
            let mut cipher = Cfb {
                cipher: initial.clone().keyed(b"DR654dt34trg4UI6").unwrap(),
                iv: [0; 8],
                index: 0,
            };
            cipher.encrypt(&mut wire);
            let result = hello(&initial, &wire).unwrap();
            assert_eq!(result["explicitDhParameters"], explicit);
            assert_eq!(result["plaintextSha256"], sha(&plain));
            for end in 0..wire.len() {
                assert!(hello(&initial, &wire[..end]).is_err());
            }
        }
        assert!(initial.clone().keyed(&[0; 64]).is_ok());
        assert!(initial.clone().keyed(&[0; 73]).is_err());
    }
    #[test]
    fn client_reply_uses_separate_seven_byte_prefix_and_cipher() {
        let initial = Blowfish { words: [0; 1042] };
        let mut plain = vec![0; 11];
        for value in [&b"1234567890"[..], &b"1234ABCD"[..]] {
            plain.extend_from_slice(&(value.len() as u32).to_le_bytes());
            plain.extend_from_slice(value);
        }
        plain.extend_from_slice(b"TQClient");
        let length = (plain.len() - 7) as u32;
        plain[7..11].copy_from_slice(&length.to_le_bytes());
        let mut wire = plain.clone();
        let mut cipher = Cfb {
            cipher: initial.clone().keyed(b"DR654dt34trg4UI6").unwrap(),
            iv: [0; 8],
            index: 0,
        };
        cipher.encrypt(&mut wire);
        assert_eq!(
            client_reply(&initial, &wire).unwrap()["plaintextSha256"],
            sha(&plain)
        );
        assert!(client_reply(&initial, &wire[..wire.len() - 1]).is_err());
    }
}
