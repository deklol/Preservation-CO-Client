mod admin_catalog;
#[path = "../../../crates/sandbox/src/assets.rs"]
#[allow(dead_code)]
mod assets;
mod audit_assets;
mod audit_dat;
mod baseline;
mod combat_audit;
mod content_coverage;
mod evidence;
mod guest_client;
mod lab_account;
mod lab_relay;
mod lab_settings;
mod localization;
#[path = "../../../crates/sandbox/src/map.rs"]
#[allow(dead_code)]
mod map;
mod market_assets;
mod monster_review;
mod network_smoke;
mod npc_review;
mod package;
mod protocol;
mod protocol_packets;
mod references;
mod server_baseline;
mod server_lab;
mod ui_assets;
mod vm_export;
mod vm_thumbnail;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn account_nonce() -> std::io::Result<u32> {
    #[cfg(windows)]
    {
        #[link(name = "advapi32")]
        unsafe extern "system" {
            #[link_name = "SystemFunction036"]
            fn random(buffer: *mut u8, length: u32) -> u8;
        }
        let mut bytes = [0u8; 4];
        // RtlGenRandom writes exactly the supplied four-byte buffer.
        if unsafe { random(bytes.as_mut_ptr(), 4) } == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(u32::from_le_bytes(bytes).max(1))
    }
    #[cfg(not(windows))]
    {
        use std::io::Read;
        let mut bytes = [0u8; 4];
        std::fs::File::open("/dev/urandom")?.read_exact(&mut bytes)?;
        Ok(u32::from_le_bytes(bytes).max(1))
    }
}

