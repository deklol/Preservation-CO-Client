//! Private original-client transfer payload; intentionally separate from public source packaging.
use crate::{Result, baseline};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    ffi::OsString,
    fs,
    io::{Read, Write},
    path::Path,
};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

fn read_json(path: &Path) -> Result<Value> {
    if fs::metadata(path)?.len() > 16 * 1024 * 1024 {
        return Err("Payload metadata exceeds 16 MiB".into());
    }
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

pub fn run(args: &[OsString]) -> Result<()> {
    if args.len() != 2 {
        return Err("usage: client-tools package-lab-client <repo> <prepared-lab>".into());
    }
    let repo = Path::new(&args[0]).canonicalize()?;
    let lab = Path::new(&args[1]).canonicalize()?;
    if !lab.starts_with(repo.join("private-validation").canonicalize()?) {
        return Err("Choose a private repository-local lab".into());
    }
    let destination = lab.join("guest-client.zip");
    if destination.exists() {
        return Err("Guest payload already exists; preserve it before creating a new one".into());
    }
    let manifest = repo.join("private-validation/baselines/5065-original.json");
    let prepared = read_json(&lab.join("CLIENT-PREPARED.json"))?;
    if prepared["source_and_copy_verified"] != json!(true)
        || prepared["source_manifest"] != serde_json::to_value(baseline::identify(&manifest)?)?
    {
        return Err("Client copy provenance does not match the frozen baseline".into());
    }
    let frozen = read_json(&manifest)?;
    if frozen["schema"] != json!(1) || frozen["client_version"] != json!("5065") {
        return Err("Unsupported client baseline".into());
    }
    let files: BTreeMap<String, baseline::FileIdentity> =
        serde_json::from_value(frozen["files"].clone())?;
    if !files.contains_key("Conquer.exe") {
        return Err("Baseline lacks Conquer.exe".into());
    }
    let temporary = lab.join(format!("guest-client-{}.zip.tmp", std::process::id()));
    let mut mutations = Vec::new();
    let result = (|| -> Result<()> {
        let file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        let mut zip = ZipWriter::new(file);
        let mut buffer = [0u8; 65536];
        for (relative, expected) in &files {
            baseline::validate_name(relative)?;
            let path = lab.join("client").join(relative);
            let metadata = fs::symlink_metadata(&path)?;
            if !metadata.is_file() || metadata.file_type().is_symlink() {
                return Err("Payload input must be a regular file".into());
            }
            zip.start_file(
                relative,
                SimpleFileOptions::default()
                    .compression_method(CompressionMethod::Stored)
                    .unix_permissions(0o644),
            )?;
            let mut source = fs::File::open(&path)?;
            let before = source.metadata()?;
            let mut sha = Sha256::new();
            let mut bytes = 0u64;
            loop {
                let count = source.read(&mut buffer)?;
                if count == 0 {
                    break;
                }
                zip.write_all(&buffer[..count])?;
                sha.update(&buffer[..count]);
                bytes += count as u64;
            }
            let after = source.metadata()?;
            if bytes != before.len() || before.modified()? != after.modified()? {
                return Err("Payload input changed during packaging".into());
            }
            let hash = sha
                .finalize()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>();
            if bytes != expected.bytes || hash != expected.sha256 {
                if !matches!(relative.as_str(), "Server.dat" | "ini/GameSetUp.ini") {
                    return Err(format!("Unexpected reference modification: {relative}").into());
                }
                mutations.push(json!({"path":relative,"bytes":bytes,"sha256":hash}));
            }
        }
        let file = zip.finish()?;
        file.sync_all()?;
        fs::rename(&temporary, &destination)?;
        Ok(())
    })();
    if temporary.exists() {
        let _ = fs::remove_file(&temporary);
    }
    result?;
    let identity = baseline::identify(&destination)?;
    fs::write(
        lab.join("guest-client.json"),
        serde_json::to_vec_pretty(&json!({"schema":1,
        "archive":identity,"files":files.len(),"source_manifest":prepared["source_manifest"],
        "mutations":mutations,"source":"Verified prepared client; frozen corpus paths only",
        "local_flash_manifest_included":false,"public_source_package":false}))?,
    )?;
    println!(
        "Private guest payload: {} ({} files)",
        destination.display(),
        files.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn guest_payload_uses_only_frozen_paths_and_rejects_binary_modification() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let repo =
            std::env::temp_dir().join(format!("guest-client-{}-{nonce}", std::process::id()));
        let lab = repo.join("private-validation/lab");
        fs::create_dir_all(lab.join("client")).unwrap();
        fs::create_dir_all(repo.join("private-validation/baselines")).unwrap();
        fs::write(lab.join("client/Conquer.exe"), b"synthetic original").unwrap();
        fs::write(
            lab.join("client/Conquer.exe.manifest"),
            b"must not transfer",
        )
        .unwrap();
        let identity = baseline::identify(&lab.join("client/Conquer.exe")).unwrap();
        let manifest = repo.join("private-validation/baselines/5065-original.json");
        fs::write(
            &manifest,
            serde_json::to_vec(
                &json!({"schema":1,"client_version":"5065","files":{"Conquer.exe":identity}}),
            )
            .unwrap(),
        )
        .unwrap();
        fs::write(lab.join("CLIENT-PREPARED.json"),serde_json::to_vec(&json!({"source_and_copy_verified":true,"source_manifest":baseline::identify(&manifest).unwrap()})).unwrap()).unwrap();
        let args = [repo.clone().into_os_string(), lab.clone().into_os_string()];
        run(&args).unwrap();
        let mut zip =
            zip::ZipArchive::new(fs::File::open(lab.join("guest-client.zip")).unwrap()).unwrap();
        assert_eq!(zip.len(), 1);
        assert_eq!(zip.by_index(0).unwrap().name().unwrap(), "Conquer.exe");
        drop(zip);
        assert!(run(&args).is_err());
        fs::remove_file(lab.join("guest-client.zip")).unwrap();
        fs::write(lab.join("client/Conquer.exe"), b"modified binary").unwrap();
        assert!(run(&args).is_err());
        assert!(!lab.join("guest-client.zip").exists());
        assert!(repo.starts_with(std::env::temp_dir()));
        fs::remove_dir_all(repo).unwrap();
    }
}
