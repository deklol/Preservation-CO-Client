//! Static identity and explicit preparation of disposable legacy-server copies.
use crate::{Result, baseline, references};
use serde_json::{Value, json};
use std::{collections::BTreeMap, ffi::OsString, fs, path::Path};

fn u32_at(bytes: &[u8], offset: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(
        bytes
            .get(offset..offset.checked_add(4).ok_or("PE offset overflow")?)
            .ok_or("Truncated PE data")?
            .try_into()?,
    ))
}

fn pe_identity(bytes: &[u8]) -> Result<Value> {
    if bytes.get(..2) != Some(b"MZ") {
        return Err("Not a DOS/PE executable".into());
    }
    let offset = u32_at(bytes, 60)? as usize;
    if bytes.get(offset..offset.checked_add(4).ok_or("PE offset overflow")?) != Some(b"PE\0\0") {
        return Err("Invalid PE signature".into());
    }
    let machine = u32_at(bytes, offset.checked_add(4).ok_or("PE offset overflow")?)? & 0xffff;
    let versions = bytes
        .windows(16)
        .filter(|window| window[..4] == [0xbd, 0x04, 0xef, 0xfe])
        .map(|window| {
            let high = u32::from_le_bytes(window[8..12].try_into().unwrap());
            let low = u32::from_le_bytes(window[12..16].try_into().unwrap());
            [high >> 16, high & 0xffff, low >> 16, low & 0xffff]
        })
        .collect::<Vec<_>>();
    Ok(json!({"machine": machine, "fixed_version_signature_candidates": versions}))
}

fn inspect_root(root: &Path) -> Result<Value> {
    let mut binaries = BTreeMap::new();
    for relative in [
        "GameServer/MsgServer.exe",
        "GameServer/NpcServer.exe",
        "GameServer/DB.dll",
        "GameServer/libmySQL.dll",
        "AccServer/TQAccServer.exe",
        "AccServer/TQAccServer.dll",
        "MYSQL/bin/mysqld-nt.exe",
    ] {
        let path = root.join(relative);
        if fs::metadata(&path)?.len() > 32 * 1024 * 1024 {
            return Err("Unexpected server binary size".into());
        }
        let bytes = fs::read(&path)?;
        let mut info = pe_identity(&bytes)?;
        info["identity"] = serde_json::to_value(baseline::identify(&path)?)?;
        if relative.ends_with("mysqld-nt.exe") {
            info["contains_mysql_4_0_17_build_path"] =
                json!(bytes.windows(12).any(|window| window == b"mysql-4.0.17"));
        }
        binaries.insert(relative, info);
    }
    let runtime_path = root.join("AccServer/TQAccServer.runtimeconfig.json");
    if fs::metadata(&runtime_path)?.len() > 65536 {
        return Err("Unexpected runtime configuration size".into());
    }
    let runtime: Value = serde_json::from_slice(&fs::read(runtime_path)?)?;
    let tables = fs::read_dir(root.join("MYSQL/data/cq"))?
        .collect::<std::io::Result<Vec<_>>>()?
        .iter()
        .filter(|entry| {
            entry
                .path()
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("frm"))
        })
        .count();
    Ok(
        json!({"schema":1, "binaries":binaries, "account_runtime":runtime["runtimeOptions"],
        "account_server_provenance":"Supplied managed emulated account replacement; not the original native TQ account server",
        "cq_table_definitions":tables, "client_patch_compatibility":"unverified", "live_session_verified":false}),
    )
}

pub fn inspect(args: &[OsString]) -> Result<()> {
    if args.len() != 1 {
        return Err("usage: client-tools inspect-server <repo>".into());
    }
    let root = Path::new(&args[0]).join("references/conquer/TQServer");
    println!("{}", serde_json::to_string_pretty(&inspect_root(&root)?)?);
    Ok(())
}

