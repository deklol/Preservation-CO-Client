//! Reproducible identities for a quiescent reference installation; no game data is exported.
use crate::Result;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    ffi::OsString,
    fs,
    io::{Read, Write},
    path::Path,
};

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FileIdentity {
    pub(crate) bytes: u64,
    pub(crate) sha256: String,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Baseline {
    schema: u32,
    client_version: String,
    files: BTreeMap<String, FileIdentity>,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub(crate) fn identify(path: &Path) -> Result<FileIdentity> {
    let mut file = fs::File::open(path)?;
    let before = file.metadata()?;
    let mut digest = Sha256::new();
    let mut buffer = [0; 65536];
    let mut bytes = 0;
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        bytes += count as u64;
        digest.update(&buffer[..count]);
    }
    let after = file.metadata()?;
    if bytes != before.len()
        || before.len() != after.len()
        || before.modified()? != after.modified()?
    {
        return Err(format!("Reference changed while hashing: {}", path.display()).into());
    }
    Ok(FileIdentity {
        bytes,
        sha256: hex(&digest.finalize()),
    })
}

pub(crate) fn collect(
    root: &Path,
    directory: &Path,
    files: &mut BTreeMap<String, FileIdentity>,
) -> Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_symlink() {
            return Err(format!("Reference contains a symlink: {}", path.display()).into());
        }
        if kind.is_dir() {
            collect(root, &path, files)?;
        } else if kind.is_file() {
            let relative = path.strip_prefix(root)?;
            let name = relative
                .to_str()
                .ok_or("Reference path is not UTF-8")?
                .replace('\\', "/");
            validate_name(&name)?;
            if files.insert(name, identify(&path)?).is_some() {
                return Err("Duplicate reference path".into());
            }
        } else {
            return Err("Reference contains a non-regular filesystem entry".into());
        }
    }
    Ok(())
}

pub(crate) fn validate_name(name: &str) -> Result<()> {
    if name.contains(['\\', ':', '\n', '\r', '\t'])
        || name.split('/').any(|part| matches!(part, "" | "." | ".."))
    {
        return Err("Invalid baseline relative path".into());
    }
    Ok(())
}

fn scan(root: &Path) -> Result<Baseline> {
    let version = root.join("version.dat");
    if fs::metadata(&version)?.len() > 32 {
        return Err("Unexpected version.dat size".into());
    }
    if fs::read_to_string(version)?.trim() != "5065" {
        return Err("Reference must identify itself as version 5065".into());
    }
    let mut files = BTreeMap::new();
    collect(root, root, &mut files)?;
    for required in [
        "Conquer.exe",
        "Net.dll",
        "version.dat",
        "data.wdf",
        "c3.wdf",
        "ini/GameMap.dat",
    ] {
        if !files.contains_key(required) {
            return Err(format!("Missing required 5065 reference file: {required}").into());
        }
    }
    Ok(Baseline {
        schema: 1,
        client_version: "5065".into(),
        files,
    })
}

fn paths(args: &[OsString]) -> Result<(&Path, &Path)> {
    if args.len() != 2 {
        return Err("usage: client-tools reference-snapshot|reference-verify <installation> <manifest.json>".into());
    }
    Ok((Path::new(&args[0]), Path::new(&args[1])))
}

fn report(baseline: &Baseline, encoded: &[u8]) {
    println!(
        "5065 reference: {} files, {} bytes; manifest SHA256 {}",
        baseline.files.len(),
        baseline.files.values().map(|file| file.bytes).sum::<u64>(),
        hex(&Sha256::digest(encoded))
    );
}

pub fn snapshot(args: &[OsString]) -> Result<()> {
    let (root, output) = paths(args)?;
    let root = root.canonicalize()?;
    let parent = output
        .parent()
        .ok_or("Manifest needs a parent directory")?
        .canonicalize()?;
    if parent.starts_with(&root) {
        return Err("Store the manifest outside the reference installation".into());
    }
    if output.exists() {
        return Err("Baseline already exists; verify it or choose a new filename".into());
    }
    let baseline = scan(&root)?;
    let mut encoded = serde_json::to_vec_pretty(&baseline)?;
    encoded.push(b'\n');
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)?;
    file.write_all(&encoded)?;
    file.sync_all()?;
    report(&baseline, &encoded);
    Ok(())
}

pub fn verify(args: &[OsString]) -> Result<()> {
    let (root, input) = paths(args)?;
    if fs::metadata(input)?.len() > 16 * 1024 * 1024 {
        return Err("Baseline manifest exceeds 16 MiB".into());
    }
    let encoded = fs::read(input)?;
    let expected: Baseline = serde_json::from_slice(&encoded)?;
    if expected.schema != 1 || expected.client_version != "5065" {
        return Err("Unsupported reference baseline".into());
    }
    for (name, file) in &expected.files {
        validate_name(name)?;
        if file.sha256.len() != 64 || !file.sha256.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err("Invalid SHA256 in baseline".into());
        }
    }
    let actual = scan(&root.canonicalize()?)?;
    let mut differences = 0;
    for (name, identity) in &expected.files {
        let status = match actual.files.get(name) {
            None => Some("missing"),
            Some(found) if found != identity => Some("changed"),
            _ => None,
        };
        if let Some(status) = status {
            differences += 1;
            eprintln!("{status}: {name}");
        }
    }
    for name in actual
        .files
        .keys()
        .filter(|name| !expected.files.contains_key(*name))
    {
        differences += 1;
        eprintln!("added: {name}");
    }
    if differences != 0 {
        return Err(format!("Reference baseline mismatch: {differences} files").into());
    }
    report(&actual, &encoded);
    println!("Reference baseline verified (no missing, changed or added files)");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_content_and_membership_changes_and_preserves_existing_baseline() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let temp = std::env::temp_dir().join(format!("reference-{}-{nonce}", std::process::id()));
        let root = temp.join("installation");
        fs::create_dir_all(root.join("ini")).unwrap();
        for path in [
            "Conquer.exe",
            "Net.dll",
            "data.wdf",
            "c3.wdf",
            "ini/GameMap.dat",
        ] {
            fs::write(root.join(path), b"abc").unwrap();
        }
        fs::write(root.join("version.dat"), b"5065").unwrap();
        let args = [
            root.clone().into_os_string(),
            temp.join("baseline.json").into_os_string(),
        ];
        snapshot(&args).unwrap();
        verify(&args).unwrap();
        assert!(snapshot(&args).is_err());
        assert_eq!(
            identify(&root.join("Conquer.exe")).unwrap().sha256,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        fs::write(root.join("Conquer.exe"), b"abd").unwrap();
        assert!(verify(&args).is_err());
        fs::write(root.join("Conquer.exe"), b"abc").unwrap();
        fs::write(root.join("extra.txt"), b"extra").unwrap();
        assert!(verify(&args).is_err());
        fs::remove_file(root.join("extra.txt")).unwrap();
        fs::remove_file(root.join("Net.dll")).unwrap();
        assert!(verify(&args).is_err());
        assert!(temp.starts_with(std::env::temp_dir()));
        fs::remove_dir_all(temp).unwrap();
    }

    #[test]
    fn rejects_nonportable_or_escaping_manifest_names() {
        for name in [
            "../file", "/file", "C:/file", "a\\b", "a//b", "a/./b", "a\nb",
        ] {
            assert!(validate_name(name).is_err(), "{name}");
        }
        assert!(validate_name("ini/GameMap.dat").is_ok());
    }
}
