//! Short-lived two-port relay scoped to one private guest, never a general proxy.
use crate::Result;
use sandbox_net::{crypto::AccountCipher, packet};
use std::{
    ffi::OsString,
    io::{self, Read, Write},
    net::{Ipv4Addr, Shutdown, TcpListener, TcpStream},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant},
};
fn pump(
    mut input: TcpStream,
    mut output: TcpStream,
    mut capture: Option<std::fs::File>,
) -> io::Result<u64> {
    let mut bytes = 0u64;
    let mut recorded = 0usize;
    let mut buffer = [0; 4096];
    loop {
        let count = input.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        if let Some(file) = capture.as_mut() {
            let keep = count.min(16384usize.saturating_sub(recorded));
            file.write_all(&buffer[..keep])?;
            recorded += keep;
        }
        output.write_all(&buffer[..count])?;
        bytes += count as u64;
    }
    let _ = output.shutdown(Shutdown::Write);
    Ok(bytes)
}
fn server_seconds() -> io::Result<i64> {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_secs()
        .try_into()
        .map_err(io::Error::other)
}
/// Optional server-side calendar prelude. Game traffic and client uploads stay
/// opaque. Re-encrypt the account download continuously after adding one frame.
fn account_clock_pump(
    mut input: TcpStream,
    mut output: TcpStream,
    clock: impl Fn() -> io::Result<i64>,
) -> io::Result<u64> {
    let mut rx = AccountCipher::new(false);
    let mut tx = AccountCipher::new(false);
    let mut supplied = false;
    let mut written = 0;
    loop {
        let mut header = [0; 4];
        if input.read(&mut header[..1])? == 0 {
            break;
        }
        input.read_exact(&mut header[1..])?;
        rx.inverse(&mut header);
        let size = u16::from_le_bytes([header[0], header[1]]) as usize;
        if !(4..=1024).contains(&size) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid account relay frame",
            ));
        }
        let mut bytes = vec![0; size];
        bytes[..4].copy_from_slice(&header);
        input.read_exact(&mut bytes[4..])?;
        rx.inverse(&mut bytes[4..]);
        let kind = packet::word(&bytes, 2).map_err(|e| io::Error::other(e.to_string()))?;
        if kind == 1033 {
            supplied = true;
        }
        if kind == 1055
            && size >= 28
            && packet::dword(&bytes, 4).map_err(|e| io::Error::other(e.to_string()))? != 0
            && !supplied
        {
            let mut calendar = sandbox_net::telemetry::encode_unix(clock()?)
                .map_err(|e| io::Error::other(e.to_string()))?;
            tx.apply(&mut calendar);
            output.write_all(&calendar)?;
            written += calendar.len() as u64;
            supplied = true;
            println!("Relay supplied native calendar from compatibility server UTC clock");
        }
        tx.apply(&mut bytes);
        output.write_all(&bytes)?;
        written += bytes.len() as u64;
    }
    let _ = output.shutdown(Shutdown::Write);
    Ok(written)
}
pub fn run(args: &[OsString]) -> Result<()> {
    if args.len() != 2 {
        return Err(
            "usage: client-tools lab-relay <private-bind-ipv4> <private-guest-ipv4>".into(),
        );
    }
    let bind: Ipv4Addr = args[0].to_str().ok_or("Invalid bind address")?.parse()?;
    let guest: Ipv4Addr = args[1].to_str().ok_or("Invalid guest address")?.parse()?;
    if !bind.is_private() || !guest.is_private() || bind == guest {
        return Err("Relay needs distinct private bind/guest IPv4 addresses".into());
    }
    serve(bind, Some(guest), Ipv4Addr::LOCALHOST)
}
pub fn bridge(args: &[OsString]) -> Result<()> {
    if args.len() != 1 {
        return Err("usage: client-tools lab-port-bridge <private-backend-ipv4>".into());
    }
    let backend: Ipv4Addr = args[0].to_str().ok_or("Invalid backend")?.parse()?;
    if !backend.is_private() {
        return Err("Private backend required".into());
    }
    serve(Ipv4Addr::UNSPECIFIED, None, backend)
}
fn capture_enabled(value: Option<&str>) -> bool {
    value == Some("1")
}
fn serve(bind: Ipv4Addr, guest: Option<Ipv4Addr>, target: Ipv4Addr) -> Result<()> {
    let listeners = [
        (TcpListener::bind((bind, 9958))?, 9958),
        (TcpListener::bind((bind, 5816))?, 5816),
    ];
    for (l, _) in &listeners {
        l.set_nonblocking(true)?;
    }
    let count = Arc::new(AtomicUsize::new(0));
    let mut capture_index = 0usize;
    let start = Instant::now();
    let run_stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    println!(
        "Private lab relay: {bind} <- {guest:?}; ports 9958/5816; backend={target}; expires in 4 hours"
    );
    while start.elapsed() < Duration::from_secs(14400) {
        for (listener, port) in &listeners {
            match listener.accept() {
                Ok((client, peer)) if guest.is_none_or(|guest| peer.ip() == guest) => {
                    if count.fetch_add(1, Ordering::SeqCst) >= 16 {
                        count.fetch_sub(1, Ordering::SeqCst);
                        continue;
                    }
                    let count = Arc::clone(&count);
                    let port = *port;
                    let target_port = if guest.is_some() {
                        if port == 9958 { 19958 } else { 15816 }
                    } else {
                        port
                    };
                    let capture = guest.is_none()
                        && port == 5816
                        && capture_enabled(std::env::var("LAB_CAPTURE_GAME").ok().as_deref())
                        && capture_index < 64;
                    let index = capture_index;
                    if capture {
                        capture_index += 1;
                    }
                    thread::spawn(move || {
                        let result = (|| -> io::Result<()> {
                            let backend = TcpStream::connect_timeout(
                                &(target, target_port).into(),
                                Duration::from_secs(5),
                            )?;
                            println!("Relay {port} connected to {target}:{target_port}");
                            for s in [&client, &backend] {
                                s.set_read_timeout(Some(Duration::from_secs(600)))?;
                                s.set_write_timeout(Some(Duration::from_secs(30)))?;
                            }
                            let a = client.try_clone()?;
                            let b = backend.try_clone()?;
                            let open_capture =
                                |direction: &str| -> io::Result<Option<std::fs::File>> {
                                    if capture {
                                        Ok(Some(
                                            std::fs::OpenOptions::new()
                                                .write(true)
                                                .create_new(true)
                                                .open(format!(
                                                    "/evidence/game-{run_stamp}-{index:03}-{direction}.bin"
                                                ))?,
                                        ))
                                    } else {
                                        Ok(None)
                                    }
                                };
                            let upload_capture = open_capture("client")?;
                            let download_capture = open_capture("server")?;
                            let upload = thread::spawn(move || pump(a, b, upload_capture));
                            let clock = guest.is_none()
                                && port == 9958
                                && std::env::var("LAB_SERVER_CLOCK").map_or_else(
                                    |_| {
                                        std::path::Path::new("/proxy/server-clock.enabled")
                                            .is_file()
                                    },
                                    |value| capture_enabled(Some(&value)),
                                );
                            let result = if clock {
                                account_clock_pump(backend, client, server_seconds)
                            } else {
                                pump(backend, client, download_capture)
                            };
                            let upload = upload
                                .join()
                                .map_err(|_| io::Error::other("Relay thread failed"))??;
                            println!(
                                "Relay {port} finished: client_bytes={upload} server_bytes={}",
                                result?
                            );
                            Ok(())
                        })();
                        if let Err(e) = result {
                            eprintln!("Relay port {port}: {e}");
                        }
                        count.fetch_sub(1, Ordering::SeqCst);
                    });
                }
                Ok(_) => {}
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {}
                Err(e) => return Err(e.into()),
            }
        }
        thread::sleep(Duration::from_millis(20));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn capture_is_enabled_only_by_an_explicit_one() {
        assert!(capture_enabled(Some("1")));
        for value in [None, Some("0"), Some(""), Some("false"), Some("true")] {
            assert!(!capture_enabled(value));
        }
    }
    fn pair() -> (TcpStream, TcpStream) {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let server = listener.accept().unwrap().0;
        for stream in [&client, &server] {
            stream
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            stream
                .set_write_timeout(Some(Duration::from_secs(3)))
                .unwrap();
        }
        (client, server)
    }
    #[test]
    fn account_calendar_prelude_preserves_cipher_redirect_and_existing_clock() {
        for existing in [false, true] {
            let (mut sender, input) = pair();
            let (mut receiver, output) = pair();
            let mut redirect = vec![0; 32];
            redirect[0] = 32;
            redirect[2..4].copy_from_slice(&1055_u16.to_le_bytes());
            redirect[4..8].copy_from_slice(&7_u32.to_le_bytes());
            redirect[8..12].copy_from_slice(&99_u32.to_le_bytes());
            let mut native = if existing {
                sandbox_net::telemetry::encode_unix(86400).unwrap()
            } else {
                Vec::new()
            };
            native.extend_from_slice(&redirect);
            AccountCipher::new(false).apply(&mut native);
            sender.write_all(&native).unwrap();
            sender.shutdown(Shutdown::Write).unwrap();
            let worker =
                thread::spawn(move || account_clock_pump(input, output, || Ok(0)).unwrap());
            let mut reply = Vec::new();
            receiver.read_to_end(&mut reply).unwrap();
            worker.join().unwrap();
            AccountCipher::new(false).inverse(&mut reply);
            assert_eq!(&reply[36..], redirect);
            let mut telemetry = sandbox_net::telemetry::Telemetry::default();
            let now = Instant::now();
            telemetry.time(&reply[..36], now).unwrap();
            assert_eq!(
                telemetry.snapshot().calendar(now).unwrap().day,
                if existing { 2 } else { 1 }
            );
        }
    }
    #[test]
    fn relay_forwards_complete_stream_while_bounding_private_capture() {
        let path = std::env::temp_dir().join(format!(
            "relay-capture-{}-{}.bin",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap();
        let (mut client, input) = pair();
        let (output, mut receiver) = pair();
        let worker = thread::spawn(move || pump(input, output, Some(file)).unwrap());
        let payload = (0..20000).map(|n| (n % 251) as u8).collect::<Vec<_>>();
        client.write_all(&payload).unwrap();
        client.shutdown(Shutdown::Write).unwrap();
        let mut received = Vec::new();
        receiver.read_to_end(&mut received).unwrap();
        assert_eq!(worker.join().unwrap(), 20000);
        assert_eq!(received, payload);
        assert_eq!(std::fs::read(&path).unwrap(), payload[..16384]);
        std::fs::remove_file(path).unwrap();
    }
}
