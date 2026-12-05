//! Synthetic loopback integration checks and an explicit private admin lab probe.
use crate::Result;
use num_bigint::BigUint;
use sandbox_net::{
    crypto::{self, AccountCipher, Blowfish, Cfb},
    packet,
    session::{Event, Login, Phase, Session},
};
use serde_json::{Value, json};
use std::{
    ffi::OsString,
    fs,
    io::{Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    path::Path,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

fn unhex(text: &str) -> Result<Vec<u8>> {
    if text.len() > 8192 || !text.len().is_multiple_of(2) {
        return Err("Invalid smoke hex".into());
    }
    text.as_bytes()
        .chunks_exact(2)
        .map(|b| Ok(u8::from_str_radix(std::str::from_utf8(b)?, 16)?))
        .collect()
}
fn accept(listener: TcpListener) -> Result<TcpStream> {
    listener.set_nonblocking(true)?;
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        match listener.accept() {
            Ok((stream, _)) => {
                // Winsock accept can inherit the listener's nonblocking mode.
                stream.set_nonblocking(false)?;
                stream.set_read_timeout(Some(Duration::from_secs(5)))?;
                stream.set_write_timeout(Some(Duration::from_secs(5)))?;
                return Ok(stream);
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < deadline => {
                thread::sleep(Duration::from_millis(5))
            }
            Err(e) => return Err(e.into()),
        }
    }
}
fn context(seed: &Blowfish, key: &[u8], iv: &[u8]) -> Result<Cfb> {
    Ok(Cfb {
        cipher: seed.clone().keyed(key)?,
        iv: iv.try_into()?,
        index: 0,
    })
}
fn client_packet(stream: &mut TcpStream, cipher: &mut Cfb) -> Result<Vec<u8>> {
    let mut header = [0; 4];
    stream.read_exact(&mut header)?;
    cipher.decrypt(&mut header);
    let length = usize::from(packet::word(&header, 0)?);
    if !(4..=1024).contains(&length) {
        return Err("Invalid client fixture frame size".into());
    }
    let mut bytes = vec![0; length + 8];
    bytes[..4].copy_from_slice(&header);
    stream.read_exact(&mut bytes[4..])?;
    cipher.decrypt(&mut bytes[4..]);
    packet::frame(&bytes, b"TQClient")?.ok_or("Incomplete client fixture frame")?;
    bytes.truncate(length);
    Ok(bytes)
}
fn reference(root: &Path) -> Result<Blowfish> {
    crypto::native_seed(&fs::read(root.join("assets/5065/Conquer.exe"))?)
}
fn gameplay_packet(stream: &mut TcpStream, rx: &mut Cfb, tx: &mut Cfb) -> Result<Vec<u8>> {
    for _ in 0..4 {
        let mut bytes = client_packet(stream, rx)?;
        if packet::word(&bytes, 2)? == 1009
            && sandbox_net::items::Action::decode(&bytes)?.kind == 27
        {
            bytes.extend_from_slice(b"TQServer");
            tx.encrypt(&mut bytes);
            stream.write_all(&bytes)?;
        } else {
            return Ok(bytes);
        }
    }
    Err("Excessive synthetic ping traffic".into())
}
pub fn map_cell(args: &[OsString]) -> Result<()> {
    if args.len() != 4 {
        return Err("map-cell <repo> <map-id> <x> <y>".into());
    }
    let root = Path::new(&args[0]).canonicalize()?;
    let number =
        |i: usize| -> Result<u32> { Ok(args[i].to_str().ok_or("Invalid cell argument")?.parse()?) };
    let id = number(1)?;
    let x = number(2)?;
    let y = number(3)?;
    let mut assets = crate::assets::Assets::open(&root.join("assets/5065"))?;
    let map = crate::map::Map::load(&mut assets, id)?;
    if x >= map.data.width || y >= map.data.height {
        return Err("Cell outside map".into());
    }
    println!(
        "{}",
        json!({"map":id,"x":x,"y":y,"walkable":map.walkable([i32::try_from(x)?,i32::try_from(y)?])})
    );
    Ok(())
}
fn fixture_account(
    listener: TcpListener,
    case: &'static str,
    ready: mpsc::SyncSender<()>,
) -> Result<()> {
    let mut stream = accept(listener)?;
    let mut incoming = [0; 52];
    stream.read_exact(&mut incoming)?;
    let mut rx = AccountCipher::new(false);
    rx.apply(&mut incoming);
    packet::sized(&incoming, 1051, 52)?;
    if incoming.len() != 52
        || packet::fixed(&incoming, 4)? != b"fixture"
        || packet::fixed(&incoming, 36)? != b"WireRealm"
    {
        return Err("Account fixture received incorrect fields".into());
    }
    let mut secret = [0; 16];
    secret[..6].copy_from_slice(b"vector");
    if incoming[20..36] != crypto::rc5_encrypt(crypto::PASSWORD_KEY, secret) {
        return Err("Account password field mismatch".into());
    }
    let _ = ready.try_send(());
    if case == "cancel" {
        if stream.read(&mut [0; 1])? != 0 {
            return Err("Cancelled account socket is still active".into());
        }
        return Ok(());
    }
    let mut redirect = vec![0; 32];
    redirect[..2].copy_from_slice(&32_u16.to_le_bytes());
    redirect[2..4].copy_from_slice(&1055_u16.to_le_bytes());
    let id: u32 = if case == "reject" { 0 } else { 0x12345678 };
    redirect[4..8].copy_from_slice(&id.to_le_bytes());
    redirect[8..12].copy_from_slice(&0x90abcdef_u32.to_le_bytes());
    redirect[12..21].copy_from_slice(b"127.0.0.1");
    // Native client ignores this trailing field. The explicit game override
    // supplies the synthetic listener instead, so this is deliberately wrong.
    redirect[28..32].copy_from_slice(&1_u32.to_le_bytes());
    if case == "success" {
        let mut clock = vec![0; 36];
        clock[0] = 36;
        clock[2..4].copy_from_slice(&1033_u16.to_le_bytes());
        for (offset, value) in [
            (8, 126_u32),
            (12, 11),
            (16, 338),
            (20, 5),
            (24, 3),
            (28, 45),
            (32, 59),
        ] {
            clock[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        }
        clock.extend_from_slice(&redirect);
        redirect = clock;
    }
    AccountCipher::new(false).apply(&mut redirect);
    if case == "partial-account" {
        stream.write_all(&redirect[..2])?;
        return Ok(());
    }
    for part in redirect.chunks(3) {
        stream.write_all(part)?;
    }
    if case != "reject" {
        let mut ack = [0; 28];
        stream.read_exact(&mut ack)?;
        rx.apply(&mut ack);
        packet::sized(&ack, 1052, 28)?;
        if packet::dword(&ack, 4)? != id || packet::fixed(&ack, 12)? != b"res.dat" {
            return Err("Account acknowledgement fields/counter mismatch".into());
        }
    }
    Ok(())
}
fn fixture_game(
    listener: TcpListener,
    seed: Blowfish,
    vector: Value,
    case: &'static str,
) -> Result<()> {
    let bad_footer = case == "bad-footer";
    let mut stream = accept(listener)?;
    let greeting = unhex(
        vector["directions"][0]["bootstrapWireHex"]
            .as_str()
            .ok_or("Missing oracle greeting")?,
    )?;
    for chunk in greeting.chunks(7) {
        stream.write_all(chunk)?;
    }
    let mut bootstrap = crypto::bootstrap(&seed)?;
    let mut head = [0; 11];
    stream.read_exact(&mut head)?;
    bootstrap.decrypt(&mut head);
    let length = packet::dword(&head, 7)? as usize;
    if !(12..=1024).contains(&length) {
        return Err("Invalid fixture client exchange length".into());
    }
    let mut reply = vec![0; length + 7];
    reply[..11].copy_from_slice(&head);
    stream.read_exact(&mut reply[11..])?;
    bootstrap.decrypt(&mut reply[11..]);
    let junk = packet::dword(&reply, 11)? as usize;
    let public_offset = 15 + junk;
    let public_size = packet::dword(&reply, public_offset)? as usize;
    let public = reply
        .get(public_offset + 4..public_offset + 4 + public_size)
        .ok_or("Invalid fixture public field")?;
    if reply.get(public_offset + 4 + public_size..) != Some(b"TQClient".as_slice()) {
        return Err("Fixture client reply marker mismatch".into());
    }
    let public = BigUint::parse_bytes(public, 16).ok_or("Invalid client DH value")?;
    let prime = BigUint::parse_bytes(vector["primeHex"].as_str().unwrap().as_bytes(), 16).unwrap();
    let private =
        BigUint::parse_bytes(vector["serverPrivateHex"].as_str().unwrap().as_bytes(), 16).unwrap();
    let secret = public.modpow(&private, &prime).to_bytes_be();
    let mut key = vec![0; 64];
    key[..secret.len()].copy_from_slice(&secret);
    let mut rx = context(
        &seed,
        &key,
        &unhex(vector["directions"][1]["ivHex"].as_str().unwrap())?,
    )?;
    let mut tx = context(
        &seed,
        &key,
        &unhex(vector["directions"][0]["ivHex"].as_str().unwrap())?,
    )?;
    key.fill(0);
    let mut admission = vec![0; 36];
    stream.read_exact(&mut admission)?;
    rx.decrypt(&mut admission);
    packet::frame(&admission, b"TQClient")?.ok_or("Incomplete admission")?;
    packet::sized(&admission[..28], 1052, 28)?;
    if packet::dword(&admission, 4)? != 0x12345678
        || packet::dword(&admission, 8)? != 0x90abcdef
        || packet::word(&admission, 12)? != 123
    {
        return Err("Negotiated admission fields mismatch".into());
    }
    if case == "creation" {
        let mut message = registration_reply("NEW_ROLE", 2101);
        message.extend_from_slice(b"TQServer");
        tx.encrypt(&mut message);
        stream.write_all(&message)?;
        for (name, reply) in [
            ("TakenName", "That name is already in use."),
            ("NewArcher", "ANSWER_OK"),
        ] {
            let request = client_packet(&mut stream, &mut rx)?;
            packet::sized(&request, 1001, 60)?;
            if request.len() != 60
                || packet::fixed(&request, 4)? != b"fixture"
                || packet::fixed(&request, 20)? != name.as_bytes()
                || packet::fixed(&request, 36)? != b"vector"
                || packet::word(&request, 52)? != 2002
                || packet::word(&request, 54)? != 40
                || packet::dword(&request, 56)? != 0x12345678
            {
                return Err("Incorrect native creation fields/credential transform".into());
            }
            let mut message = registration_reply(reply, 2100);
            message.extend_from_slice(b"TQServer");
            tx.encrypt(&mut message);
            for chunk in message.chunks(3) {
                stream.write_all(chunk)?;
            }
        }
        if stream.read(&mut [0; 1])? != 0 {
            return Err("Creation stream was not closed before fresh admission".into());
        }
        return Ok(());
    }
    let mut outgoing = unhex(vector["directions"][0]["packetsHex"][0].as_str().unwrap())?;
    if case == "creation-entry" {
        outgoing[8..12].copy_from_slice(&2002_u32.to_le_bytes());
        outgoing[66] = 1;
        outgoing[67] = 40;
        outgoing.truncate(72);
        outgoing[71] = 2;
        outgoing.push(9);
        outgoing.extend_from_slice(b"NewArcher");
        outgoing.push(0);
        let length = outgoing.len() as u16;
        outgoing[..2].copy_from_slice(&length.to_le_bytes());
    }
    outgoing.extend_from_slice(if bad_footer { b"BadFootr" } else { b"TQServer" });
    if !bad_footer && case != "creation" {
        let mut acknowledgement = registration_reply("ANSWER_OK", 2101);
        acknowledgement.extend_from_slice(b"TQServer");
        acknowledgement.extend_from_slice(&outgoing);
        outgoing = acknowledgement;
    }
    let mut walk = unhex(vector["directions"][0]["packetsHex"][1].as_str().unwrap())?;
    walk.extend_from_slice(b"TQServer");
    if !bad_footer {
        outgoing.extend_from_slice(&walk);
        // Other-player equipment cannot replace our initial inventory. An
        // update for the same item ID replaces its earlier add record.
        for (identity, kind, slot, mode) in [
            (90_u32, 500329_u32, 4, 4),
            (91, 420239, 4, 1),
            (91, 480339, 4, 3),
            (92, 420339, 5, 1),
        ] {
            let mut item = vec![0; 44];
            item[..2].copy_from_slice(&44_u16.to_le_bytes());
            item[2..4].copy_from_slice(&1008_u16.to_le_bytes());
            item[4..8].copy_from_slice(&identity.to_le_bytes());
            item[8..12].copy_from_slice(&kind.to_le_bytes());
            item[16] = mode;
            item[18] = slot;
            item[40..42].copy_from_slice(&3_u16.to_le_bytes());
            item.extend_from_slice(b"TQServer");
            outgoing.extend_from_slice(&item);
        }
    }
    if !bad_footer {
        for (identity, x) in [(968_u32, 437_u16), (968, 438), (969, 439)] {
            let mut npc = vec![0; 25];
            npc[..2].copy_from_slice(&25_u16.to_le_bytes());
            npc[2..4].copy_from_slice(&2030_u16.to_le_bytes());
            npc[4..8].copy_from_slice(&identity.to_le_bytes());
            npc[8..10].copy_from_slice(&x.to_le_bytes());
            npc[10..12].copy_from_slice(&378_u16.to_le_bytes());
            npc[12..14].copy_from_slice(&76_u16.to_le_bytes());
            npc[19] = 1;
            npc[20] = 4;
            npc[21..].copy_from_slice(b"Shop");
            npc.extend_from_slice(b"TQServer");
            outgoing.extend_from_slice(&npc);
        }
        let mut remove = packet::Action {
            timestamp: 0,
            identity: 969,
            data: 0,
            x: 0,
            y: 0,
            facing: 0,
            subtype: 132,
        }
        .encode();
        remove.extend_from_slice(b"TQServer");
        outgoing.extend_from_slice(&remove);
    }
    tx.encrypt(&mut outgoing);
    for chunk in outgoing.chunks(3) {
        stream.write_all(chunk)?;
    }
    if !bad_footer {
        for subtype in [74, 75, 76, 77, 78, 97, 130] {
            let mut incoming = [0; 32];
            stream.read_exact(&mut incoming)?;
            rx.decrypt(&mut incoming);
            packet::frame(&incoming, b"TQClient")?.ok_or("Incomplete entry action")?;
            let request = packet::Action::decode(&incoming[..24])?;
            if request.identity != 0x12345678
                || request.subtype != subtype
                || request.data != 0
                || request.x != 0
                || request.y != 0
                || request.facing != 0
            {
                return Err("Incorrect native entry action/continuous encryption state".into());
            }
            if subtype == 130 {
                break;
            }
            let mut reply = packet::Action {
                data: if subtype == 74 { 1002 } else { 0 },
                x: if subtype == 74 { 430 } else { 0 },
                y: if subtype == 74 { 378 } else { 0 },
                ..request
            }
            .encode();
            reply.extend_from_slice(b"TQServer");
            tx.encrypt(&mut reply);
            for chunk in reply.chunks(3) {
                stream.write_all(chunk)?;
            }
        }
    }
    if !bad_footer {
        let mut time = vec![0; 36];
        time[0] = 36;
        time[2..4].copy_from_slice(&1033_u16.to_le_bytes());
        for (offset, value) in [
            (8, 126_u32),
            (12, 11),
            (16, 338),
            (20, 5),
            (24, 3),
            (28, 45),
            (32, 59),
        ] {
            time[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        }
        if case != "success" {
            // Regression: account clock survives when the game sends none.
            time.extend_from_slice(b"TQServer");
            tx.encrypt(&mut time);
            for chunk in time.chunks(3) {
                stream.write_all(chunk)?;
            }
        }
        let walk = gameplay_packet(&mut stream, &mut rx, &mut tx)?;
        packet::sized(&walk, 1005, 12)?;
        if walk.len() != 12 || walk[8] != 6 || walk[9] != 0 {
            return Err("Wrong native walk direction/mode".into());
        }
        let mut correction = packet::Action {
            timestamp: 7,
            identity: 0x12345678,
            data: 0,
            x: 430,
            y: 378,
            facing: 3,
            subtype: 108,
        }
        .encode();
        correction.extend_from_slice(b"TQServer");
        tx.encrypt(&mut correction);
        stream.write_all(&correction[..2])?;
        thread::sleep(Duration::from_millis(25));
        stream.write_all(&correction[2..])?;
        let ack = packet::Action::decode(&gameplay_packet(&mut stream, &mut rx, &mut tx)?)?;
        if ack.subtype != 138
            || ack.data != 430 | (378 << 16)
            || ack.x != 0
            || ack.y != 0
            || ack.facing != 6
        {
            return Err("Wrong native correction acknowledgement".into());
        }
        let jump = gameplay_packet(&mut stream, &mut rx, &mut tx)?;
        let action = packet::Action::decode(&jump)?;
        if action.subtype != 133
            || action.data != 432 | (378 << 16)
            || action.x != 430
            || action.y != 378
        {
            return Err("Wrong native jump origin/destination".into());
        }
        let mut echo = jump;
        echo.extend_from_slice(b"TQServer");
        tx.encrypt(&mut echo);
        stream.write_all(&echo)?;
    }
    if !bad_footer {
        let mut arrivals = Vec::new();
        for direction in [6, 2, 6, 2] {
            let walk = gameplay_packet(&mut stream, &mut rx, &mut tx)?;
            packet::sized(&walk, 1005, 12)?;
            if walk[8] != direction || walk[9] != 1 {
                return Err("Steady walk fixture received the wrong direction/mode".into());
            }
            arrivals.push(Instant::now());
        }
        let gaps: Vec<_> = arrivals
            .windows(2)
            .map(|pair| pair[1].duration_since(pair[0]).as_millis())
            .collect();
        eprintln!("Steady walk wire intervals (200ms clips): {gaps:?} ms");
        if gaps.iter().any(|gap| *gap < 100 || *gap > 350) {
            return Err("Socket polling disrupted steady movement cadence".into());
        }
        let contact = gameplay_packet(&mut stream, &mut rx, &mut tx)?;
        if contact != sandbox_net::dialog::contact(968)? {
            return Err("Wrong native NPC contact packet".into());
        }
        let mut page = Vec::new();
        for (kind, link, text, id) in [
            (1, 255, "Hello~traveler", 0),
            (2, 7, "Continue", 0),
            (3, 7, "Name", 12),
            (100, 255, "", 0),
        ] {
            let mut bytes = sandbox_net::dialog::answer(link, text, 127)?;
            bytes[11] = kind;
            bytes[8..10].copy_from_slice(&u16::to_le_bytes(id));
            bytes.extend_from_slice(b"TQServer");
            page.extend(bytes);
        }
        tx.encrypt(&mut page);
        for chunk in page.chunks(3) {
            stream.write_all(chunk)?;
        }
        let walk = gameplay_packet(&mut stream, &mut rx, &mut tx)?;
        packet::sized(&walk, 1005, 12)?;
        if walk[8] != 6 {
            return Err("World movement was blocked by an open NPC page".into());
        }
        let answer =
            sandbox_net::dialog::Message::decode(&gameplay_packet(&mut stream, &mut rx, &mut tx)?)?;
        if answer.kind != 101 || answer.link != 7 || answer.strings != ["sample"] {
            return Err("Wrong native NPC input/choice reply".into());
        }
        let mut page = Vec::new();
        for (kind, text) in [(1, "Next page"), (100, "")] {
            let mut bytes = sandbox_net::dialog::answer(255, text, 127)?;
            bytes[11] = kind;
            bytes.extend_from_slice(b"TQServer");
            page.extend(bytes);
        }
        tx.encrypt(&mut page);
        stream.write_all(&page)?;
        if gameplay_packet(&mut stream, &mut rx, &mut tx)?
            != sandbox_net::dialog::answer(255, "", 0)?
        {
            return Err("Wrong NPC cancellation".into());
        }
        let portal = packet::Action::decode(&gameplay_packet(&mut stream, &mut rx, &mut tx)?)?;
        if portal.subtype != 85
            || portal.data != 433 | (378 << 16)
            || portal.x != 433
            || portal.y != 378
        {
            return Err("Portal must contain entrance and actor coordinates".into());
        }
        let mut transfer = packet::Action {
            timestamp: 8,
            identity: 0x12345678,
            data: 1006,
            x: 20,
            y: 21,
            facing: 6,
            subtype: 86,
        }
        .encode();
        transfer.extend_from_slice(b"TQServer");
        tx.encrypt(&mut transfer);
        for chunk in transfer.chunks(3) {
            stream.write_all(chunk)?;
        }
    }
    if stream.read(&mut [0; 1])? != 0 {
        return Err("Dropped session did not close the game socket".into());
    }
    Ok(())
}
fn registration_reply(text: &str, channel: u16) -> Vec<u8> {
    let mut bytes = vec![0; 25];
    bytes[2..4].copy_from_slice(&1004_u16.to_le_bytes());
    bytes[8..10].copy_from_slice(&channel.to_le_bytes());
    bytes[24] = 4;
    for text in ["SYSTEM", "ALLUSERS", "", text] {
        bytes.push(text.len() as u8);
        bytes.extend_from_slice(text.as_bytes());
    }
    bytes.extend_from_slice(&[0xa1, 0xb2, 0xc3]);
    let length = bytes.len() as u16;
    bytes[..2].copy_from_slice(&length.to_le_bytes());
    bytes
}
fn check_case(root: &Path, case: &'static str, vector: &Value) -> Result<Value> {
    let auth = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let game = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let auth_address = auth.local_addr()?;
    let game_address = game.local_addr()?;
    let (ready, accepted) = mpsc::sync_channel(1);
    let auth_thread = thread::spawn(move || {
        if case == "creation" {
            fixture_account(
                auth.try_clone().map_err(|e| e.to_string())?,
                case,
                ready.clone(),
            )
            .map_err(|e| e.to_string())?;
        }
        fixture_account(
            auth,
            if case == "creation" {
                "creation-entry"
            } else {
                case
            },
            ready,
        )
        .map_err(|e| e.to_string())
    });
    let mut unused_game = Some(game);
    let game_thread = if ["success", "bad-footer", "creation"].contains(&case) {
        let seed = reference(root)?;
        let vector = vector.clone();
        let listener = unused_game.take().unwrap();
        Some(thread::spawn(move || {
            if case == "creation" {
                fixture_game(
                    listener.try_clone().map_err(|e| e.to_string())?,
                    seed.clone(),
                    vector.clone(),
                    case,
                )
                .map_err(|e| e.to_string())?;
            }
            fixture_game(
                listener,
                seed,
                vector,
                if case == "creation" {
                    "creation-entry"
                } else {
                    case
                },
            )
            .map_err(|e| e.to_string())
        }))
    } else {
        None
    };
    let login = Login::new(
        auth_address,
        Some(game_address),
        "WireRealm",
        "fixture",
        "vector",
    )?;
    let session = Session::start(root.join("assets/5065/Conquer.exe"), login)?;
    let mut phases = Vec::new();
    let mut received = false;
    let mut world_received = false;
    let mut failed = false;
    let mut creation_rejected = false;
    let mut creation_accepted = false;
    if case == "cancel" {
        accepted.recv_timeout(Duration::from_secs(10))?;
    } else {
        let deadline = Instant::now() + Duration::from_secs(20);
        while Instant::now() < deadline {
            match session.events.recv_timeout(Duration::from_secs(1)) {
                Ok(Event::Phase(phase)) => phases.push(format!("{phase:?}")),
                Ok(Event::Character(character)) => {
                    if character.identity != 0x12345678
                        || character.name
                            != if case == "creation" {
                                "NewArcher"
                            } else {
                                "Hero"
                            }
                        || character.level != if case == "creation" { 1 } else { 130 }
                        || case == "creation"
                            && (character.lookface != 2002 || character.profession != 40)
                    {
                        return Err("Incorrect server character snapshot".into());
                    }
                    received = true;
                }
                Ok(Event::World(world)) => {
                    let location = world.location;
                    let npcs = session
                        .npcs(None)
                        .ok_or("Missing NPC visibility snapshot")?
                        .npcs;
                    if npcs.len() != 1
                        || npcs[0].identity != 968
                        || npcs[0].x != 438
                        || npcs[0].name.as_deref() != Some("Shop")
                    {
                        return Err(
                            "NPC spawn/update/despawn did not survive fragmented transport".into(),
                        );
                    }
                    if world.items.len() != 2
                        || world.items[0].identity != 91
                        || world.items[0].kind != 480339
                        || world.items[1].slot != 5
                    {
                        return Err("Initial inventory update/ownership isolation failed".into());
                    }
                    if !received || location.map != 1002 || location.x != 430 || location.y != 378 {
                        return Err("Incorrect synchronized world location".into());
                    }
                    world_received = true;
                    check_movement(&session)?;
                    let telemetry = session.telemetry();
                    let date = telemetry
                        .calendar(Instant::now())
                        .ok_or("Fragmented native server clock was not decoded")?;
                    if telemetry.ping_ms.is_none()
                        || (date.year, date.month, date.day, date.weekday) != (2026, 12, 5, 6)
                    {
                        return Err("Synthetic encrypted telemetry exchange failed".into());
                    }
                    break;
                }
                Ok(Event::Failed(_)) => {
                    failed = true;
                    break;
                }
                Ok(Event::CreationRequired) if case == "creation" => {
                    session.create_character("TakenName", 2002, 40)?
                }
                Ok(Event::CreationRejected(message)) if case == "creation" => {
                    if message != "That name is already in use." {
                        return Err("Wrong creation error".into());
                    }
                    creation_rejected = true;
                    session.create_character("NewArcher", 2002, 40)?;
                }
                Ok(Event::CreationAccepted) if case == "creation" => creation_accepted = true,
                Ok(
                    Event::CreationRequired | Event::CreationAccepted | Event::CreationRejected(_),
                ) => return Err("Existing-character fixture unexpectedly entered creation".into()),
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(_) => break,
            }
        }
    }
    let packets = session.received_packets();
    drop(session);
    auth_thread
        .join()
        .map_err(|_| "Account fixture panicked")??;
    if let Some(thread) = game_thread {
        thread.join().map_err(|_| "Game fixture panicked")??;
    }
    if let Some(listener) = unused_game {
        listener.set_nonblocking(true)?;
        if listener.accept().is_ok() {
            return Err("Game connection happened after failed/cancelled account login".into());
        }
    }
    if ["success", "creation"].contains(&case) {
        if case == "creation" && (!creation_rejected || !creation_accepted) {
            return Err("Creation rejection/retry/acceptance was not observed".into());
        }
        let mut expected = [
            Phase::ConnectingAccount,
            Phase::Authenticating,
            Phase::ConnectingGame,
            Phase::KeyExchange,
            Phase::WaitingForCharacter,
            Phase::CharacterReceived,
            Phase::WaitingForWorld,
            Phase::WorldReceived,
        ]
        .map(|p| format!("{p:?}"))
        .to_vec();
        if case == "creation" {
            let mut first = expected[..5].to_vec();
            first.append(&mut expected);
            expected = first;
        }
        if !received || !world_received || failed || phases != expected || packets < 8 {
            return Err("Online success state sequence did not complete".into());
        }
    } else if case != "cancel" && (!failed || received) {
        return Err("Invalid session was accepted as a character".into());
    }
    Ok(
        json!({"case":case,"passed":true,"receivedCharacter":received,"receivedWorld":world_received,"expectedFailure":failed,"receivedPackets":packets,"phases":phases}),
    )
}
fn wait_motion(
    session: &Session,
    predicate: impl Fn(sandbox_net::movement::Snapshot) -> bool,
) -> Result<sandbox_net::movement::Snapshot> {
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if let Some(snapshot) = session.movement()
            && predicate(snapshot)
        {
            return Ok(snapshot);
        }
        if let Some(Event::Failed(error)) = session
            .events
            .try_iter()
            .find(|event| matches!(event, Event::Failed(_)))
        {
            return Err(error.into());
        }
        thread::sleep(Duration::from_millis(10));
    }
    Err("Movement response timed out".into())
}
fn check_movement(session: &Session) -> Result<()> {
    use sandbox_net::movement::Plan;
    if !session.plan(Plan::Route {
        epoch: 0,
        from: [430, 378],
        cells: vec![[431, 378], [432, 378]],
        running: false,
        durations: [Duration::from_millis(600); 4],
    })? {
        return Err("Initial movement plan rejected".into());
    }
    let correction = wait_motion(session, |s| s.epoch == 1)?;
    if correction.destination() != [430, 378] {
        return Err("Server correction was not authoritative".into());
    }
    if session.plan(Plan::Route {
        epoch: 0,
        from: [430, 378],
        cells: vec![[431, 378]],
        running: true,
        durations: [Duration::from_millis(200); 4],
    })? {
        return Err("Stale route survived correction".into());
    }
    session.plan(Plan::Jump {
        epoch: 1,
        from: [430, 378],
        to: [432, 378],
        duration: Duration::from_millis(500),
        facing: 6,
    })?;
    let snapshot = wait_motion(session, |s| s.confirmed == Some([432, 378]))?;
    if snapshot.epoch != 1 || snapshot.sent != 2 {
        return Err("Jump echo replayed movement or stale route was sent".into());
    }
    session.plan(Plan::Route {
        epoch: 1,
        from: [432, 378],
        cells: vec![[433, 378], [432, 378], [433, 378], [432, 378]],
        running: true,
        durations: [Duration::from_millis(200); 4],
    })?;
    wait_motion(session, |s| s.sent == 6)?;
    check_interactions(session)
}
fn wait_dialog(session: &Session) -> Result<sandbox_net::dialog::Snapshot> {
    let until = Instant::now() + Duration::from_secs(5);
    while Instant::now() < until {
        let page = session.dialog();
        if page.visible && !page.awaiting {
            return Ok(page);
        }
        thread::sleep(Duration::from_millis(10));
    }
    Err("Synthetic NPC page timed out".into())
}

/// Deliberately fixed to the separate creation-ui-03 disposable account/ports.
/// Never accepts the owner's normal server endpoint or character identity.
pub fn item_probe(args: &[OsString]) -> Result<()> {
    if args.len() != 3 {
        return Err("lab-item-probe <repo> <new-private-report> <shop|equipment|attributes|warehouse|items|actions> (disposable RustAuditArcher fixture only)".into());
    }
    let (root, output) = paths(&args[..2])?;
    let phase = args[2].to_str().ok_or("Invalid probe phase")?;
    if ![
        "shop",
        "equipment",
        "attributes",
        "warehouse",
        "items",
        "actions",
    ]
    .contains(&phase)
    {
        return Err("Unknown item probe phase".into());
    }
    let (session, _world) = enter_world(
        &root,
        "127.0.0.1:39958".parse()?,
        "127.0.0.1:35816".parse()?,
    )?;
    session.world_ready();
    let wait=|predicate:&dyn Fn(&sandbox_net::state::Snapshot)->bool|->Result<sandbox_net::state::Snapshot> {
        let deadline=Instant::now()+Duration::from_secs(10);
        loop {
            for event in session.events.try_iter() {if let Event::Failed(error)=event {return Err(error.into());}}
            if let Some(s)=session.status(None) && predicate(&s) {return Ok(s);}
            if Instant::now()>=deadline {let details=session.status(None).map(|s|(s.attributes,s.messages,s.items.iter().map(|i|(i.identity,i.kind,i.slot)).collect::<Vec<_>>(),s.ground));return Err(format!("Disposable native transaction response timed out; movement: {:?}; last state: {details:?}",session.movement().map(|m|m.location)).into());}
            thread::sleep(Duration::from_millis(20));
        }
    };
    let before = wait(&|_| true)?;
    if before.character.identity != 4983956 || before.character.name != "RustAuditArcher" {
        return Err(
            "Refusing to mutate anything except the disposable RustAuditArcher fixture".into(),
        );
    }
    if phase == "actions" {
        let origin = session
            .movement()
            .ok_or("Missing disposable actor")?
            .location;
        let mut accepted = Vec::new();
        for action in sandbox_net::social::Social::ALL {
            session.social(action)?;
            let echoed = wait_motion(&session, |m| m.social_echo == Some(action.id()))?;
            if [echoed.location.x, echoed.location.y] != [origin.x, origin.y]
                || echoed.location.map != origin.map
            {
                return Err("Social action changed fixture position".into());
            }
            accepted.push(action.id());
            thread::sleep(Duration::from_millis(150));
        }
        let after = session.status(None).ok_or("Missing fixture read-back")?;
        if before
            .items
            .iter()
            .map(|i| i.raw)
            .ne(after.items.iter().map(|i| i.raw))
        {
            return Err("Social probe changed fixture items".into());
        }
        serde_json::to_writer_pretty(
            fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(output)?,
            &json!({"schema":1,"syntheticOnly":false,"disposableOnly":true,"identity":4983956,"phase":"actions","serverEchoes":accepted,"movementSent":false,"inventoryUnchanged":true,"beforeAttributes":before.attributes,"afterAttributes":after.attributes}),
        )?;
        println!(
            "All ten social actions acknowledged by the native server; position and items unchanged"
        );
        return Ok(());
    }
    if phase == "attributes" {
        let strength = *before
            .attributes
            .get(&16)
            .ok_or("Missing fixture strength")?;
        let points = *before
            .attributes
            .get(&11)
            .ok_or("Missing fixture free points")?;
        session.allocate(before.revision, [1, 0, 0, 0])?;
        thread::sleep(Duration::from_secs(1));
        let live = session
            .status(None)
            .ok_or("Missing live allocation state")?;
        let notified = live.attributes.get(&16) == Some(&(strength + 1))
            && live.attributes.get(&11) == Some(&(points - 1));
        drop(session);
        let (rejoined, _) = enter_world(
            &root,
            "127.0.0.1:39958".parse()?,
            "127.0.0.1:35816".parse()?,
        )?;
        let after = rejoined
            .status(None)
            .ok_or("Missing allocation read-back state")?;
        if after.character.identity != 4983956
            || after.attributes.get(&16) != Some(&(strength + 1))
            || after.attributes.get(&11) != Some(&(points - 1))
        {
            return Err("Native allocation failed fresh-admission read-back".into());
        }
        serde_json::to_writer_pretty(
            fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(output)?,
            &json!({"schema":1,"syntheticOnly":false,"disposableOnly":true,"phase":phase,"identity":4983956,"notificationObserved":notified,"freshAdmissionReadBack":true,"beforeAttributes":before.attributes,"afterAttributes":after.attributes}),
        )?;
        println!(
            "Disposable native attribute allocation verified by fresh admission; update notification={notified}"
        );
        return Ok(());
    }
    let deadline = Instant::now() + Duration::from_secs(8);
    while session.npcs(None).is_none_or(|s| s.npcs.is_empty()) && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(20));
    }
    let mut checks = Vec::new();
    match phase {
        "items" => {
            let health = *before.attributes.get(&0).ok_or("Missing health")?;
            session.shop_request(before.revision, 3, 1000000, false)?;
            let bought = wait(&|s| {
                s.items.iter().any(|i| {
                    i.kind == 1000000 && !before.items.iter().any(|old| old.identity == i.identity)
                })
            })?;
            let id = bought
                .items
                .iter()
                .find(|i| {
                    i.kind == 1000000 && !before.items.iter().any(|old| old.identity == i.identity)
                })
                .ok_or("Missing medicine")?
                .identity;
            thread::sleep(Duration::from_millis(600));
            let current = wait(&|_| true)?;
            session.item_request(current.revision, id, 4, 0)?;
            wait(&|s| {
                !s.items.iter().any(|i| i.identity == id)
                    && s.attributes.get(&0).copied().unwrap_or(0) > health
            })?;
            checks.push(json!({"medicineConsumed":id,"healthBefore":health}));
            thread::sleep(Duration::from_millis(600));
            let current = wait(&|_| true)?;
            session.shop_request(current.revision, 3, 1000000, false)?;
            let bought = wait(&|s| {
                s.items.iter().any(|i| {
                    i.kind == 1000000 && !before.items.iter().any(|old| old.identity == i.identity)
                })
            })?;
            let id = bought
                .items
                .iter()
                .find(|i| {
                    i.kind == 1000000 && !before.items.iter().any(|old| old.identity == i.identity)
                })
                .ok_or("Missing drop fixture")?
                .identity;
            let m = session.movement().ok_or("Missing drop position")?;
            let mut assets = crate::assets::Assets::open(&root.join("assets/5065"))?;
            let map = crate::map::Map::load(&mut assets, m.location.map)?;
            let npcs = session.npcs(None).ok_or("Missing NPC state")?;
            let origin = [m.location.x, m.location.y];
            let target = sandbox_net::items::drop_tile(origin, |p| {
                p != origin
                    && map.walkable([i32::from(p[0]), i32::from(p[1])])
                    && !npcs.npcs.iter().any(|n| [n.x, n.y] == p)
            })
            .ok_or("No valid native drop tile near fixture")?;
            thread::sleep(Duration::from_millis(600));
            let current = wait(&|_| true)?;
            session.item_request(
                current.revision,
                id,
                3,
                sandbox_net::items::drop_position(target[0], target[1]),
            )?;
            let dropped = wait(&|s| {
                !s.items.iter().any(|i| i.identity == id)
                    && s.ground
                        .iter()
                        .any(|i| i.kind == 1000000 && [i.x, i.y] == target)
            })?;
            let floor = dropped
                .ground
                .iter()
                .find(|i| i.kind == 1000000 && [i.x, i.y] == target)
                .ok_or("Missing dropped floor item")?
                .identity;
            let m = session.movement().ok_or("Missing pickup movement")?;
            session.plan(sandbox_net::movement::Plan::Route {
                epoch: m.epoch,
                from: [m.location.x, m.location.y],
                cells: vec![target],
                running: false,
                durations: [Duration::from_millis(600); 4],
            })?;
            thread::sleep(Duration::from_millis(1200));
            session.pickup(floor)?;
            wait(&|s| {
                !s.ground.iter().any(|i| i.identity == floor)
                    && s.items.iter().any(|i| i.kind == 1000000 && i.slot == 0)
            })?;
            checks.push(json!({"droppedItem":id,"groundIdentity":floor,"pickedUpAgain":true}));
        }
        "shop" => {
            session.shop_request(before.revision, 3, 1000000, false)?;
            let bought = wait(&|s| {
                s.items.iter().any(|i| {
                    i.kind == 1000000 && !before.items.iter().any(|old| old.identity == i.identity)
                })
            })?;
            let item = bought
                .items
                .iter()
                .find(|i| {
                    i.kind == 1000000 && !before.items.iter().any(|old| old.identity == i.identity)
                })
                .ok_or("Missing purchase")?;
            let id = item.identity;
            checks.push(json!({"purchaseItem":id,"silverBefore":before.attributes.get(&4),"silverAfter":bought.attributes.get(&4)}));
            thread::sleep(Duration::from_millis(600));
            let latest = wait(&|_| true)?;
            session.shop_request(latest.revision, 3, id, true)?;
            wait(&|s| !s.items.iter().any(|i| i.identity == id))?;
            checks.push(json!({"saleRemovedItem":id}));
        }
        "equipment" => {
            if !before.items.iter().any(|i| i.kind == 500005 && i.slot == 0) {
                session.shop_request(before.revision, 5, 500005, false)?;
                wait(&|s| s.items.iter().any(|i| i.kind == 500005 && i.slot == 0))?;
                thread::sleep(Duration::from_millis(600));
            }
            let before = wait(&|_| true)?;
            let item = before
                .items
                .iter()
                .find(|i| i.kind == 500005 && i.slot == 0)
                .ok_or("Seed the disposable level-one bow first")?;
            let id = item.identity;
            session.item_request(before.revision, id, 4, 4)?;
            wait(&|s| s.items.iter().any(|i| i.identity == id && i.slot == 4))?;
            thread::sleep(Duration::from_millis(600));
            let s = wait(&|_| true)?;
            session.item_request(s.revision, id, 6, 4)?;
            wait(&|s| s.items.iter().any(|i| i.identity == id && i.slot == 0))?;
            checks.push(json!({"equippedThenUnequipped":id}));
        }
        "attributes" => {
            let strength = before
                .attributes
                .get(&16)
                .copied()
                .ok_or("Missing strength")?;
            let points = before
                .attributes
                .get(&11)
                .copied()
                .ok_or("Missing free points")?;
            session.allocate(before.revision, [1, 0, 0, 0])?;
            wait(&|s| {
                s.attributes.get(&16) == Some(&(strength + 1))
                    && s.attributes.get(&11) == Some(&(points - 1))
            })?;
            checks.push(json!({"strengthAdded":1,"freePointsSpent":1}));
        }
        "warehouse" => {
            session.warehouse_request(8, 0, 0, None)?;
            let s = wait(&|s| s.warehouse.as_ref().is_some_and(|w| w.npc == 8 && w.ready))?;
            let id = s
                .items
                .iter()
                .find(|i| i.kind == 500005 && i.slot == 0)
                .ok_or("Missing disposable bow")?
                .identity;
            checks.push(
                json!({"initialWarehousePacketBytes":s.warehouse.as_ref().map(|w|w.raw.len())}),
            );
            thread::sleep(Duration::from_millis(600));
            let s = wait(&|_| true)?;
            session.warehouse_request(8, 1, id, Some(s.revision))?;
            let s = wait(&|s| {
                !s.items.iter().any(|i| i.identity == id)
                    && s.warehouse
                        .as_ref()
                        .is_some_and(|w| w.items.iter().any(|i| i.identity == id))
            })?;
            checks.push(json!({"depositPacketBytes":s.warehouse.as_ref().map(|w|w.raw.len())}));
            thread::sleep(Duration::from_millis(600));
            let s = wait(&|_| true)?;
            session.warehouse_request(8, 2, id, Some(s.revision))?;
            wait(&|s| {
                s.items.iter().any(|i| i.identity == id && i.slot == 0)
                    && s.warehouse
                        .as_ref()
                        .is_some_and(|w| !w.items.iter().any(|i| i.identity == id))
            })?;
            checks.push(json!({"storedThenWithdrawn":id}));
            let start = wait(&|s| s.warehouse.as_ref().and_then(|w| w.balance).is_some())?;
            let savings = start
                .warehouse
                .as_ref()
                .and_then(|w| w.balance)
                .ok_or("Missing savings")?;
            let silver = *start.attributes.get(&4).ok_or("Missing silver")?;
            thread::sleep(Duration::from_millis(600));
            session.warehouse_money(8, 100, false)?;
            wait(&|s| {
                s.warehouse.as_ref().and_then(|w| w.balance) == Some(savings + 100)
                    && s.attributes.get(&4) == Some(&(silver - 100))
            })?;
            thread::sleep(Duration::from_millis(600));
            session.warehouse_money(8, 100, true)?;
            wait(&|s| {
                s.warehouse.as_ref().and_then(|w| w.balance) == Some(savings)
                    && s.attributes.get(&4) == Some(&silver)
            })?;
            checks.push(json!({"silverDepositedThenWithdrawn":100,"savingsRestored":savings}));
        }
        _ => unreachable!(),
    }
    let after = wait(&|_| true)?;
    let report = json!({"schema":1,"syntheticOnly":false,"disposableOnly":true,"character":after.character.name,"identity":after.character.identity,"phase":phase,"checks":checks,"beforeAttributes":before.attributes,"afterAttributes":after.attributes,"itemCount":after.items.len()});
    serde_json::to_writer_pretty(
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(output)?,
        &report,
    )?;
    println!("Disposable native {phase} transaction verified");
    Ok(())
}
fn check_interactions(session: &Session) -> Result<()> {
    session.contact(968)?;
    let page = wait_dialog(session)?;
    if page.text != "Hello~traveler" || page.input.as_ref().map(|i| i.1) != Some(12) {
        return Err("NPC page assembly mismatch".into());
    }
    if session.answer(page.revision, 8, "").is_ok() {
        return Err("Unoffered choice was accepted".into());
    }
    let state = session.movement().ok_or("Missing dialog movement state")?;
    session.plan(sandbox_net::movement::Plan::Route {
        epoch: state.epoch,
        from: state.destination(),
        cells: vec![[433, 378]],
        running: false,
        durations: [Duration::from_millis(50); 4],
    })?;
    wait_motion(session, |s| s.sent == 7)?;
    session.answer(page.revision, 7, "sample")?;
    if session.answer(page.revision, 7, "sample").is_ok() {
        return Err("Duplicate NPC choice was accepted".into());
    }
    let page = wait_dialog(session)?;
    if page.text != "Next page" {
        return Err("NPC next page mismatch".into());
    }
    session.answer(page.revision, 255, "")?;
    session.portal([433, 378])?;
    let until = Instant::now() + Duration::from_secs(5);
    while Instant::now() < until {
        match session.events.recv_timeout(Duration::from_millis(50)) {
            Ok(Event::World(world)) => {
                if world.location.map != 1006
                    || world.location.x != 20
                    || world.location.y != 21
                    || world.items.len() != 2
                {
                    return Err("Map transfer lost server location/equipment".into());
                }
                let snapshot = session.movement().ok_or("Missing transferred movement")?;
                if snapshot.epoch != 2
                    || snapshot.step.is_some()
                    || !session.npcs(None).unwrap().npcs.is_empty()
                    || session.dialog().visible
                {
                    return Err("Old map state survived transfer".into());
                }
                if session.plan(sandbox_net::movement::Plan::Route {
                    epoch: snapshot.epoch,
                    from: [20, 21],
                    cells: vec![[21, 21]],
                    running: false,
                    durations: [Duration::from_millis(500); 4],
                })? {
                    return Err("Movement started before map assets were ready".into());
                }
                session.world_ready();
                return Ok(());
            }
            Ok(Event::Failed(error)) => return Err(error.into()),
            _ => {}
        }
    }
    Err("Synthetic portal transfer timed out".into())
}
fn paths(args: &[OsString]) -> Result<(std::path::PathBuf, std::path::PathBuf)> {
    if args.len() != 2 {
        return Err("network-smoke <repo> <new-private-report.json>".into());
    }
    let root = Path::new(&args[0]).canonicalize()?;
    let output = Path::new(&args[1]).to_path_buf();
    if output.exists()
        || !output
            .parent()
            .ok_or("Missing report parent")?
            .canonicalize()?
            .starts_with(root.join("private-validation").canonicalize()?)
    {
        return Err("Use a new private-validation report file".into());
    }
    Ok((root, output))
}
pub fn run(args: &[OsString]) -> Result<()> {
    let (root, output) = paths(args)?;
    let fixture: Value =
        serde_json::from_slice(&fs::read(root.join("tools/protocol/vectors.json"))?)?;
    let vector = &fixture["vectors"][0];
    let mut results = Vec::new();
    for case in [
        "success",
        "creation",
        "reject",
        "partial-account",
        "bad-footer",
        "cancel",
    ] {
        results.push(
            check_case(&root, case, vector)
                .map_err(|e| format!("Network smoke case {case}: {e}"))?,
        );
    }
    let file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)?;
    serde_json::to_writer_pretty(
        file,
        &json!({"schema":1,"syntheticOnly":true,"socketIntegrationVerified":true,"nativeServerVerified":false,"onlineWorldPlayable":false,"cases":results}),
    )?;
    println!(
        "Six synthetic loopback account/game session cases passed; native interoperability remains separate"
    );
    Ok(())
}
pub fn probe(args: &[OsString]) -> Result<()> {
    if !(4..=5).contains(&args.len()) {
        return Err("lab-session-probe <repo> <account-IP:port> <game-IP:port> <new-private-report.json> [observe-seconds:0..30] (private admin fixture only)".into());
    }
    let observation: u64 = args
        .get(4)
        .map(|s| s.to_str().ok_or("Invalid observation duration"))
        .transpose()?
        .unwrap_or("0")
        .parse()?;
    if observation > 30 {
        return Err("Observation is limited to 30 seconds".into());
    }
    let (root, output) = paths(&[args[0].clone(), args[3].clone()])?;
    let account: SocketAddr = args[1].to_str().ok_or("Invalid endpoint")?.parse()?;
    let game: SocketAddr = args[2].to_str().ok_or("Invalid endpoint")?.parse()?;
    if !account.ip().is_loopback() || !game.ip().is_loopback() {
        return Err("The explicit lab probe only accepts host-loopback endpoints".into());
    }
    let session = Session::start(
        root.join("assets/5065/Conquer.exe"),
        Login::new(account, Some(game), "Lab5065", "admin", "admin")?,
    )?;
    let mut phases = Vec::new();
    let mut character = None;
    let mut world = None;
    let mut failure = None;
    let mut observed_until = None;
    let deadline = Instant::now() + Duration::from_secs(45);
    while Instant::now() < deadline {
        if observed_until.is_some_and(|until| Instant::now() >= until) {
            break;
        }
        match session.events.recv_timeout(Duration::from_secs(1)) {
            Ok(Event::Phase(phase)) => phases.push(format!("{phase:?}")),
            Ok(Event::Character(info)) => {
                character = Some(
                    json!({"identity":info.identity,"name":info.name,"level":info.level,"profession":info.profession,"lookface":info.lookface,"hair":info.hair,"health":info.health,"rawHex":info.raw.iter().map(|b|format!("{b:02x}")).collect::<String>()}),
                );
            }
            Ok(Event::World(snapshot)) => {
                let location = snapshot.location;
                let items: Vec<_> = snapshot.items.iter().map(|item|json!({"identity":item.identity,"kind":item.kind,"mode":item.mode,"slot":item.slot,"color":item.color,"rawHex":item.raw.iter().map(|b|format!("{b:02x}")).collect::<String>()})).collect();
                world = Some(
                    json!({"map":location.map,"x":location.x,"y":location.y,"facing":location.facing,"items":items}),
                );
                if observation == 0 {
                    break;
                }
                observed_until = Some(Instant::now() + Duration::from_secs(observation));
            }
            Ok(Event::Failed(error)) => {
                failure = Some(error);
                break;
            }
            Ok(Event::CreationRequired | Event::CreationAccepted | Event::CreationRejected(_)) => {
                return Err("Native probe account unexpectedly entered creation".into());
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(_) => break,
        }
    }
    let received = session.received_packets();
    let entities = session.npcs(None).ok_or("Missing entity snapshot")?;
    let actors:Vec<_>=entities.actors.iter().map(|a|json!({"identity":a.spawn.identity,"lookface":a.spawn.lookface,"name":a.spawn.name(),"position":a.position,"rawHex":a.spawn.raw.iter().map(|b|format!("{b:02x}")).collect::<String>()})).collect();
    let skills: Vec<_> = session.status(None).map_or_else(Vec::new, |s| {
        s.skills
            .iter()
            .map(|k| json!({"identity":k.identity,"level":k.level,"experience":k.experience}))
            .collect()
    });
    let npcs: Vec<_> = session.npcs(None).ok_or("Missing entity snapshot")?.npcs.iter()
        .map(|npc|json!({"identity":npc.identity,"x":npc.x,"y":npc.y,"lookface":npc.lookface,"kind":npc.kind,"sort":npc.sort,"name":npc.name,"rawHex":npc.raw.iter().map(|b|format!("{b:02x}")).collect::<String>()})).collect();
    drop(session);
    let accepted = character.is_some();
    let synchronized = world.is_some();
    let observation_completed =
        observation == 0 || observed_until.is_some_and(|until| Instant::now() >= until);
    let report = json!({"schema":5,"syntheticOnly":false,"nativeAdmissionObserved":accepted,"nativeWorldEntryObserved":synchronized,"onlineWorldPlayable":false,"observationSeconds":observation,"observationCompleted":observation_completed,"phases":phases,"character":character,"world":world,"npcs":npcs,"actors":actors,"skills":skills,"receivedPackets":received,"error":failure});
    serde_json::to_writer_pretty(
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(output)?,
        &report,
    )?;
    if !accepted || !synchronized || !observation_completed || failure.is_some() {
        return Err(
            "Lab session did not synchronize world entry; inspect the private diagnostic report"
                .into(),
        );
    }
    println!(
        "Private lab synchronized native world entry and equipment; this transport probe does not render a world"
    );
    Ok(())
}
/// Explicitly mutates only the separately prepared actor/combat fixture.
pub fn combat_probe(args: &[OsString]) -> Result<()> {
    let (root, output) = paths(args)?;
    if !root
        .join("private-validation/server-lab/actors-combat-01/PREPARED.json")
        .is_file()
    {
        return Err("Prepare the separate actors-combat-01 fixture first".into());
    }
    let session = Session::start(
        root.join("assets/5065/Conquer.exe"),
        Login::new(
            "127.0.0.1:49958".parse()?,
            Some("127.0.0.1:45816".parse()?),
            "Lab5065",
            "admin",
            "admin",
        )?,
    )?;
    let deadline = Instant::now() + Duration::from_secs(25);
    let mut world = None;
    while Instant::now() < deadline {
        match session.events.recv_timeout(Duration::from_millis(100)) {
            Ok(Event::World(w)) => {
                world = Some(w);
                break;
            }
            Ok(Event::Failed(error)) => return Err(error.into()),
            _ => {}
        }
    }
    let world = world.ok_or("Combat fixture failed to enter world")?;
    if world.location.map != 1002 {
        return Err("Combat fixture must start in Twin City".into());
    }
    if world.character.identity != 4983955 || world.character.name != "Test[PM]" {
        return Err("Unexpected disposable combat fixture character; no combat submitted".into());
    }
    session.world_ready();
    let equipment = session.status(None).ok_or("Missing fixture inventory")?;
    let main = equipment
        .items
        .iter()
        .find(|i| i.slot == 4)
        .ok_or("Fixture main weapon missing")?;
    let original_off = equipment
        .items
        .iter()
        .find(|i| i.slot == 5)
        .cloned()
        .ok_or("Fixture off weapon missing")?;
    let spare = equipment
        .items
        .iter()
        .find(|i| i.slot == 0 && i.kind / 1000 == main.kind / 1000)
        .cloned()
        .ok_or("Fixture needs an existing matching spare weapon")?;
    fixture_item_request(&session, original_off.identity, 6, 5)?;
    wait_fixture_slot(&session, original_off.identity, 0)?;
    fixture_item_request(&session, spare.identity, 4, 5)?;
    wait_fixture_slot(&session, spare.identity, 5)?;
    let mut assets = crate::assets::Assets::open(&root.join("assets/5065"))?;
    let map = crate::map::Map::load(&mut assets, 1002)?;
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut sent = 0;
    let mut spell_sent = false;
    let mut attack_sent = false;
    let mut target = 0;
    let mut spell = false;
    let mut melee = false;
    let mut killed = false;
    let mut spell_attempts = 0;
    let mut next_spell = Instant::now();
    let mut attack_after = Instant::now() + Duration::from_secs(2);
    while Instant::now() < deadline {
        if let Ok(Event::Failed(error)) = session.events.try_recv() {
            return Err(error.into());
        }
        let state = session
            .movement()
            .ok_or("Missing combat fixture movement")?;
        let entities = session.npcs(None).ok_or("Missing actor fixture state")?;
        for (_, _, event) in &entities.events {
            match event {
                sandbox_net::combat::Event::Spell(p)
                    if p.actor == world.character.identity && p.skill == 1115 =>
                {
                    spell = true
                }
                sandbox_net::combat::Event::Interaction(p)
                    if p.actor == world.character.identity && [2, 14, 25].contains(&p.kind) =>
                {
                    melee = true;
                    killed |= p.kind == 14;
                }
                _ => {}
            }
        }
        if spell && melee {
            break;
        }
        if state.step.is_some() {
            thread::sleep(Duration::from_millis(20));
            continue;
        }
        let from = state.destination();
        let candidate = entities
            .actors
            .iter()
            .filter(|a| {
                a.spawn.name() == "Pheasant"
                    && a.attributes
                        .get(&0)
                        .copied()
                        .unwrap_or(u64::from(a.spawn.health))
                        > 0
            })
            .min_by_key(|a| {
                a.position[0]
                    .abs_diff(from[0])
                    .max(a.position[1].abs_diff(from[1]))
            });
        let Some(actor) = candidate else {
            thread::sleep(Duration::from_millis(50));
            continue;
        };
        let to = actor.position;
        let distance = to[0].abs_diff(from[0]).max(to[1].abs_diff(from[1]));
        if distance > 1 {
            if sent >= 48 {
                return Err("Combat fixture walk budget exceeded".into());
            }
            let mut cells: Vec<_> = sandbox_net::movement::DIRECTIONS
                .into_iter()
                .filter_map(|d| {
                    let p = [i32::from(from[0]) + d[0], i32::from(from[1]) + d[1]];
                    if !map.walkable(p) {
                        return None;
                    }
                    Some([u16::try_from(p[0]).ok()?, u16::try_from(p[1]).ok()?])
                })
                .filter(|p| p[0].abs_diff(to[0]).max(p[1].abs_diff(to[1])) < distance)
                .collect();
            cells.sort_by_key(|p| p[0].abs_diff(to[0]).max(p[1].abs_diff(to[1])));
            let cell = *cells
                .first()
                .ok_or("Fixture target needs a full path; no safe adjacent step")?;
            if session.plan(sandbox_net::movement::Plan::Route {
                epoch: state.epoch,
                from,
                cells: vec![cell],
                running: true,
                durations: [Duration::from_millis(250); 4],
            })? {
                sent += 1;
            }
        } else if !spell && spell_attempts < 3 && Instant::now() >= next_spell {
            // Native ground path 0x4c48e8 uses target zero and clicked coordinates.
            session.cast(1115, 0, to)?;
            spell_sent = true;
            spell_attempts += 1;
            next_spell = Instant::now() + Duration::from_secs(5);
            target = actor.spawn.identity;
        } else if !attack_sent && (spell || Instant::now() >= attack_after) {
            session.attack(actor.spawn.identity)?;
            attack_sent = true;
            attack_after = Instant::now() + Duration::from_secs(30);
            target = actor.spawn.identity;
        }
        thread::sleep(Duration::from_millis(50));
    }
    fixture_item_request(&session, spare.identity, 6, 5)?;
    wait_fixture_slot(&session, spare.identity, 0)?;
    fixture_item_request(&session, original_off.identity, 4, 5)?;
    wait_fixture_slot(&session, original_off.identity, 5)?;
    let state = session.status(None).ok_or("Missing final fixture state")?;
    let events = session.npcs(None).ok_or("Missing final actor state")?;
    let observed:Vec<_>=events.events.iter().map(|(_,_,event)|match event {
        sandbox_net::combat::Event::Pickup{actor,position}=>json!({"type":1101,"action":3,"actor":actor,"position":position}),
        sandbox_net::combat::Event::PickupStarted{actor,position}=>json!({"type":"localPickupPresentation","actor":actor,"position":position}),
        sandbox_net::combat::Event::AttackStarted(p)=>json!({"presentationOnly":true,"actor":p.actor,"target":p.target}),
        sandbox_net::combat::Event::Interaction(p)=>json!({"type":1022,"actor":p.actor,"target":p.target,"kind":p.kind,"value":p.value,"extra":p.extra}),
        sandbox_net::combat::Event::Spell(p)=>json!({"type":1105,"actor":p.actor,"skill":p.skill,"level":p.level,"targets":p.targets,"sourcePosition":p.source_position}),
        sandbox_net::combat::Event::RoleEffect(p)=>json!({"type":1015,"actor":p.actor,"names":p.names}),
    }).collect();
    let report = json!({"disposableFixtureOnly":true,"workingServerChanged":false,"baselineChanged":false,"fixtureGameplayChanged":true,"walkSteps":sent,"target":target,"spellAttempts":spell_attempts,"spellRequestSent":spell_sent,"spellResultObserved":spell,"attackRequestSent":attack_sent,"attackResultObserved":melee,"killObserved":killed,"events":observed,"messages":state.messages,"attributes":state.attributes});
    serde_json::to_writer_pretty(
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(output)?,
        &report,
    )?;
    if !spell || !melee {
        return Err("Native combat fixture incomplete; inspect report".into());
    }
    Ok(())
}
fn wait_fixture_slot(session: &Session, identity: u32, slot: u8) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(4);
    while Instant::now() < deadline {
        if session.status(None).is_some_and(|s| {
            s.items
                .iter()
                .any(|i| i.identity == identity && i.slot == slot)
        }) {
            return Ok(());
        }
        if let Ok(Event::Failed(error)) = session.events.try_recv() {
            return Err(error.into());
        }
        thread::sleep(Duration::from_millis(20));
    }
    Err("Fixture equipment acknowledgement timed out".into())
}
fn fixture_item_request(session: &Session, identity: u32, kind: u16, slot: u32) -> Result<()> {
    // Retry only pre-submission stale-snapshot rejection. Never resend an
    // accepted request or retry a missing acknowledgement.
    for _ in 0..5 {
        let revision = session
            .status(None)
            .ok_or("Missing fixture inventory")?
            .revision;
        match session.item_request(revision, identity, kind, slot) {
            Err(error) if error.to_string() == "Inventory changed; select the item again" => {
                continue;
            }
            result => return result,
        }
    }
    Err("Fixture inventory kept changing before submission".into())
}

