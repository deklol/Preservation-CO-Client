//! Independent synthetic OpenSSL comparisons, never a captured session claim.
use super::*;
use num_bigint::BigUint;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Fixture {
    schema: u32,
    synthetic_only: bool,
    full_session_verified: bool,
    oracle: String,
    client_sha256: String,
    native_dh_pem_sha256: String,
    vectors: Vec<Vector>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Vector {
    name: String,
    explicit_parameters: bool,
    prime_hex: String,
    generator_hex: String,
    // These are published synthetic exponents, not saved native session keys.
    server_private_hex: String,
    client_private_hex: String,
    server_public_hex: String,
    client_public_hex: String,
    minimal_secret_hex: String,
    native_key_hex: String,
    dh_size: usize,
    directions: Vec<Direction>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Direction {
    sender: String,
    iv_hex: String,
    bootstrap_plain_hex: String,
    bootstrap_wire_hex: String,
    packet_profiles: Vec<String>,
    packets_hex: Vec<String>,
    gameplay_wire_hex: String,
}

fn unhex(text: &str) -> Result<Vec<u8>> {
    if text.len() > 32 * 1024 || !text.len().is_multiple_of(2) {
        return Err("Invalid/bounded vector hex length".into());
    }
    text.as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let high = (pair[0] as char).to_digit(16).ok_or("Invalid vector hex")?;
            let low = (pair[1] as char).to_digit(16).ok_or("Invalid vector hex")?;
            Ok((high * 16 + low) as u8)
        })
        .collect()
}

fn native_key(minimal: &[u8], size: usize) -> Result<Vec<u8>> {
    if !(1..=72).contains(&size) || minimal.is_empty() || minimal.len() > size || minimal[0] == 0 {
        return Err("Invalid minimal DH integer/native key width".into());
    }
    let mut key = vec![0; size];
    key[..minimal.len()].copy_from_slice(minimal);
    Ok(key)
}

fn stream(initial: &Blowfish, key: &[u8], iv: [u8; 8]) -> Result<Cfb> {
    Ok(Cfb {
        cipher: initial.clone().keyed(key)?,
        iv,
        index: 0,
    })
}

fn derive_secret(vector: &Vector) -> Result<Vec<u8>> {
    // Public deterministic research exponents only; not production DH.
    let number = |text: &str| -> Result<BigUint> {
        let bytes = unhex(text)?;
        if bytes.is_empty() || bytes.len() > 64 {
            return Err("DH integer outside native fixture bounds".into());
        }
        Ok(BigUint::from_bytes_be(&bytes))
    };
    let p = number(&vector.prime_hex)?;
    let g = number(&vector.generator_hex)?;
    let a = number(&vector.server_private_hex)?;
    let b = number(&vector.client_private_hex)?;
    let server = number(&vector.server_public_hex)?;
    let client = number(&vector.client_public_hex)?;
    let one = BigUint::from(1_u8);
    if p.bits() != 512 || g != BigUint::from(5_u8) {
        return Err("Unexpected native DH fixture group".into());
    }
    let upper = &p - &one;
    if a < one
        || b < one
        || a >= upper
        || b >= upper
        || server <= one
        || client <= one
        || server >= upper
        || client >= upper
    {
        return Err("DH fixture exponent/public value out of range".into());
    }
    if g.modpow(&a, &p) != server || g.modpow(&b, &p) != client {
        return Err("Rust DH public keys differ from independent Python arithmetic".into());
    }
    let secret = server.modpow(&b, &p);
    if secret != client.modpow(&a, &p) || secret.to_bytes_be() != unhex(&vector.minimal_secret_hex)?
    {
        return Err("Rust DH shared secret differs from independent oracle".into());
    }
    Ok(secret.to_bytes_be())
}