// Preserve legacy encoding/comments and line endings while changing explicit ASCII values.
fn patch_ini(input: &[u8], replacements: &[(&str, &str, &str)]) -> Result<Vec<u8>> {
    let mut section = String::new();
    let mut found = vec![0; replacements.len()];
    let mut output = Vec::new();
    for line in input.split_inclusive(|byte| *byte == b'\n') {
        let text = String::from_utf8_lossy(line);
        let trimmed = text.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            section = trimmed[1..trimmed.len() - 1].to_owned();
        }
        let key = trimmed.split_once('=').map(|(key, _)| key.trim());
        let replacement = replacements
            .iter()
            .enumerate()
            .find(|(_, (target, name, _))| {
                section.eq_ignore_ascii_case(target)
                    && key.is_some_and(|key| key.eq_ignore_ascii_case(name))
            });
        if let Some((index, (_, _, value))) = replacement {
            found[index] += 1;
            let equals = line.iter().position(|byte| *byte == b'=').unwrap();
            output.extend_from_slice(&line[..=equals]);
            output.extend_from_slice(value.as_bytes());
            if line.ends_with(b"\r\n") {
                output.extend_from_slice(b"\r\n");
            } else if line.ends_with(b"\n") {
                output.push(b'\n');
            }
        } else {
            output.extend_from_slice(line);
        }
    }
    if found.iter().any(|count| *count != 1) {
        return Err("Missing or duplicate lab configuration key".into());
    }
    Ok(output)
}