pub fn creation_probe(args: &[OsString]) -> Result<()> {
    if args.len() != 7 {
        return Err("lab-create-probe <repo> <fixture-account-IP:port> <fixture-game-IP:port> <new-report> <name> <body> <profession>".into());
    }
    let (root, output) = paths(&[args[0].clone(), args[3].clone()])?;
    let account: SocketAddr = args[1]
        .to_str()
        .ok_or("Invalid account endpoint")?
        .parse()?;
    let game: SocketAddr = args[2].to_str().ok_or("Invalid game endpoint")?.parse()?;
    if !account.ip().is_loopback()
        || !game.ip().is_loopback()
        || account.port() == 9958
        || game.port() == 5816
    {
        return Err("Creation tests require separate disposable-fixture loopback ports".into());
    }
    let name = args[4].to_str().ok_or("Invalid fixture character name")?;
    let body: u16 = args[5].to_str().ok_or("Invalid body")?.parse()?;
    let profession: u16 = args[6].to_str().ok_or("Invalid profession")?.parse()?;
    let session = Session::start(
        root.join("assets/5065/Conquer.exe"),
        Login::new(account, Some(game), "Lab5065", "admin", "admin")?,
    )?;
    let mut submitted = false;
    let mut accepted = false;
    let mut failure = None;
    let mut observed = None;
    let deadline = Instant::now() + Duration::from_secs(60);
    while Instant::now() < deadline {
        match session.events.recv_timeout(Duration::from_millis(200)) {
            Ok(Event::CreationRequired) if !submitted => {
                session.create_character(name, body, profession)?;
                submitted = true;
            }
            Ok(Event::CreationAccepted) if submitted => accepted = true,
            Ok(Event::CreationRejected(message) | Event::Failed(message)) => {
                failure = Some(message);
                break;
            }
            Ok(Event::Character(_)) if !submitted => {
                failure = Some(
                    "Fixture already has a character; preserved without sending registration"
                        .into(),
                );
                break;
            }
            Ok(Event::World(world)) => {
                if !submitted
                    || !accepted
                    || world.character.name != name
                    || world.character.lookface % 10000 != u32::from(body)
                    || u16::from(world.character.profession) != profession
                    || world.character.level != 1
                {
                    failure = Some(
                        "Native creation result did not match requested name/body/class/level"
                            .into(),
                    );
                    break;
                }
                observed = Some(
                    json!({"identity":world.character.identity,"name":world.character.name,"body":world.character.lookface%10000,"profession":world.character.profession,"level":world.character.level,"map":world.location.map,"x":world.location.x,"y":world.location.y,"items":world.items.len(),"attributes":session.status(None).map(|s|s.attributes)}),
                );
                break;
            }
            Ok(_) | Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(_) => break,
        }
    }
    let passed = observed.is_some() && failure.is_none();
    serde_json::to_writer_pretty(
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(output)?,
        &json!({"schema":1,"disposableFixtureRequired":true,"nativeCreationObserved":passed,"registrationSubmitted":submitted,"registrationAccepted":accepted,"movementSent":false,"world":observed,"error":failure}),
    )?;
    drop(session);
    if !passed {
        return Err("Native fixture creation did not complete; inspect private report".into());
    }
    println!(
        "Native disposable creation and world entry verified: {name}, body {body}, profession {profession}"
    );
    Ok(())
}