// An offline directional replay: buffer the exchange envelope without consuming
// future gameplay bytes using the bootstrap state. This does not model the
// cross-direction requirement to flush the client reply before normal sends.
struct Replay {
    pending: Vec<u8>,
    gameplay: Option<Cfb>,
    plain: Vec<u8>,
    packets: Vec<Vec<u8>>,
    exchanged: bool,
    max_pending: usize,
}
impl Replay {
    fn new() -> Self {
        Self {
            pending: Vec::new(),
            gameplay: None,
            plain: Vec::new(),
            packets: Vec::new(),
            exchanged: false,
            max_pending: 0,
        }
    }
    fn feed(
        &mut self,
        initial: &Blowfish,
        key: &[u8],
        direction: &Direction,
        input: &[u8],
    ) -> Result<()> {
        if self.pending.len() + input.len() > 32 * 1024 {
            return Err("Replay input exceeds fixture bound".into());
        }
        self.pending.extend_from_slice(input);
        self.max_pending = self.max_pending.max(self.pending.len());
        let server = direction.sender == "server";
        if !self.exchanged {
            let (header, prefix) = if server { (15, 11) } else { (11, 7) };
            if self.pending.len() < header {
                return Ok(());
            }
            let mut first = self.pending[..header].to_vec();
            stream(initial, b"DR654dt34trg4UI6", [0; 8])?.decrypt(&mut first);
            let declared = u32::from_le_bytes(first[prefix..header].try_into()?) as usize;
            if !(12..=1024).contains(&declared) {
                return Err("Invalid replay exchange length".into());
            }
            let total = declared + prefix;
            if self.pending.len() < total {
                return Ok(());
            }
            let result = if server {
                hello_with_splits(initial, &self.pending[..total], false)?
            } else {
                client_reply(initial, &self.pending[..total])?
            };
            if result["plaintextSha256"] != sha(&unhex(&direction.bootstrap_plain_hex)?) {
                return Err("Replay bootstrap plaintext mismatch".into());
            }
            self.pending.drain(..total);
            let iv: [u8; 8] = unhex(&direction.iv_hex)?
                .try_into()
                .map_err(|_| "Expected eight-byte IV")?;
            self.gameplay = Some(stream(initial, key, iv)?);
            self.exchanged = true;
        }
        if let Some(cipher) = &mut self.gameplay {
            cipher.decrypt(&mut self.pending);
            self.plain.append(&mut self.pending);
        }
        let footer = if server { b"TQServer" } else { b"TQClient" };
        while let Some(packet) = frame(&self.plain, footer)? {
            let consumed = packet.consumed;
            self.packets.push(self.plain[..consumed - 8].to_vec());
            self.plain.drain(..consumed);
        }
        Ok(())
    }
    fn finish(&self, expected: &[Vec<u8>]) -> Result<()> {
        if !self.exchanged
            || !self.pending.is_empty()
            || !self.plain.is_empty()
            || self.packets != expected
        {
            return Err("Truncated, incorrect or incomplete directional replay".into());
        }
        Ok(())
    }
}

fn verify_direction(initial: &Blowfish, key: &[u8], direction: &Direction) -> Result<Value> {
    let footer = match direction.sender.as_str() {
        "client" => b"TQClient",
        "server" => b"TQServer",
        _ => return Err("Invalid vector sender".into()),
    };
    let iv: [u8; 8] = unhex(&direction.iv_hex)?
        .try_into()
        .map_err(|_| "Expected eight-byte IV")?;
    let packets = direction
        .packets_hex
        .iter()
        .map(|p| unhex(p))
        .collect::<Result<Vec<_>>>()?;
    let profiles = if direction.sender == "server" {
        ["user-info", "walk", "action"]
    } else {
        ["admission", "walk", "action"]
    };
    if packets.len() != 3 || direction.packet_profiles != profiles {
        return Err("Expected three independent packets".into());
    }
    let mut plain = Vec::new();
    for (packet, profile) in packets.iter().zip(&direction.packet_profiles) {
        crate::protocol_packets::decode(profile, packet)?;
        if profile == "user-info" {
            sandbox_net::packet::user_info(packet)?;
        }
        let mut envelope = packet.clone();
        envelope.extend_from_slice(footer);
        let value = frame(&envelope, footer)?.ok_or("Incomplete fixture packet")?;
        if sandbox_net::packet::frame(&envelope, footer)? != Some(value.consumed) {
            return Err("Runtime/research frame parsers disagree".into());
        }
        if value.consumed != envelope.len() {
            return Err("Unexpected trailing packet data".into());
        }
        plain.extend_from_slice(&envelope);
    }
    let expected = unhex(&direction.gameplay_wire_hex)?;
    let mut encrypted = plain.clone();
    stream(initial, key, iv)?.encrypt(&mut encrypted);
    if encrypted != expected {
        return Err("Rust encryption differs from independent OpenSSL".into());
    }
    let mut bootstrap = unhex(&direction.bootstrap_plain_hex)?;
    stream(initial, b"DR654dt34trg4UI6", [0; 8])?.encrypt(&mut bootstrap);
    if bootstrap != unhex(&direction.bootstrap_wire_hex)? {
        return Err("Bootstrap differs from independent OpenSSL".into());
    }
    let exchange_bytes = bootstrap.len();
    let mut wire = bootstrap;
    wire.extend_from_slice(&expected);
    // Every two-part TCP split includes splits inside the exchange size, IVs,
    // key, header, payload and footers, plus coalesced exchange/gameplay data.
    for split in 0..=wire.len() {
        let mut replay = Replay::new();
        replay.feed(initial, key, direction, &wire[..split])?;
        replay.feed(initial, key, direction, &wire[split..])?;
        replay.finish(&packets)?;
    }
    let mut bytewise = Replay::new();
    for byte in &wire {
        bytewise.feed(initial, key, direction, std::slice::from_ref(byte))?;
    }
    bytewise.finish(&packets)?;
    // These incorrect state choices must disagree with the independent bytes.
    let mut wrong_iv = expected.clone();
    stream(initial, key, [0; 8])?.decrypt(&mut wrong_iv);
    if wrong_iv == plain {
        return Err("Fixture fails to discriminate IV direction/state".into());
    }
    let mut reset_each_packet = Vec::new();
    let mut omitted_footer = Vec::new();
    let mut continuous = stream(initial, key, iv)?;
    for packet in &packets {
        let mut envelope = packet.clone();
        envelope.extend_from_slice(footer);
        stream(initial, key, iv)?.encrypt(&mut envelope);
        reset_each_packet.extend_from_slice(&envelope);
        let mut packet_only = packet.clone();
        continuous.encrypt(&mut packet_only);
        omitted_footer.extend_from_slice(&packet_only);
        omitted_footer.extend_from_slice(footer);
    }
    if reset_each_packet == expected || omitted_footer == expected {
        return Err("Fixture cannot detect lost footer/packet continuity".into());
    }
    for cut in [exchange_bytes - 1, wire.len() - 1] {
        let mut replay = Replay::new();
        replay.feed(initial, key, direction, &wire[..cut])?;
        if replay.finish(&packets).is_ok() {
            return Err("Truncated replay was accepted".into());
        }
    }
    Ok(
        json!({"sender":direction.sender,"packets":packets.len(),"packetProfiles":direction.packet_profiles,"exchangeBytes":exchange_bytes,"gameplayBytes":expected.len(),"twoPartSplits":wire.len()+1,"bytewiseReplayVerified":true,"continuousFootersVerified":true,"incorrectStateVariantsRejected":true}),
    )
}

