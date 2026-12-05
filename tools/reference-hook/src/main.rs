#[cfg(windows)]
mod windows;

fn main() {
    if let Err(error) = run() {
        eprintln!("Reference launcher: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() == 2 && args[0] == "--inspect" {
        if std::fs::metadata(&args[1])?.len() > 64 * 1024 * 1024 {
            return Err("Image exceeds 64 MiB".into());
        }
        let bytes = std::fs::read(&args[1])?;
        let image = reference_hook::pe::Image::parse(&bytes)?;
        println!("connect import RVAs: {:x?}", image.connect_slots()?);
        return Ok(());
    }
    #[cfg(windows)]
    {
        windows::run(&args)
    }
    #[cfg(not(windows))]
    Err("Launch is Windows x86 only. Usage: reference-launcher --inspect <PE32>".into())
}