fn enter_world(
    root: &Path,
    account: SocketAddr,
    game: SocketAddr,
) -> Result<(Session, packet::World)> {
    let session = Session::start(
        root.join("assets/5065/Conquer.exe"),
        Login::new(account, Some(game), "Lab5065", "admin", "admin")?,
    )?;
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        match session.events.recv_timeout(Duration::from_secs(1)) {
            Ok(Event::World(world)) => return Ok((session, world)),
            Ok(Event::Failed(error)) => return Err(error.into()),
            _ => {}
        }
    }
    Err("Native movement probe could not enter the world".into())
}
/// Explicit, loopback-only fixture maintenance: two one-cell steps and two
/// jumps, checked by fresh admission after each, ending at the original tile.
pub fn movement_probe(args: &[OsString]) -> Result<()> {
    if args.len() != 6 {
        return Err("lab-movement-probe <repo> <account-IP:port> <game-IP:port> <new-private-report.json> <adjacent-x> <adjacent-y> (check target collision first)".into());
    }
    let (root, output) = paths(&[args[0].clone(), args[3].clone()])?;
    let account: SocketAddr = args[1].to_str().ok_or("Invalid endpoint")?.parse()?;
    let game: SocketAddr = args[2].to_str().ok_or("Invalid endpoint")?.parse()?;
    if !account.ip().is_loopback() || !game.ip().is_loopback() {
        return Err("Movement probe is restricted to the private loopback lab".into());
    }
    let target = [
        args[4].to_str().ok_or("Invalid x")?.parse::<u16>()?,
        args[5].to_str().ok_or("Invalid y")?.parse::<u16>()?,
    ];
    let (mut session, mut world) = enter_world(&root, account, game)?;
    let start = [world.location.x, world.location.y];
    let map = world.location.map;
    let identity = world.character.identity;
    sandbox_net::movement::direction(start, target)?;
    let signature = |world: &packet::World| {
        world
            .items
            .iter()
            .map(|i| (i.identity, i.kind, i.slot, i.color))
            .collect::<Vec<_>>()
    };
    let initial_items = signature(&world);
    let mut stages = Vec::new();
    let mut failure = None;
    for (kind, to) in [
        ("walk", target),
        ("run", start),
        ("jump", target),
        ("jump-return", start),
    ] {
        let from = [world.location.x, world.location.y];
        let snapshot = session.movement().ok_or("Missing native movement state")?;
        let plan = if kind.starts_with("jump") {
            sandbox_net::movement::Plan::Jump {
                epoch: snapshot.epoch,
                from,
                to,
                duration: Duration::from_millis(900),
                facing: u16::from(sandbox_net::movement::direction(from, to)?),
            }
        } else {
            sandbox_net::movement::Plan::Route {
                epoch: snapshot.epoch,
                from,
                cells: vec![to],
                running: kind == "run",
                durations: [Duration::from_millis(600); 4],
            }
        };
        if let Err(error) = session.plan(plan) {
            failure = Some(error.to_string());
            break;
        }
        thread::sleep(Duration::from_millis(1200));
        let sent = session.movement().ok_or("Missing sent movement state")?;
        drop(session);
        thread::sleep(Duration::from_millis(1500));
        match enter_world(&root, account, game) {
            Ok((next, received)) => {
                session = next;
                world = received;
            }
            Err(error) => {
                failure = Some(error.to_string());
                // A new handle is required for the shared cleanup path.
                thread::sleep(Duration::from_secs(2));
                let pair = enter_world(&root, account, game)?;
                session = pair.0;
                world = pair.1;
                break;
            }
        }
        let observed = [world.location.x, world.location.y];
        let accepted = world.character.identity == identity
            && world.location.map == map
            && observed == to
            && signature(&world) == initial_items;
        stages.push(json!({"kind":kind,"from":from,"requested":to,"observedAfterFreshAdmission":observed,"accepted":accepted,"sentPackets":sent.sent,"jumpEchoPosition":sent.confirmed}));
        if !accepted {
            failure = Some(format!(
                "Native server did not confirm {kind} target/inventory"
            ));
            break;
        }
    }
    let mut restored = world.location.map == map && [world.location.x, world.location.y] == start;
    if !restored && world.location.map == map {
        let snapshot = session.movement().ok_or("Missing rescue movement state")?;
        let from = [world.location.x, world.location.y];
        let plan = sandbox_net::movement::Plan::Jump {
            epoch: snapshot.epoch,
            from,
            to: start,
            duration: Duration::from_millis(900),
            facing: u16::from(sandbox_net::movement::direction(from, start)?),
        };
        session.plan(plan)?;
        thread::sleep(Duration::from_millis(1200));
        drop(session);
        thread::sleep(Duration::from_millis(1500));
        let (last, received) = enter_world(&root, account, game)?;
        session = last;
        world = received;
        restored = world.location.map == map && [world.location.x, world.location.y] == start;
    }
    drop(session);
    let success = failure.is_none() && stages.len() == 4 && restored;
    let report = json!({"schema":1,"syntheticOnly":false,"nativeMovementObserved":success,"originalPositionRestored":restored,"identity":identity,"map":map,"original":start,"final":[world.location.x,world.location.y],"itemSignaturePreserved":signature(&world)==initial_items,"stages":stages,"error":failure,"fullGameplayVerified":false});
    serde_json::to_writer_pretty(
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(output)?,
        &report,
    )?;
    if !success {
        return Err(
            "Native movement check failed; inspect private receipt and restored position".into(),
        );
    }
    println!(
        "Native walk/run/jump verified by fresh admissions; original position and item signature preserved"
    );
    Ok(())
}

