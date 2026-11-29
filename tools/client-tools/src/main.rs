#[path = "../../../crates/sandbox/src/assets.rs"]
#[allow(dead_code)]
mod assets;
mod audit_assets;
mod audit_dat;
mod evidence;
#[path = "../../../crates/sandbox/src/map.rs"]
#[allow(dead_code)]
mod map;
mod package;
mod references;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn run() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let command = args.next().unwrap_or_else(|| "help".into());
    let args = args.collect::<Vec<_>>();
    match command.to_str().ok_or("Invalid command encoding")? {
        "audit-assets" => audit_assets::run(&args),
        "audit-dat" => audit_dat::run(&args),
        "import-references" => references::import(&args),
        "check-references" => references::check(&args),
        "package-source" => package::run(&args),
        "validate-evidence" => evidence::run(&args),
        "help" | "--help" | "-h" => {
            println!(
                "client-tools\n  audit-assets <installation> [--map ID]\n  audit-dat <installation>\n  import-references <repo> <conquer-root> <felixco-root>\n  check-references <repo>\n  package-source <repo>\n  validate-evidence <file.json>\n\nImports copy files without deleting originals. Runtime workflows use repository-local inputs."
            );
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