fn run() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let command = args.next().unwrap_or_else(|| "help".into());
    let args = args.collect::<Vec<_>>();
    match command.to_str().ok_or("Invalid command encoding")? {
        "audit-assets" => audit_assets::run(&args),
        "audit-dat" => audit_dat::run(&args),
        "audit-content" => content_coverage::run(&args),
        "audit-combat-assets" => combat_audit::run(&args),
        "export-interface" => content_coverage::export_interface(&args),
        "lab-item-probe" => network_smoke::item_probe(&args),
        "lab-native-game" => lab_settings::run(&args),
        "map-cell" => network_smoke::map_cell(&args),
        "admin-catalog" => admin_catalog::run(&args),
        "review-monsters" => monster_review::review(&args),
        "review-market" => npc_review::review(&args),
        "plan-market" => npc_review::plan(&args),
        "patch-market" => npc_review::patch(&args),
        "check-market-maps" => npc_review::check_maps(&args),
        "bundle-market-assets" => market_assets::build(&args),
        "check-market-spawns" => npc_review::check_spawns(&args),
        "import-monster-reference" => monster_review::import(&args),
        "patch-monster-names" => monster_review::patch(&args),
        "import-references" => references::import(&args),
        "check-references" => references::check(&args),
        "package-source" => package::run(&args),
        "validate-evidence" => evidence::run(&args),
        "verify-protocol" => protocol::run(&args),
        "verify-protocol-vectors" => protocol::verify_vectors(&args),
        "network-smoke" => network_smoke::run(&args),
        "lab-session-probe" => network_smoke::probe(&args),
        "lab-combat-probe" => network_smoke::combat_probe(&args),
        "lab-create-probe" => network_smoke::creation_probe(&args),
        "lab-movement-probe" => network_smoke::movement_probe(&args),
        "lab-dialog-probe" => network_smoke::dialog_probe(&args),
        "verify-frames" => protocol::frames(&args),
        "inspect-packet" => protocol_packets::run(&args),
        "prepare-ui-assets" => ui_assets::run(&args),
        "reference-snapshot" => baseline::snapshot(&args),
        "reference-verify" => baseline::verify(&args),
        "inspect-server" => server_lab::inspect(&args),
        "prepare-server-lab" => server_lab::prepare(&args),
        "normalize-server-sql" => server_baseline::normalize(&args),
        "unpack-vm-export" => server_baseline::unpack(&args),
        "finalize-server-baseline" => server_baseline::finalize(&args),
        "promote-server-baseline" => server_baseline::promote(&args),
        "prepare-lab-client" => server_lab::prepare_client(&args),
        "configure-lab-client" => server_lab::configure_client(&args),
        "decode-vm-thumbnail" => vm_thumbnail::run(&args),
        "receive-vm-export" => vm_export::receive(&args),
        "package-lab-client" => guest_client::run(&args),
        "lab-account" => lab_account::run(&args),
        "lab-relay" => lab_relay::run(&args),
        "lab-port-bridge" => lab_relay::bridge(&args),
        "lab-login-probe" => lab_account::probe(&args),
        "inspect-server-text" => localization::inspect(&args),
        "prepare-server-english" => localization::prepare(&args),
        "build-server-english" => localization::build(&args),
        "build-server-english-events" => localization::events(&args),
        "help" | "--help" | "-h" => {
            println!(concat!(
                "client-tools\n",
                "  audit-assets <installation> [--map ID]\n",
                "  audit-dat <installation>\n",
                "  audit-content <repo> <new-private-report.json>\n",
                "  audit-combat-assets <assets> <new-private-report.json>\n",
                "  export-interface <repo> <new-private-directory> [bitmap-path ...]\n",
                "  admin-catalog <repo> <export-directory> <new-markdown>\n",
                "  import-references <repo> <conquer-root> <felixco-root>\n",
                "  check-references <repo>\n",
                "  package-source <repo>\n",
                "  validate-evidence <file.json>\n",
                "  verify-protocol <repo> <wire.bin-or-capture.zip> <new-private-output>\n",
                "  verify-protocol-vectors <repo> <public-fixture.json> <new-private-report.json>\n",
                "  network-smoke <repo> <new-private-report.json>\n",
                "  lab-combat-probe <repo> <new-private-report.json> (separate actors-combat-01 fixture only; mutates that copy)\n",
                "  map-cell <repo> <map-id> <x> <y>\n",
                "  lab-item-probe <repo> <new-private-report.json> <shop|equipment|warehouse|attributes|items>\n",
                "  lab-native-game <new-/lab/logs/report.json> (explicit Linux owned-child lab profile only)\n",
                "  lab-create-probe <repo> <account-IP:port> <game-IP:port> <new-private-report.json> <name> <body> <profession>\n",
                "  lab-session-probe <repo> <account-IP:port> <game-IP:port> <new-private-report.json>\n",
                "  lab-dialog-probe <repo> <account-IP:port> <game-IP:port> <new-private-report.json> <npc-id>\n",
                "  lab-movement-probe <repo> <account-IP:port> <game-IP:port> <new-private-report.json> <adjacent-x> <adjacent-y>\n",
                "  verify-frames <repo> <client|server> <decrypted.bin> <new-private-report.json>\n",
                "  inspect-packet <repo> <account-ack|admission|creation|user-info|walk|action> <plaintext.bin> <new-private-report.json>\n",
                "  prepare-ui-assets <repo>\n",
                "  reference-snapshot <installation> <manifest.json>\n",
                "  reference-verify <installation> <manifest.json>\n",
                "  inspect-server <repo>\n",
                "  inspect-server-text <repo> <hex-export>\n",
                "  prepare-server-english <repo> <hex-export> <new-output>\n",
                "  build-server-english <repo> <plan-directory> <new-patch-directory>\n",
                "  build-server-english-events <repo> <plan-directory> <applied-patch> <new-patch-directory>\n",
                "  prepare-server-lab <repo> <new-lab-directory> [--original-db]\n",
                "  import-monster-reference <repo> <external-5721-code-root>\n",
                "  review-monsters <repo> <original-export> <new-output>\n",
                "  review-market <repo> <snapshot-directory> <new-private-review>\n",
                "  plan-market <repo> <review-directory> <new-plan.json>\n",
                "  patch-market <repo> <snapshot-directory> <new-private-patch>\n",
                "  check-market-maps <repo> <plan-json> <new-private-report.json>\n",
                "  check-market-spawns <repo> <snapshot-directory> <new-private-report.json>\n",
                "  bundle-market-assets <repo> <verified-sql-baseline> <npc-patch> <new-private-bundle>\n",
                "  patch-monster-names <repo> <snapshot-directory> <new-patch>\n",
                "  unpack-vm-export <repo> <snapshot.zip> <new-private-directory>\n",
                "  normalize-server-sql <native.sql> <new-ascii.sql>\n",
                "  finalize-server-baseline <repo> <snapshot> <patched-test> <roundtrip-test> <new-output>\n",
                "  promote-server-baseline <repo> <verified-new-baseline-directory>\n",
                "  prepare-lab-client <repo> <prepared-lab-directory>\n",
                "  configure-lab-client <repo> <prepared-lab-directory> [private-ipv4]\n",
                "  decode-vm-thumbnail <raw> <new.png> <width> <height>\n",
                "  package-lab-client <repo> <prepared-lab>\n",
                "  lab-account <private-redirect-ipv4> <admin-account-id>\n",
                "  lab-relay <private-bind-ipv4> <private-guest-ipv4>\n",
                "  lab-port-bridge <private-backend-ipv4>\n",
                "  lab-login-probe [reject-password]\n",
                "\nImports copy files without deleting originals. Runtime workflows use repository-local inputs."
            ));
            Ok(())
        }
        _ => Err("Unknown command; use --help".into()),
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("client-tools: {error}");
        std::process::exit(1);
    }
}
