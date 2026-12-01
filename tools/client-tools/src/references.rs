use crate::Result;
use std::{
    ffi::OsString,
    fs,
    io::{Read, Write},
    path::Path,
};

const PROJECTS: &[&str] = &[
    "src/Client/FelixCo.GameClient.Scene",
    "src/Client/FelixCo.DatCryptor",
    "src/Server/FelixCo.DMapLoader",
    "src/Server/FelixCo.Core",
    "src/Client/FelixCo.Launcher.Core",
    "src/Client/FelixCo.Launcher.Hook",
    "src/Client/FelixCo.Launcher.Hook.Proxy",
    "src/Client/FelixCo.Launcher.Loader",
    "src/Client/FelixCo.Launcher.Rust",
    "tools/ClientReanalysis",
];

fn same_file(left: &Path, right: &Path) -> Result<bool> {
    if fs::metadata(left)?.len() != fs::metadata(right)?.len() {
        return Ok(false);
    }
    let (mut left, mut right) = (fs::File::open(left)?, fs::File::open(right)?);
    let (mut a, mut b) = ([0; 65536], [0; 65536]);
    loop {
        let count = left.read(&mut a)?;
        right.read_exact(&mut b[..count])?;
        if a[..count] != b[..count] {
            return Ok(false);
        }
        if count == 0 {
            return Ok(true);
        }
    }
}

fn excluded(path: &Path, sources_only: bool) -> bool {
    if !sources_only {
        return false;
    }
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    matches!(
        name.as_str(),
        ".git"
            | ".vs"
            | "bin"
            | "obj"
            | "target"
            | "node_modules"
            | "dist"
            | "testresults"
            | ".cache"
    ) || path.extension().is_some_and(|extension| {
        matches!(
            extension.to_string_lossy().to_ascii_lowercase().as_str(),
            "exe" | "dll" | "pdb" | "obj" | "lib" | "exp" | "o" | "a" | "rar" | "zip" | "7z"
        )
    })
}

pub(crate) fn copy_tree(
    source: &Path,
    destination: &Path,
    sources_only: bool,
    count: &mut u64,
) -> Result<()> {
    for ancestor in destination.ancestors() {
        match fs::symlink_metadata(ancestor) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err("Import destination contains a symlink".into());
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
    }
    if excluded(source, sources_only) {
        return Ok(());
    }
    let metadata = fs::symlink_metadata(source)?;
    if metadata.file_type().is_symlink() {
        return Err(format!(
            "Import requires a regular file/directory, not a symlink: {}",
            source.display()
        )
        .into());
    }
    if metadata.is_dir() {
        fs::create_dir_all(destination)?;
        for entry in fs::read_dir(source)? {
            let entry = entry?;
            copy_tree(
                &entry.path(),
                &destination.join(entry.file_name()),
                sources_only,
                count,
            )?;
        }
    } else if metadata.is_file() {
        if destination.exists() {
            if !same_file(source, destination)? {
                return Err(format!(
                    "Existing import differs; preserve or relocate it before reimporting: {}",
                    destination.display()
                )
                .into());
            }
        } else {
            fs::create_dir_all(destination.parent().ok_or("Invalid import destination")?)?;
            // create_new avoids overwriting a destination created concurrently.
            let mut output = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(destination)?;
            let mut input = fs::File::open(source)?;
            std::io::copy(&mut input, &mut output)?;
            output.flush()?;
        }
        *count += 1;
    } else {
        return Err("Unsupported filesystem entry in import".into());
    }
    Ok(())
}

