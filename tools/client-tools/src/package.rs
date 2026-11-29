use crate::Result;
use std::{
    collections::BTreeSet,
    ffi::OsString,
    fs,
    io::Write,
    path::{Component, Path, PathBuf},
};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

fn gather(root: &Path, relative: &Path, output: &mut BTreeSet<PathBuf>) -> Result<()> {
    if relative.is_absolute()
        || relative
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
    {
        return Err("Invalid source manifest path".into());
    }
    let path = root.join(relative);
    let metadata = fs::symlink_metadata(&path)?;
    if metadata.file_type().is_symlink() {
        return Err(format!(
            "Source package cannot include symlinks: {}",
            relative.display()
        )
        .into());
    }
    if metadata.is_dir() {
        for child in fs::read_dir(path)? {
            let child = child?;
            if child.file_type()?.is_dir()
                || child.path().extension().is_some_and(|extension| {
                    matches!(
                        extension.to_str(),
                        Some("rs" | "toml" | "wgsl" | "ps1" | "sh")
                    )
                })
            {
                gather(root, &relative.join(child.file_name()), output)?;
            }
        }
    } else if metadata.is_file() {
        output.insert(relative.to_owned());
    }
    Ok(())
}

pub fn run(args: &[OsString]) -> Result<()> {
    if args.len() != 1 {
        return Err("usage: client-tools package-source <repo>".into());
    }
    let root = Path::new(&args[0]).canonicalize()?;
    let manifest = fs::read_to_string(root.join("tools/source-package.txt"))?;
    let mut entries = BTreeSet::new();
    for entry in manifest
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        if matches!(
            entry.split('/').next(),
            Some("assets" | "references" | "private-validation" | "dist" | ".git" | ".vs")
        ) {
            return Err("Private/generated directory in package allowlist".into());
        }
        gather(&root, Path::new(entry.trim_end_matches('/')), &mut entries)?;
    }
    let directory = root.join("dist");
    fs::create_dir_all(&directory)?;
    let destination = directory.join("Preservation-Conquer-Skeleton-Source.zip");
    let temporary = directory.join(format!("source-{}.zip.tmp", std::process::id()));
    let result = (|| -> Result<()> {
        let output = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        let mut writer = ZipWriter::new(output);
        for path in &entries {
            let name = path
                .to_str()
                .ok_or("Non-UTF8 source path")?
                .replace('\\', "/");
            let mode = if name.starts_with("scripts/linux/") {
                0o755
            } else {
                0o644
            };
            writer.start_file(
                &name,
                SimpleFileOptions::default()
                    .compression_method(CompressionMethod::Stored)
                    .unix_permissions(mode),
            )?;
            std::io::copy(&mut fs::File::open(root.join(path))?, &mut writer)?;
        }
        let mut output = writer.finish()?;
        output.flush()?;
        output.sync_all()?;
        fs::rename(&temporary, &destination)?;
        Ok(())
    })();
    if temporary.exists() {
        let _ = fs::remove_file(&temporary);
    }
    result?;
    println!("{} ({} source files)", destination.display(), entries.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn package_roundtrip_excludes_unlisted_private_material() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("client-package-{}-{nonce}", std::process::id()));
        fs::create_dir_all(root.join("tools")).unwrap();
        fs::create_dir_all(root.join("references")).unwrap();
        fs::write(root.join("README.md"), b"public source\n").unwrap();
        fs::write(root.join("references/private.txt"), b"must stay private").unwrap();
        fs::write(root.join("tools/source-package.txt"), "README.md\n").unwrap();
        run(&[root.clone().into_os_string()]).unwrap();
        let path = root.join("dist/Preservation-Conquer-Skeleton-Source.zip");
        let first = fs::read(&path).unwrap();
        run(&[root.clone().into_os_string()]).unwrap();
        assert_eq!(fs::read(&path).unwrap(), first);
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(first)).unwrap();
        assert_eq!(zip.len(), 1);
        let mut entry = zip.by_index(0).unwrap();
        assert_eq!(entry.name().unwrap(), "README.md");
        let mut text = String::new();
        entry.read_to_string(&mut text).unwrap();
        assert_eq!(text, "public source\n");
        fs::write(root.join("tools/source-package.txt"), "references/\n").unwrap();
        assert!(run(&[root.clone().into_os_string()]).is_err());
        // The fixture is confined to this newly created temporary directory.
        assert!(root.starts_with(std::env::temp_dir()));
        fs::remove_dir_all(root).unwrap();
    }
}
