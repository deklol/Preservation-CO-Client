//! One-use authenticated snapshot receiver, restricted to the prepared host-only VM.
use crate::Result;
use sha2::{Digest, Sha256};
use std::{
    ffi::OsString,
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::{Ipv4Addr, TcpListener},
    path::Path,
    time::{Duration, Instant},
};

fn line(reader: &mut impl BufRead) -> Result<String> {
    let mut bytes = Vec::new();
    let n = reader.take(257).read_until(b'\n', &mut bytes)?;
    if n == 0 || n > 256 || bytes.last() != Some(&b'\n') {
        return Err("Invalid snapshot protocol line".into());
    }
    bytes.pop();
    Ok(String::from_utf8(bytes)?)
}

pub fn receive(args: &[OsString]) -> Result<()> {
    if args.len() != 3 {
        return Err("receive-vm-export <repo> <64-hex-token> <new-archive.zip>".into());
    }
    let root = fs::canonicalize(Path::new(&args[0]).join("private-validation"))?;
    let token = args[1].to_str().ok_or("Invalid token")?;
    if token.len() != 64 || !token.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Expected 256-bit hex token".into());
    }
    let output = Path::new(&args[2]);
    let parent = fs::canonicalize(output.parent().ok_or("Missing output parent")?)?;
    if !parent.starts_with(&root)
        || output.exists()
        || output.extension().is_none_or(|s| s != "zip")
    {
        return Err("Use a new private-validation ZIP path".into());
    }
    let listener = TcpListener::bind((Ipv4Addr::new(10, 50, 65, 1), 9866))?;
    listener.set_nonblocking(true)?;
    println!("Waiting for one authenticated export from 10.50.65.2 on private port 9866");
    let deadline = Instant::now() + Duration::from_secs(1800);
    let (socket, peer) = loop {
        match listener.accept() {
            Ok((socket, peer)) if peer.ip() == Ipv4Addr::new(10, 50, 65, 2) => {
                break (socket, peer);
            }
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(e) => return Err(e.into()),
        }
        if Instant::now() > deadline {
            return Err("VM export connection timed out".into());
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    // Winsock may inherit non-blocking mode from the listening socket.
    socket.set_nonblocking(false)?;
    socket.set_read_timeout(Some(Duration::from_secs(120)))?;
    socket.set_write_timeout(Some(Duration::from_secs(10)))?;
    let mut reader = BufReader::new(socket);
    if line(&mut reader)? != "NATIVE-SNAPSHOT1" || line(&mut reader)? != token {
        return Err("Snapshot authentication failed".into());
    }
    let size = line(&mut reader)?.parse::<u64>()?;
    let expected = line(&mut reader)?;
    if !(22..=1024 * 1024 * 1024).contains(&size)
        || expected.len() != 64
        || !expected.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err("Invalid snapshot length or digest".into());
    }
    let temporary = output.with_extension("zip.partial");
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    let mut digest = Sha256::new();
    let mut remaining = size;
    let mut buffer = [0u8; 65536];
    while remaining > 0 {
        let limit = buffer.len().min(remaining as usize);
        let count = reader.read(&mut buffer[..limit])?;
        if count == 0 {
            return Err("Truncated VM export".into());
        }
        digest.update(&buffer[..count]);
        file.write_all(&buffer[..count])?;
        remaining -= count as u64;
    }
    file.sync_all()?;
    drop(file);
    let actual = format!("{:x}", digest.finalize());
    if actual != expected {
        return Err("VM export digest mismatch".into());
    }
    // Same-directory create-new copy prevents replacing an existing baseline.
    let mut final_file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)?;
    std::io::copy(&mut fs::File::open(&temporary)?, &mut final_file)?;
    final_file.sync_all()?;
    drop(final_file);
    fs::remove_file(temporary)?;
    fs::write(
        output.with_extension("receipt.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"schema":1,"bytes":size,"sha256":actual,"peer":peer.ip().to_string(),"authenticated":true}),
        )?,
    )?;
    reader
        .get_mut()
        .write_all(format!("OK {actual}\n").as_bytes())?;
    println!("Verified {size} snapshot bytes; SHA-256 {actual}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn protocol_lines_are_bounded_and_require_termination() {
        assert_eq!(line(&mut &b"hello\n"[..]).unwrap(), "hello");
        assert!(line(&mut &b"unterminated"[..]).is_err());
        let mut huge = vec![b'a'; 256];
        huge.push(b'\n');
        assert!(line(&mut huge.as_slice()).is_err());
    }
}