pub fn import(args: &[OsString]) -> Result<()> {
    if args.len() != 3 {
        return Err(
            "usage: client-tools import-references <repo> <conquer-root> <felixco-root>".into(),
        );
    }
    let repo = Path::new(&args[0]).canonicalize()?;
    let conquer = Path::new(&args[1]).canonicalize()?;
    let felix = Path::new(&args[2]).canonicalize()?;
    if !repo.join("tools/client-tools/Cargo.toml").is_file() {
        return Err("Destination is not this project".into());
    }
    if repo.starts_with(&conquer)
        || repo.starts_with(&felix)
        || conquer.starts_with(&repo)
        || felix.starts_with(&repo)
    {
        return Err("Import roots must be separate from the destination repository".into());
    }
    let mut count = 0;
    copy_tree(
        &conquer.join("5065"),
        &repo.join("assets/5065"),
        false,
        &mut count,
    )?;
    println!("Imported game installation");
    copy_tree(
        &conquer.join("ZfServer"),
        &repo.join("references/conquer/TQServer"),
        false,
        &mut count,
    )?;
    copy_tree(
        &conquer.join("open source"),
        &repo.join("references/conquer/emulators"),
        true,
        &mut count,
    )?;
    copy_tree(
        &conquer.join("Loader.rar"),
        &repo.join("references/conquer/Loader.rar"),
        false,
        &mut count,
    )?;
    for project in PROJECTS {
        copy_tree(
            &felix.join(project),
            &repo.join("references/felixco").join(project),
            true,
            &mut count,
        )?;
    }
    for entry in [
        "AGENTS.md",
        ".editorconfig",
        "Directory.Build.props",
        "global.json",
        "README.md",
    ] {
        if felix.join(entry).is_file() {
            copy_tree(
                &felix.join(entry),
                &repo.join("references/felixco").join(entry),
                false,
                &mut count,
            )?;
        }
    }
    for entry in [
        "scripts/Invoke-RustLauncher.ps1",
        "scripts/Invoke-ClientReanalysis.ps1",
    ] {
        if felix.join(entry).is_file() {
            copy_tree(
                &felix.join(entry),
                &repo.join("references/felixco").join(entry),
                false,
                &mut count,
            )?;
        }
    }
    let archive = felix.join("tools/ClientReanalysis/bin/downloads/ghidra_12.2.zip");
    if archive.is_file() {
        copy_tree(
            &archive,
            &repo.join("references/tool-downloads/ghidra_12.2.zip"),
            false,
            &mut count,
        )?;
    }
    let report = format!(
        "Imported files: {count}\nOriginal source trees were not changed.\nGame/server copies include binaries. Emulator/FelixCo copies are selected source snapshots; build products and archives were excluded.\nThese are local research references, not redistributable project dependencies.\n"
    );
    fs::write(repo.join("references/IMPORT.txt"), &report)?;
    println!("{report}");
    check(&[repo.into_os_string()])
}

pub fn check(args: &[OsString]) -> Result<()> {
    if args.len() != 1 {
        return Err("usage: client-tools check-references <repo>".into());
    }
    let repo = Path::new(&args[0]);
    let mut missing = Vec::new();
    for entry in [
        "assets/5065/Conquer.exe",
        "assets/5065/ini/GameMap.dat",
        "assets/5065/data.wdf",
        "assets/5065/c3.wdf",
        "references/conquer/TQServer/GameServer/MsgServer.exe",
        "references/conquer/emulators",
        "references/conquer/Loader.rar",
    ] {
        if !repo.join(entry).exists() {
            missing.push(entry.to_owned());
        }
    }
    for entry in PROJECTS {
        let relative = format!("references/felixco/{entry}");
        if !repo.join(&relative).is_dir() {
            missing.push(relative);
        }
    }
    if !missing.is_empty() {
        return Err(format!(
            "Missing repository-local references:\n{}",
            missing.join("\n")
        )
        .into());
    }
    println!("All required reference locations are inside the repository");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_filter_keeps_licenses_and_code_but_excludes_build_outputs() {
        for path in [
            "src/reader.rs",
            "third_party/LICENSE",
            "Cargo.lock",
            "Dockerfile",
        ] {
            assert!(!excluded(Path::new(path), true));
        }
        for path in ["bin", "obj", ".git", "target", "old.rar", "hook.dll"] {
            assert!(excluded(Path::new(path), true));
        }
        assert!(!excluded(Path::new("Conquer.exe"), false));
    }
}
