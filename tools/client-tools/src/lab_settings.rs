//! Explicit Linux/Wine private lab launcher. Applies the already-authorized
//! punishment-off data flag to its own child, never a discovered host process.
use crate::Result;
use std::ffi::OsString;

#[cfg(target_os = "linux")]
pub fn run(args: &[OsString]) -> Result<()> {
    use sha2::{Digest, Sha256};
    use std::{
        fs, io,
        os::unix::fs::FileExt,
        path::Path,
        process::{Child, Command},
        thread,
        time::{Duration, Instant},
    };
    if args.len() != 1
        || std::env::var("CONQUER_LAB_NATIVE_SETTINGS").as_deref() != Ok("punishment-off")
    {
        return Err("lab-native-game <new-report> requires the explicit private container punishment-off profile".into());
    }
    let root = Path::new("/tmp/server/GameServer");
    if !Path::new("/lab/PREPARED.json").is_file() || !root.is_dir() {
        return Err("Prepared private lab required".into());
    }
    let exe = root.join("MsgServer.exe");
    let digest = format!("{:x}", Sha256::digest(fs::read(&exe)?));
    if digest != "38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351" {
        return Err("Native server identity differs from the reviewed punishment profile".into());
    }
    let report = Path::new(&args[0]);
    let parent = report
        .parent()
        .ok_or("Missing lab evidence directory")?
        .canonicalize()?;
    if !parent.starts_with("/lab/logs") || report.exists() {
        return Err("Use a new /lab/logs report".into());
    }
    struct Owned(Child);
    impl Drop for Owned {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let mut child = Owned(Command::new("wine").arg(&exe).current_dir(root).spawn()?);
    let pid = child.0.id();
    let address = 0x004f74e7_u64;
    let deadline = Instant::now() + Duration::from_secs(180);
    let previous = loop {
        if let Some(status) = child.0.try_wait()? {
            return Err(format!("Native server exited before settings: {status}").into());
        }
        let maps = fs::read_to_string(format!("/proc/{pid}/maps"))?;
        let image = maps
            .lines()
            .any(|line| line.starts_with("00400000-") && line.ends_with("MsgServer.exe"));
        let writable = maps.lines().any(|line| {
            let mut columns = line.split_whitespace();
            let Some((start, end)) = columns.next().and_then(|s| s.split_once('-')) else {
                return false;
            };
            let range = u64::from_str_radix(start, 16)
                .ok()
                .zip(u64::from_str_radix(end, 16).ok());
            let permissions = columns.next().unwrap_or("");
            range.is_some_and(|(start, end)| address >= start && address < end)
                && permissions.starts_with("rw")
        });
        let ready = fs::read_to_string("/proc/net/tcp")?.lines().any(|line| {
            let columns: Vec<_> = line.split_whitespace().collect();
            columns
                .get(1)
                .is_some_and(|address| address.ends_with(":16B8"))
                && columns.get(3) == Some(&"0A")
        });
        if image && writable && ready {
            let memory = fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(format!("/proc/{pid}/mem"))?;
            let mut flag = [255];
            if memory.read_at(&mut flag, address)? != 1 || ![0, 1].contains(&flag[0]) {
                return Err("Unexpected native punishment flag".into());
            }
            let previous = flag[0];
            if memory.write_at(&[0], address)? != 1
                || memory.read_at(&mut flag, address)? != 1
                || flag[0] != 0
            {
                return Err("Native punishment read-back failed".into());
            }
            break previous;
        }
        if Instant::now() >= deadline {
            return Err(
                "Owned native process did not expose the reviewed image/data mapping".into(),
            );
        }
        thread::sleep(Duration::from_millis(20));
    };
    serde_json::to_writer_pretty(
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(report)?,
        &serde_json::json!({"schema":1,"ownedChildOnly":true,"pid":pid,"binarySha256":digest,"imageBase":"0x400000","flagRva":"0xf74e7","before":previous,"after":0,"executableUnchanged":true}),
    )?;
    println!("Native private-lab punishment verified OFF for owned process {pid}");
    let status = child.0.wait()?;
    if !status.success() {
        return Err(io::Error::other(format!("Native game exited: {status}")).into());
    }
    Ok(())
}
#[cfg(not(target_os = "linux"))]
pub fn run(_args: &[OsString]) -> Result<()> {
    Err("lab-native-game is only for the explicit Linux/Wine private container; use the documented VM helper on Windows".into())
}
