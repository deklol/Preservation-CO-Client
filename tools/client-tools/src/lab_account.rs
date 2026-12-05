//! Bounded compatibility account fixture, not a production authentication service.
//! Transport/IPC layouts were inspected in the supplied managed account binary.
use crate::Result;
use std::{
    ffi::OsString,
    io::{self, Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
    time::Duration,
};

pub(crate) struct Cipher {
    keys: [u8; 512],
    counter: u16,
}
impl Cipher {
    fn inverse(&mut self, bytes: &mut [u8]) {
        for b in bytes {
            *b = (*b
                ^ self.keys[(self.counter & 255) as usize]
                ^ self.keys[256 + (self.counter >> 8) as usize])
                .rotate_right(4)
                ^ 0xab;
            self.counter = self.counter.wrapping_add(1);
        }
    }
    pub(crate) fn new(ipc: bool) -> Self {
        let mut k = [0u8; 512];
        let mut x = if ipc { 126u8 } else { 157 };
        let mut y = if ipc { 211u8 } else { 98 };
        for i in 0..256 {
            k[i] = x;
            k[i + 256] = y;
            x = if ipc {
                (151u8.wrapping_add(x.wrapping_mul(18)))
                    .wrapping_mul(x)
                    .wrapping_add(25)
            } else {
                (15u8.wrapping_add(x.wrapping_mul(250)))
                    .wrapping_mul(x)
                    .wrapping_add(19)
            };
            y = if ipc {
                (81u8.wrapping_add(y.wrapping_mul(72)))
                    .wrapping_mul(y)
                    .wrapping_add(27)
            } else {
                (121u8.wrapping_sub(y.wrapping_mul(92)))
                    .wrapping_mul(y)
                    .wrapping_add(109)
            };
        }
        Self {
            keys: k,
            counter: 0,
        }
    }
    pub(crate) fn apply(&mut self, bytes: &mut [u8]) {
        for b in bytes {
            *b = (*b ^ 0xab).rotate_left(4)
                ^ self.keys[(self.counter & 255) as usize]
                ^ self.keys[256 + (self.counter >> 8) as usize];
            self.counter = self.counter.wrapping_add(1);
        }
    }
}
fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}
fn packet(stream: &mut TcpStream, cipher: &mut Cipher) -> io::Result<Vec<u8>> {
    let mut header = [0; 4];
    stream.read_exact(&mut header)?;
    cipher.apply(&mut header);
    let len = u16::from_le_bytes([header[0], header[1]]) as usize;
    if !(4..=1024).contains(&len) {
        return Err(invalid("Invalid bounded packet length"));
    }
    let mut bytes = vec![0; len];
    bytes[..4].copy_from_slice(&header);
    stream.read_exact(&mut bytes[4..])?;
    cipher.apply(&mut bytes[4..]);
    Ok(bytes)
}
fn field(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes.split(|b| *b == 0).next().unwrap_or_default()).unwrap_or("")
}
fn message(kind: u16, id: u32, token: u32, text: &str, tail: Option<u32>) -> Vec<u8> {
    let mut b = vec![0; 28 + if tail.is_some() { 4 } else { 0 }];
    let len = b.len() as u16;
    b[..2].copy_from_slice(&len.to_le_bytes());
    b[2..4].copy_from_slice(&kind.to_le_bytes());
    b[4..8].copy_from_slice(&id.to_le_bytes());
    b[8..12].copy_from_slice(&token.to_le_bytes());
    b[12..12 + text.len()].copy_from_slice(text.as_bytes());
    if let Some(tail) = tail {
        b[28..32].copy_from_slice(&tail.to_le_bytes());
    }
    b
}
fn send(writer: &mut (TcpStream, Cipher), mut bytes: Vec<u8>) -> io::Result<()> {
    writer.1.apply(&mut bytes);
    writer.0.write_all(&bytes)
}