pub fn prepare(args: &[OsString]) -> Result<()> {
    if !(args.len() == 2 || args.len() == 3 && args[2] == "--original-db") {
        return Err(
            "usage: client-tools prepare-server-lab <repo> <new-lab-directory> [--original-db]"
                .into(),
        );
    }
    let repo = Path::new(&args[0]).canonicalize()?;
    let output = Path::new(&args[1]);
    let private = repo.join("private-validation").canonicalize()?;
    let parent = output
        .parent()
        .ok_or("Lab requires a parent directory")?
        .canonicalize()?;
    if !parent.starts_with(&private) || output.exists() {
        return Err("Choose a new lab directory inside private-validation".into());
    }
    let source = repo.join("references/conquer/TQServer");
    let report = inspect_root(&source)?;
    fs::create_dir(output)?;
    let server = output.join("server");
    let mut count = 0;
    references::copy_tree(&source, &server, false, &mut count)?;
    let (mut original, mut copied) = (BTreeMap::new(), BTreeMap::new());
    baseline::collect(&source, &source, &mut original)?;
    baseline::collect(&server, &server, &mut copied)?;
    if original != copied {
        return Err(
            "Server copy failed byte-exact verification; keep partial lab for inspection".into(),
        );
    }
    fs::write(
        output.join("source-manifest.json"),
        serde_json::to_vec_pretty(&original)?,
    )?;
    fs::write(
        output.join("server-inspection.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    for (path, replacements) in [
        (
            "GameServer/shell.ini",
            vec![
                ("Database", "DB_IP", "127.0.0.1"),
                ("Database", "DB_USER", "root"),
                ("Database", "DB_PW", "lab-only"),
                ("AccountServer", "ACCOUNT_IP", "127.0.0.1"),
                ("AccountServer", "ACCOUNT_PORT", "9865"),
                ("AccountServer", "SERVERNAME", "Lab5065"),
                ("AccountServer", "LOGINNAME", "test"),
                ("AccountServer", "PASSWORD", "test"),
                ("InternetPort", "MASTER_IP", "127.0.0.1"),
                ("InternetPort", "MASTER_PORT", "8653"),
            ],
        ),
        (
            "GameServer/config.ini",
            vec![
                ("GameServer", "GAMESERVER_IP", "127.0.0.1"),
                ("GameServer", "GAMESERVER_PORT", "5816"),
                ("Database", "DBServer", "127.0.0.1"),
                ("Database", "LoginName", "root"),
                ("Database", "Password", "lab-only"),
            ],
        ),
    ] {
        let path = server.join(path);
        fs::write(&path, patch_ini(&fs::read(&path)?, &replacements)?)?;
    }
    let config = server.join("AccServer/config.json");
    let mut account: Value = serde_json::from_slice(&fs::read(&config)?)?;
    for key in ["IPCIP", "AuthIP", "GameIP"] {
        account[key] = json!("127.0.0.1");
    }
    account["ServerName"] = json!("Lab5065");
    account["LogPath"] = json!("/tmp/account-logs");
    fs::write(config, serde_json::to_vec_pretty(&account)?)?;
    fs::write(
        output.join("PREPARED.json"),
        serde_json::to_vec_pretty(&json!({"schema":1,
        "source_files":count, "source_bytes":original.values().map(|file| file.bytes).sum::<u64>(),
        "network":"none", "mutated_configs":["GameServer/shell.ini","GameServer/config.ini","AccServer/config.json"],
        "database_mode":"Bundled MySQL, skip-grant-tables, no external network; private recovery lab only",
        "account_runtime_override":".NET 8 Major roll-forward under Linux; interoperability unverified",
        "source_copy_verified":true, "live_session_verified":false}))?,
    )?;
    if args.len() == 2 && repo.join("server/baseline/manifest.json").is_file() {
        crate::server_baseline::apply(&repo, output)?;
    }
    println!(
        "Prepared {count} byte-verified base files in {}; SQL/configuration overrides are recorded in PREPARED.json",
        output.display()
    );
    Ok(())
}

fn client_address(value: Option<&OsString>) -> Result<std::net::Ipv4Addr> {
    let Some(value) = value else {
        return Ok(std::net::Ipv4Addr::LOCALHOST);
    };
    let address: std::net::Ipv4Addr = value.to_str().ok_or("Invalid endpoint text")?.parse()?;
    if !address.is_private() {
        return Err("Interactive lab endpoint must be an RFC1918 private IPv4 address; original client rejects loopback".into());
    }
    Ok(address)
}

fn lab_server_list(input: &[u8], address: std::net::Ipv4Addr) -> Result<(Vec<u8>, Value)> {
    use sandbox_data::ini::SectionCatalog;
    if input.len() > 2 * 1024 * 1024 {
        return Err("Server.dat exceeds lab input limit".into());
    }
    let catalog = SectionCatalog::parse(input);
    if !catalog.diagnostics().is_empty() {
        return Err("Malformed Server.dat".into());
    }
    let header = catalog
        .section("Header")
        .ok_or("Missing Server.dat Header")?;
    let groups = header
        .first("GroupAmount")
        .ok_or("Missing GroupAmount")?
        .parse::<usize>()?;
    if !(1..=128).contains(&groups) || catalog.sections_named("Header").count() != 1 {
        return Err("Invalid/duplicate Server.dat Header".into());
    }
    let mut replacements = Vec::new();
    let mut inventory = Vec::new();
    let endpoint = address.to_string();
    for group in 1..=groups {
        let section_name = format!("Group{group}");
        let movie = header.first(&section_name).ok_or("Missing group movie")?;
        let section = catalog
            .section(&section_name)
            .ok_or("Missing server group")?;
        if catalog.sections_named(&section_name).count() != 1 {
            return Err("Duplicate server group".into());
        }
        let amount = section
            .first("ServerAmount")
            .ok_or("Missing ServerAmount")?
            .parse::<usize>()?;
        if !(1..=256).contains(&amount) {
            return Err("Invalid ServerAmount".into());
        }
        for server in 1..=amount {
            for (key, value) in [
                (format!("Ip{server}"), endpoint.as_str()),
                (format!("Port{server}"), "9958"),
            ] {
                replacements.push((section_name.clone(), key, value.to_owned()));
            }
            if section.first(&format!("Server{server}")).is_none()
                || section.first(&format!("ServerName{server}")).is_none()
            {
                return Err("Missing server display/wire name".into());
            }
        }
        inventory.push(json!({"index":group, "movie":movie, "servers":amount}));
    }
    // Keep counts, group ordering, SWFs, hints, pictures and all other labels.
    // Only the first test entry is explicitly relabeled for the lab account service.
    for key in ["Server1", "ServerName1"] {
        replacements.push(("Group1".into(), key.into(), "Lab5065".into()));
    }
    let refs = replacements
        .iter()
        .map(|(section, key, value)| (section.as_str(), key.as_str(), value.as_str()))
        .collect::<Vec<_>>();
    let output = patch_ini(input, &refs)?;
    Ok((
        output,
        json!({"groups":inventory,"test_entry":{"group":1,"server":1,"name":"Lab5065"},
        "hierarchy_preserved":true,"endpoint":endpoint,
        "all_declared_endpoints_redirected_to_loopback":address.is_loopback(),
        "original_client_loopback_rejected":address.is_loopback(),
        "live_session_verified":false}),
    ))
}

pub fn configure_client(args: &[OsString]) -> Result<()> {
    if !(2..=3).contains(&args.len()) {
        return Err(
            "usage: client-tools configure-lab-client <repo> <prepared-lab-directory> [private-ipv4]".into(),
        );
    }
    let address = client_address(args.get(2))?;
    let repo = Path::new(&args[0]).canonicalize()?;
    let lab = Path::new(&args[1]).canonicalize()?;
    if !lab.starts_with(repo.join("private-validation").canonicalize()?)
        || !lab.join("CLIENT-PREPARED.json").is_file()
    {
        return Err("Choose an already verified client lab inside private-validation".into());
    }
    let manifest = repo.join("private-validation/baselines/5065-original.json");
    if fs::metadata(&manifest)?.len() > 16 * 1024 * 1024 {
        return Err("Manifest too large".into());
    }
    let baseline: Value = serde_json::from_slice(&fs::read(&manifest)?)?;
    let mut record: Value = serde_json::from_slice(&fs::read(lab.join("CLIENT-PREPARED.json"))?)?;
    if record["source_and_copy_verified"] != json!(true)
        || record["source_manifest"] != serde_json::to_value(baseline::identify(&manifest)?)?
    {
        return Err("Client copy provenance does not match the frozen baseline".into());
    }
    let source = repo.join("assets/5065/Server.dat");
    if serde_json::to_value(baseline::identify(&source)?)? != baseline["files"]["Server.dat"] {
        return Err("Original Server.dat differs from the frozen baseline".into());
    }
    let (bytes, inventory) = lab_server_list(&fs::read(source)?, address)?;
    fs::write(lab.join("client/Server.dat"), bytes)?;
    record["server_catalog"] = inventory;
    fs::write(
        lab.join("CLIENT-PREPARED.json"),
        serde_json::to_vec_pretty(&record)?,
    )?;
    println!(
        "Preserved all Server.dat groups/servers; redirected endpoints and labeled Group1/Server1 Lab5065"
    );
    if address.is_loopback() {
        println!(
            "Startup-only profile: original client rejects 127.x.x.x at login. Configure a reachable isolated private endpoint before an interactive test."
        );
    }
    Ok(())
}

pub fn prepare_client(args: &[OsString]) -> Result<()> {
    if args.len() != 2 {
        return Err(
            "usage: client-tools prepare-lab-client <repo> <prepared-lab-directory>".into(),
        );
    }
    let repo = Path::new(&args[0]).canonicalize()?;
    let lab = Path::new(&args[1]).canonicalize()?;
    if !lab.starts_with(repo.join("private-validation").canonicalize()?)
        || !lab.join("PREPARED.json").is_file()
    {
        return Err("Choose a prepared server lab inside private-validation".into());
    }
    let client = lab.join("client");
    if client.exists() {
        return Err("Client working copy already exists; choose another lab".into());
    }
    let source = repo.join("assets/5065");
    let manifest = repo.join("private-validation/baselines/5065-original.json");
    baseline::verify(&[
        source.clone().into_os_string(),
        manifest.clone().into_os_string(),
    ])?;
    let mut count = 0;
    references::copy_tree(&source, &client, false, &mut count)?;
    baseline::verify(&[
        client.clone().into_os_string(),
        manifest.clone().into_os_string(),
    ])?;
    fs::write(
        lab.join("CLIENT-PREPARED.json"),
        serde_json::to_vec_pretty(&json!({"schema":1,
        "source_manifest":baseline::identify(&manifest)?, "copied_files":count,
        "source_and_copy_verified":true, "mutated_configs":["Server.dat"],
        "loader_used":false, "original_client_login_verified":false}))?,
    )?;
    configure_client(args)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lab_catalog_preserves_hierarchy_and_art_while_confining_endpoints() {
        let input=b"[Header]\r\nGroupAmount=2\r\nGroup1=One.swf\r\nGroup2=Two.swf\r\n[Group1]\r\nServerAmount=2\r\nServer1=First\r\nServerName1=First\r\nIp1=192.0.2.1\r\nPort1=9958\r\nPic1=server1.swf\r\nServer2=Second\r\nServerName2=Second\r\nIp2=192.0.2.2\r\nPort2=9958\r\n[Group2]\r\nServerAmount=1\r\nServer1=Third\r\nServerName1=Third\r\nIp1=192.0.2.3\r\nPort1=9958\r\n";
        let (output, inventory) = lab_server_list(input, std::net::Ipv4Addr::LOCALHOST).unwrap();
        let text = String::from_utf8(output).unwrap();
        assert!(text.contains("GroupAmount=2\r\nGroup1=One.swf\r\nGroup2=Two.swf"));
        assert!(text.contains("ServerAmount=2"));
        assert!(text.contains("Pic1=server1.swf"));
        assert!(text.contains("Server2=Second"));
        assert!(text.contains("Server1=Third"));
        assert_eq!(text.matches("127.0.0.1").count(), 3);
        assert!(!text.contains("192.0.2."));
        assert_eq!(inventory["groups"].as_array().unwrap().len(), 2);
        assert_eq!(inventory["original_client_loopback_rejected"], true);
        let (private, inventory) = lab_server_list(input, "10.50.65.2".parse().unwrap()).unwrap();
        assert_eq!(
            String::from_utf8(private)
                .unwrap()
                .matches("10.50.65.2")
                .count(),
            3
        );
        assert_eq!(
            inventory["all_declared_endpoints_redirected_to_loopback"],
            false
        );
        assert!(
            lab_server_list(b"[Header]\nGroupAmount=2\n", std::net::Ipv4Addr::LOCALHOST).is_err()
        );
    }
    #[test]
    fn interactive_client_endpoint_is_explicit_and_private() {
        assert!(client_address(None).unwrap().is_loopback());
        for address in ["10.50.65.2", "172.16.0.2", "192.168.65.2"] {
            assert!(
                client_address(Some(&OsString::from(address)))
                    .unwrap()
                    .is_private()
            );
        }
        for address in [
            "127.0.0.1",
            "127.2.3.4",
            "8.8.8.8",
            "0.0.0.0",
            "255.255.255.255",
            "::1",
            "invalid",
        ] {
            assert!(client_address(Some(&OsString::from(address))).is_err());
        }
    }
    #[test]
    fn ini_rewrite_preserves_legacy_bytes_and_requires_unique_keys() {
        let input = b";\xff\xfe legacy\r\n[Database]\r\nDB_IP =old\r\nOther=unchanged\r\n";
        let expected = b";\xff\xfe legacy\r\n[Database]\r\nDB_IP =127.0.0.1\r\nOther=unchanged\r\n";
        assert_eq!(
            patch_ini(input, &[("Database", "DB_IP", "127.0.0.1")]).unwrap(),
            expected
        );
        assert!(patch_ini(input, &[("Missing", "DB_IP", "127.0.0.1")]).is_err());
        assert!(patch_ini(b"[D]\nx=1\nx=2\n", &[("D", "x", "3")]).is_err());
    }
    #[test]
    fn malformed_pe_headers_are_rejected_without_panicking() {
        for bytes in [vec![], b"MZ".to_vec(), vec![0; 64]] {
            assert!(pe_identity(&bytes).is_err());
        }
        let mut bytes = vec![0; 64];
        bytes[..2].copy_from_slice(b"MZ");
        bytes[60..].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(pe_identity(&bytes).is_err());
    }
}