pub fn run(args: &[OsString]) -> Result<()> {
    if args.len() != 3 {
        return Err(
            "verify-protocol-vectors <repo> <public-fixture.json> <new-private-report.json>".into(),
        );
    }
    let root = Path::new(&args[0]).canonicalize()?;
    let input = Path::new(&args[1]).canonicalize()?;
    let output = Path::new(&args[2]);
    if !input.starts_with(&root)
        || output.exists()
        || !output
            .parent()
            .ok_or("Missing output parent")?
            .canonicalize()?
            .starts_with(root.join("private-validation").canonicalize()?)
    {
        return Err("Use a repository fixture and a new private-validation report".into());
    }
    let bytes = bounded(&input, 1024 * 1024)?;
    let fixture: Fixture = serde_json::from_slice(&bytes)?;
    if fixture.schema != 1
        || !fixture.synthetic_only
        || fixture.full_session_verified
        || fixture.client_sha256 != CLIENT
        || fixture.vectors.len() != 4
        || fixture.oracle != "Python modular pow + OpenSSL BF_set_key/BF_cfb64_encrypt"
    {
        return Err("Unexpected synthetic fixture contract".into());
    }
    let pem = bounded(
        &root.join("references/conquer/TQServer/GameServer/dh.pem"),
        4096,
    )?;
    if sha(&pem) != fixture.native_dh_pem_sha256 {
        return Err("Native DH parameter fingerprint mismatch".into());
    }
    let initial = seed(&root)?;
    let mut results = Vec::new();
    let mut coverage = std::collections::BTreeSet::new();
    for vector in &fixture.vectors {
        let minimal = derive_secret(vector)?;
        let key = native_key(&minimal, vector.dh_size)?;
        if vector.dh_size != 64
            || key != unhex(&vector.native_key_hex)?
            || ![1, 64].contains(&minimal.len())
            || vector.directions.len() != 2
        {
            return Err("Invalid native short/full secret fixture".into());
        }
        if !coverage.insert((vector.explicit_parameters, minimal.len())) {
            return Err("Duplicate DH coverage case".into());
        }
        for number in [
            &vector.prime_hex,
            &vector.generator_hex,
            &vector.server_private_hex,
            &vector.client_private_hex,
            &vector.server_public_hex,
            &vector.client_public_hex,
        ] {
            if unhex(number)?.is_empty() {
                return Err("Empty synthetic DH integer".into());
            }
        }
        if minimal.len() < 64 {
            let mut left_padded = vec![0; 64 - minimal.len()];
            left_padded.extend_from_slice(&minimal);
            let direction = &vector.directions[0];
            let iv: [u8; 8] = unhex(&direction.iv_hex)?
                .try_into()
                .map_err(|_| "Invalid IV")?;
            let mut wrong = unhex(&direction.gameplay_wire_hex)?;
            stream(&initial, &left_padded, iv)?.decrypt(&mut wrong);
            if frame(&wrong, b"TQServer").is_ok_and(|f| f.is_some()) {
                return Err("Short vector failed to reject conventional left padding".into());
            }
        }
        if vector.directions[0].sender != "server"
            || vector.directions[1].sender != "client"
            || vector.directions[0].iv_hex == vector.directions[1].iv_hex
        {
            return Err("Missing distinct direction states".into());
        }
        let hello_wire = unhex(&vector.directions[0].bootstrap_wire_hex)?;
        let hello_fields = hello(&initial, &hello_wire)?;
        if hello_fields["explicitDhParameters"] != vector.explicit_parameters
            || hello_fields["prime"] != vector.prime_hex
            || hello_fields["generator"] != vector.generator_hex
            || hello_fields["publicKey"] != vector.server_public_hex
            || hello_fields["ivFieldsInWireOrder"][0] != vector.directions[0].iv_hex
            || hello_fields["ivFieldsInWireOrder"][1] != vector.directions[1].iv_hex
        {
            return Err("Synthetic DH/IV envelope fields disagree".into());
        }
        if client_reply(&initial, &unhex(&vector.directions[1].bootstrap_wire_hex)?)?["publicKey"]
            != vector.client_public_hex
        {
            return Err("Synthetic client public key mismatch".into());
        }
        let directions = vector
            .directions
            .iter()
            .map(|d| verify_direction(&initial, &key, d))
            .collect::<Result<Vec<_>>>()?;
        results.push(json!({"name":vector.name,"minimalSecretBytes":minimal.len(),"nativeKeyBytes":key.len(),"explicitParameters":vector.explicit_parameters,"directions":directions}));
    }
    let report = json!({"schema":1,"syntheticOnly":true,"syntheticVectorsVerified":true,"oracle":fixture.oracle,"fixtureSha256":sha(&bytes),"clientSha256":CLIENT,"nativeDhPemSha256":fixture.native_dh_pem_sha256,"dhArithmeticVerifiedByRust":true,"negotiatedLiveStreamVerified":false,"fullProtocolVerified":false,"vectors":results});
    let file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)?;
    serde_json::to_writer_pretty(file, &report)?;
    println!(
        "Verified four independent synthetic DH/key/CFB cases and both directional replays; live session remains unverified"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn minimal_dh_bytes_are_followed_by_zeros_not_left_padded() {
        let key = native_key(&[5], 64).unwrap();
        assert_eq!(key[0], 5);
        assert!(key[1..].iter().all(|b| *b == 0));
        assert!(native_key(&[], 64).is_err());
        assert!(native_key(&[0, 5], 64).is_err());
        assert!(native_key(&[5; 65], 64).is_err());
        assert!(native_key(&[5], 0).is_err());
        assert!(native_key(&[5], 73).is_err());
    }
    #[test]
    fn vector_hex_is_ascii_even_and_bounded() {
        assert_eq!(unhex("aB00ff").unwrap(), [171, 0, 255]);
        for text in ["f", "gg", "💀", "0é"] {
            assert!(unhex(text).is_err());
        }
        assert!(unhex(&"00".repeat(16385)).is_err());
    }
    #[test]
    fn rust_dh_matches_independent_public_full_and_short_secret_vectors() {
        let fixture: Fixture =
            serde_json::from_str(include_str!("../../protocol/vectors.json")).unwrap();
        for vector in fixture.vectors {
            let minimal = derive_secret(&vector).unwrap();
            assert_eq!(
                native_key(&minimal, vector.dh_size).unwrap(),
                unhex(&vector.native_key_hex).unwrap()
            );
        }
    }
    #[test]
    fn changed_dh_public_values_exponents_and_shared_secret_are_rejected() {
        for field in [
            "serverPublicHex",
            "clientPublicHex",
            "serverPrivateHex",
            "clientPrivateHex",
            "minimalSecretHex",
        ] {
            let mut fixture: Value =
                serde_json::from_str(include_str!("../../protocol/vectors.json")).unwrap();
            fixture["vectors"][0][field] = json!("00");
            let fixture: Fixture = serde_json::from_value(fixture).unwrap();
            assert!(derive_secret(&fixture.vectors[0]).is_err());
        }
    }
    #[test]
    fn published_fixture_has_only_public_synthetic_claims() {
        let fixture: Fixture =
            serde_json::from_str(include_str!("../../protocol/vectors.json")).unwrap();
        assert!(fixture.synthetic_only);
        assert!(!fixture.full_session_verified);
        assert_eq!(fixture.vectors.len(), 4);
        assert_eq!(
            fixture
                .vectors
                .iter()
                .filter(|v| v.minimal_secret_hex.len() == 2)
                .count(),
            2
        );
    }
}