pub(crate) const PASSWORD_KEY: [u8; 16] = [
    0x3c, 0xdc, 0xfe, 0xe8, 0xc4, 0x54, 0xd6, 0x7e, 0x16, 0xa6, 0xf8, 0x1a, 0xe8, 0xd0, 0x38, 0xbe,
];
pub(crate) fn rc5_encrypt(key: [u8; 16], mut bytes: [u8; 16]) -> [u8; 16] {
    let mut l = [0u32; 4];
    for (i, b) in key.chunks_exact(4).enumerate() {
        l[i] = u32::from_le_bytes(b.try_into().unwrap());
    }
    let mut s = [0u32; 26];
    s[0] = 0xb7e15163;
    for i in 1..26 {
        s[i] = s[i - 1].wrapping_add(0x9e3779b9);
    }
    let (mut a, mut b, mut i, mut j) = (0u32, 0u32, 0usize, 0usize);
    for _ in 0..78 {
        a = s[i].wrapping_add(a).wrapping_add(b).rotate_left(3);
        s[i] = a;
        b = l[j]
            .wrapping_add(a)
            .wrapping_add(b)
            .rotate_left(a.wrapping_add(b));
        l[j] = b;
        i = (i + 1) % 26;
        j = (j + 1) % 4;
    }
    for block in bytes.chunks_exact_mut(8) {
        a = u32::from_le_bytes(block[..4].try_into().unwrap()).wrapping_add(s[0]);
        b = u32::from_le_bytes(block[4..].try_into().unwrap()).wrapping_add(s[1]);
        for r in 1..=12 {
            a = (a ^ b).rotate_left(b).wrapping_add(s[2 * r]);
            b = (b ^ a).rotate_left(a).wrapping_add(s[2 * r + 1]);
        }
        block[..4].copy_from_slice(&a.to_le_bytes());
        block[4..].copy_from_slice(&b.to_le_bytes());
    }
    bytes
}
fn admin_password() -> [u8; 16] {
    let mut plain = [0; 16];
    plain[..5].copy_from_slice(b"admin");
    rc5_encrypt(PASSWORD_KEY, plain)
}
type Game = Arc<Mutex<Option<(TcpStream, Cipher)>>>;
struct Account {
    id: u32,
    name: String,
    password: [u8; 16],
}
#[cfg(any(target_os = "linux", test))]
fn database_row(name: &str, text: &str) -> io::Result<Option<Account>> {
    let rows: Vec<_> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    if rows.is_empty() {
        return Ok(None);
    }
    if rows.len() != 1 {
        return Err(invalid("Duplicate account rows"));
    }
    let fields: Vec<_> = rows[0].trim_end_matches('\r').split('\t').collect();
    if fields.len() != 2 {
        return Err(invalid("Invalid account database reply"));
    }
    let id = fields[0]
        .parse::<u32>()
        .map_err(|_| invalid("Invalid account identity"))?;
    let hex = fields[1];
    if id == 0
        || hex.is_empty()
        || hex.len() > 32
        || !hex.as_bytes().chunks_exact(2).remainder().is_empty()
        || !hex.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(invalid("Unsupported account password representation"));
    }
    let mut plain = [0; 16];
    for (i, pair) in hex.as_bytes().chunks_exact(2).enumerate() {
        let pair = std::str::from_utf8(pair).map_err(|_| invalid("Invalid password bytes"))?;
        plain[i] =
            u8::from_str_radix(pair, 16).map_err(|_| invalid("Invalid password encoding"))?;
    }
    Ok(Some(Account {
        id,
        name: name.into(),
        password: rc5_encrypt(PASSWORD_KEY, plain),
    }))
}
#[cfg(target_os = "linux")]
fn database_account(name: &str) -> io::Result<Option<Account>> {
    use std::process::{Command, Stdio};
    if name.is_empty() || name.len() > 16 || !name.bytes().all(|b| b.is_ascii_graphic()) {
        return Ok(None);
    }
    // MySQL 4.0 compares an unadorned hex literal numerically here.
    let encoded = name
        .bytes()
        .map(|b| b.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let query = format!(
        "SELECT id,HEX(LEFT(password,17)) FROM cq.account WHERE name=CHAR({encoded}) LIMIT 2"
    );
    let output = Command::new("timeout")
        .args([
            "5s",
            "wine",
            "/tmp/server/MYSQL/bin/mysql.exe",
            "--no-defaults",
            "--host=127.0.0.1",
            "--user=root",
            "--batch",
            "--skip-column-names",
            "--execute",
            &query,
        ])
        .stderr(Stdio::null())
        .output()?;
    if !output.status.success() || output.stdout.len() > 512 {
        return Err(invalid("Account database lookup failed"));
    }
    database_row(
        name,
        std::str::from_utf8(&output.stdout).map_err(|_| invalid("Invalid database encoding"))?,
    )
}
#[cfg(not(target_os = "linux"))]
fn database_account(_name: &str) -> io::Result<Option<Account>> {
    Err(invalid(
        "Database mode requires the prepared Linux compatibility container",
    ))
}
fn authenticate<'a>(p: &[u8], accounts: &'a [Account]) -> Option<&'a Account> {
    if p.len() != 52 || field(&p[36..52]) != "Lab5065" {
        return None;
    }
    accounts
        .iter()
        .find(|a| a.name == field(&p[4..20]) && p[20..36] == a.password)
}
pub fn probe(args: &[OsString]) -> Result<()> {
    let test = args
        .first()
        .and_then(|s| s.to_str())
        .filter(|s| matches!(*s, "test1" | "test2" | "test3" | "test4" | "test5"));
    if args.len() > 1
        || args
            .first()
            .is_some_and(|a| a != "reject-password" && test.is_none())
    {
        return Err(
            "usage: client-tools lab-login-probe [reject-password|test1|test2|test3|test4|test5]"
                .into(),
        );
    }
    let reject = args.first().is_some_and(|a| a == "reject-password");
    let name = test.unwrap_or("admin");
    let port = if test.is_some() { 9958 } else { 19958 };
    let mut stream =
        TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, port).into(), Duration::from_secs(5))?;
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    let mut bytes = vec![0; 52];
    bytes[..2].copy_from_slice(&52u16.to_le_bytes());
    bytes[2..4].copy_from_slice(&1051u16.to_le_bytes());
    bytes[4..4 + name.len()].copy_from_slice(name.as_bytes());
    let mut password = [0; 16];
    password[..name.len()].copy_from_slice(name.as_bytes());
    bytes[20..36].copy_from_slice(&rc5_encrypt(PASSWORD_KEY, password));
    bytes[36..43].copy_from_slice(b"Lab5065");
    if reject {
        bytes[20] ^= 1;
    }
    Cipher::new(false).inverse(&mut bytes);
    stream.write_all(&bytes)?;
    let mut header = [0; 4];
    if reject {
        if stream.read(&mut header)? != 0 {
            return Err("Invalid password was not rejected".into());
        }
        println!("Loopback bridge/account probe: invalid password rejected");
        return Ok(());
    }
    let mut cipher = Cipher::new(false);
    let mut calendar = None;
    for _ in 0..4 {
        stream.read_exact(&mut header)?;
        cipher.inverse(&mut header);
        let size = u16::from_le_bytes([header[0], header[1]]);
        let kind = u16::from_le_bytes([header[2], header[3]]);
        if size == 36 && kind == 1033 {
            let mut frame = [0; 36];
            frame[..4].copy_from_slice(&header);
            stream.read_exact(&mut frame[4..])?;
            cipher.inverse(&mut frame[4..]);
            let mut telemetry = sandbox_net::telemetry::Telemetry::default();
            telemetry.time(&frame, std::time::Instant::now())?;
            calendar = telemetry.snapshot().calendar(std::time::Instant::now());
        } else if size == 32 && kind == 1055 {
            break;
        } else {
            return Err("Unexpected lab redirect header".into());
        }
    }
    if u16::from_le_bytes([header[2], header[3]]) != 1055 {
        return Err("Excessive account calendar prelude".into());
    }
    let mut body = [0; 28];
    stream.read_exact(&mut body)?;
    cipher.inverse(&mut body);
    if field(&body[8..24]) != "10.50.65.1"
        || u32::from_le_bytes(body[24..28].try_into().unwrap()) != 5816
    {
        return Err("Unexpected redirect endpoint".into());
    }
    println!(
        "Loopback account probe passed: {name} accepted, account_id={}, redirect 10.50.65.1:5816. This does not create a character.",
        u32::from_le_bytes(body[..4].try_into().unwrap())
    );
    if let Some(calendar) = calendar {
        println!(
            "Compatibility server UTC calendar received: {}",
            calendar.label()
        );
    }
    Ok(())
}
fn ipc(mut stream: TcpStream, game: Game) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(600)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    let mut rx = Cipher::new(true);
    let mut tx = (stream.try_clone()?, Cipher::new(true));
    let hello = packet(&mut stream, &mut rx)?;
    if hello.len() < 56
        || u16::from_le_bytes([hello[2], hello[3]]) != 1099
        || field(&hello[4..20]) != "test"
        || field(&hello[20..36]) != "test"
        || field(&hello[36..52]) != "Lab5065"
    {
        return Err(invalid("Unexpected game IPC credentials"));
    }
    send(&mut tx, message(1002, 1, 0, "Lab5065", Some(1638400)))?;
    let ready = packet(&mut stream, &mut rx)?;
    if ready.len() < 32
        || u16::from_le_bytes([ready[2], ready[3]]) != 1002
        || field(&ready[12..28]) != "Lab5065"
    {
        return Err(invalid("Unexpected game registration"));
    }
    {
        let mut shared = game.lock().unwrap();
        if shared.is_some() {
            return Err(invalid("Game already registered"));
        }
        *shared = Some(tx);
    }
    println!("Rust lab account: game IPC registered");
    while let Ok(p) = packet(&mut stream, &mut rx) {
        println!(
            "IPC type={} bytes={}",
            u16::from_le_bytes([p[2], p[3]]),
            p.len()
        );
    }
    *game.lock().unwrap() = None;
    Ok(())
}
fn login(
    mut stream: TcpStream,
    game: Game,
    address: Ipv4Addr,
    accounts: &[Account],
    database: bool,
) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(30)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    let mut rx = Cipher::new(false);
    let p = packet(&mut stream, &mut rx)?;
    let kind = u16::from_le_bytes([p[2], p[3]]);
    println!("Login packet type={kind} bytes={}", p.len());
    if kind != 1051 || p.len() < 52 {
        return Err(invalid("Unsupported original login packet"));
    }
    let rows = if database {
        database_account(field(&p[4..20]))?
            .into_iter()
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    let Some(account) = authenticate(&p, if database { &rows } else { accounts }) else {
        println!("Lab login rejected: credentials or realm mismatch");
        return Err(invalid("Invalid lab credentials"));
    };
    let id = account.id;
    let token = crate::account_nonce()?;
    let mut shared = game.lock().unwrap();
    let writer = shared.as_mut().ok_or_else(|| invalid("Game offline"))?;
    // The supplied account replacement uses this admission string. GM semantics
    // must be checked in the native server, not inferred from this fixture.
    send(writer, message(1052, id, token, "6 0", None))?;
    drop(shared);
    send(
        &mut (stream, Cipher::new(false)),
        message(1055, id, token, &address.to_string(), Some(5816)),
    )?;
    println!("Lab credentials accepted; account_id={id}; redirect={address}:5816");
    Ok(())
}
pub fn run(args: &[OsString]) -> Result<()> {
    if !(2..=3).contains(&args.len()) {
        return Err(
            "usage: client-tools lab-account <private-redirect-ipv4> <admin-account-id> [--database]".into(),
        );
    }
    let address: Ipv4Addr = args[0].to_str().ok_or("Invalid address")?.parse()?;
    if !address.is_private() {
        return Err("Use a private redirect address".into());
    }
    let id: u32 = args[1].to_str().ok_or("Invalid account id")?.parse()?;
    if id == 0 {
        return Err("Invalid account id".into());
    }
    let database = args.get(2).is_some_and(|s| s == "--database");
    if args.len() == 3 && !database {
        return Err("Only --database is supported".into());
    }
    let accounts = Arc::new(vec![Account {
        id,
        name: "admin".into(),
        password: admin_password(),
    }]);
    let auth = TcpListener::bind((Ipv4Addr::UNSPECIFIED, 9958))?;
    let ipc_listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 9865))?;
    let game: Game = Arc::new(Mutex::new(None));
    let ipc_game = Arc::clone(&game);
    thread::spawn(move || {
        for stream in ipc_listener.incoming().flatten() {
            if let Err(e) = ipc(stream, Arc::clone(&ipc_game)) {
                eprintln!("IPC: {e}");
            }
        }
    });
    let active = Arc::new(AtomicUsize::new(0));
    println!(
        "Rust compatibility account fixture ready: {} accounts, realm Lab5065",
        accounts.len()
    );
    for stream in auth.incoming().flatten() {
        if active.fetch_add(1, Ordering::SeqCst) >= 16 {
            active.fetch_sub(1, Ordering::SeqCst);
            continue;
        }
        let game = Arc::clone(&game);
        let active = Arc::clone(&active);
        let accounts = Arc::clone(&accounts);
        thread::spawn(move || {
            if let Err(e) = login(stream, game, address, &accounts, database) {
                eprintln!("Login: {e}");
            }
            active.fetch_sub(1, Ordering::SeqCst);
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn database_credentials_require_one_valid_row_and_matching_packet() {
        let a = database_row("test1", "4\t7465737431\r\n").unwrap().unwrap();
        let mut p = vec![0; 52];
        p[4..9].copy_from_slice(b"test1");
        p[20..36].copy_from_slice(&a.password);
        p[36..43].copy_from_slice(b"Lab5065");
        assert_eq!(authenticate(&p, std::slice::from_ref(&a)).unwrap().id, 4);
        p[20] ^= 1;
        assert!(authenticate(&p, std::slice::from_ref(&a)).is_none());
        assert!(database_row("test1", "").unwrap().is_none());
        for row in ["0\t00", "4\txyz", "4\t00\n5\t00", "4", "4\t001", "4\t"] {
            assert!(database_row("test1", row).is_err());
        }
    }
    #[test]
    fn transport_known_prefix_and_fragmentation() {
        let mut all = vec![0; 70000];
        Cipher::new(false).apply(&mut all);
        assert_eq!(&all[..3], &[0x45, 0x48, 0x5b]);
        let mut pieces = vec![0; 70000];
        let mut cipher = Cipher::new(false);
        for part in pieces.chunks_mut(7) {
            cipher.apply(part);
        }
        assert_eq!(all, pieces);
    }
    #[test]
    fn rc5_reference_vector_and_redirect_layout() {
        let bytes = rc5_encrypt([0; 16], [0; 16]);
        assert_eq!(
            &bytes[..8],
            &[0x21, 0xa5, 0xdb, 0xee, 0x15, 0x4b, 0x8f, 0x6d]
        );
        let p = message(1055, 123, 456, "10.50.65.1", Some(5816));
        assert_eq!(p.len(), 32);
        assert_eq!(field(&p[12..28]), "10.50.65.1");
        assert_eq!(u16::from_le_bytes([p[0], p[1]]), 32);
        assert_ne!(admin_password(), [0; 16]);
    }
}
