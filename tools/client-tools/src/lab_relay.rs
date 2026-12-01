//! Short-lived two-port relay scoped to one private guest, never a general proxy.
use crate::Result;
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
                        && std::env::var_os("LAB_CAPTURE_GAME").is_some()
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
                                                    "/evidence/game-{index:03}-{direction}.bin"
                                                ))?,
                                        ))
                                    } else {
                                        Ok(None)
                                    }
                                };
                            let upload_capture = open_capture("client")?;
                            let download_capture = open_capture("server")?;
                            let upload = thread::spawn(move || pump(a, b, upload_capture));
                            let result = pump(backend, client, download_capture);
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