/// Opens and cancels a nearby NPC page; does not select a reward/travel/spending link.
pub fn dialog_probe(args: &[OsString]) -> Result<()> {
    if args.len() != 5 {
        return Err("lab-dialog-probe <repo> <account-IP:port> <game-IP:port> <new-private-report.json> <npc-id>".into());
    }
    let (root, output) = paths(&[args[0].clone(), args[3].clone()])?;
    let account: SocketAddr = args[1].to_str().ok_or("Invalid endpoint")?.parse()?;
    let game: SocketAddr = args[2].to_str().ok_or("Invalid endpoint")?.parse()?;
    if !account.ip().is_loopback() || !game.ip().is_loopback() {
        return Err("Dialog probe requires private loopback endpoints".into());
    }
    let id: u32 = args[4].to_str().ok_or("Invalid NPC ID")?.parse()?;
    let (session, world) = enter_world(&root, account, game)?;
    let until = Instant::now() + Duration::from_secs(5);
    while Instant::now() < until
        && !session
            .npcs(None)
            .is_some_and(|s| s.npcs.iter().any(|n| n.identity == id))
    {
        thread::sleep(Duration::from_millis(20));
    }
    session.contact(id)?;
    let until = Instant::now() + Duration::from_secs(8);
    let page = loop {
        let page = session.dialog();
        if page.visible && !page.awaiting {
            break page;
        }
        if let Some(Event::Failed(error)) = session
            .events
            .try_iter()
            .find(|e| matches!(e, Event::Failed(_)))
        {
            return Err(error.into());
        }
        if Instant::now() >= until {
            return Err("NPC dialog response timed out".into());
        }
        thread::sleep(Duration::from_millis(20));
    };
    session.answer(page.revision, 255, "")?;
    thread::sleep(Duration::from_millis(150));
    let after = session.movement().ok_or("Missing position after dialog")?;
    if after.location != world.location {
        return Err("Dialog open/close unexpectedly changed location".into());
    }
    let report = json!({"schema":1,"syntheticOnly":false,"npc":id,"map":world.location.map,"x":world.location.x,"y":world.location.y,"text":page.text,"options":page.options,"input":page.input,"portrait":page.portrait,"cancelled":!session.dialog().visible,"noChoiceSelected":true});
    serde_json::to_writer_pretty(
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(output)?,
        &report,
    )?;
    println!("Native NPC dialog received and cancelled without selecting a gameplay choice");
    Ok(())
}
