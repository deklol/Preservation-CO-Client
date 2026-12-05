//! Verify classic DAT compatibility without exporting proprietary table contents.
use sandbox_data::dat;
use std::{error::Error, path::PathBuf};

pub fn run(args: &[std::ffi::OsString]) -> Result<(), Box<dyn Error>> {
    let mut args = args.iter();
    let root = PathBuf::from(args.next().ok_or("usage: audit_dat <installation>")?);
    if args.next().is_some() {
        return Err("usage: audit_dat <installation>".into());
    }
    for (path, expected_header) in [
        ("ini/itemtype.dat", b"Amount=".as_slice()),
        ("ini/Monster.dat", b"[GuildBeast]".as_slice()),
    ] {
        let original = std::fs::read(root.join(path))?;
        let mut plain = original.clone();
        dat::decrypt(&mut plain, 0);
        if !plain.starts_with(expected_header) {
            return Err(
                format!("{path}: supplied 5065 header did not match after decryption").into(),
            );
        }
        let lines = plain.split(|byte| *byte == b'\n').count();
        dat::encrypt(&mut plain, 0);
        if plain != original {
            return Err(format!("{path}: byte-exact roundtrip failed").into());
        }
        println!(
            "{path}: classic DAT header OK, {} bytes, {lines} lines, byte-exact roundtrip OK",
            original.len()
        );
    }
    let experience = std::fs::read(root.join("ini/LevExp.dat"))?;
    let experience = sandbox_data::experience::Table::parse(&experience)?;
    println!(
        "ini/LevExp.dat: seeded native codec, {} sequential levels with terminal cap",
        experience.level_count()
    );
    let servers = std::fs::read(root.join("Server.dat"))?;
    if !servers.starts_with(b"[Header]") {
        return Err("Server.dat does not match the supplied plaintext 5065 profile".into());
    }
    println!("Server.dat: plaintext INI header; do not use the 5721 RSA/gzip codec");
    Ok(())
}
