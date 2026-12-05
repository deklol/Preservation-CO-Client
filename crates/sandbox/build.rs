mod native_icon;
fn main() {
    println!("cargo:rerun-if-changed=native_icon.rs");
    let source = std::path::Path::new("../../assets/5065/Conquer.exe");
    println!("cargo:rerun-if-changed={}", source.display());
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo OUT_DIR"));
    let icon = if source.is_file() {
        native_icon::extract(&std::fs::read(source).expect("read supplied original icon"))
            .expect("extract supplied original icon")
    } else {
        Vec::new()
    };
    std::fs::write(out.join("original.ico"), &icon).expect("write generated icon");
    if icon.is_empty() || !std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|v| v == "windows") {
        return;
    }
    native_icon::for_size(&icon, 16).expect("validate original small icon");
    let rc = out.join("original.rc");
    std::fs::write(
        &rc,
        format!("1 ICON \"{}\"\n", out.join("original.ico").display()),
    )
    .expect("write resource definition");
    let object = out.join("original-resource.o");
    let status = std::process::Command::new("x86_64-w64-mingw32-windres")
        .args(["-i"])
        .arg(rc)
        .args(["-O", "coff", "-o"])
        .arg(&object)
        .status()
        .expect("Windows resource compiler in the dedicated build image");
    assert!(status.success(), "Windows icon resource compilation failed");
    println!("cargo:rustc-link-arg={}", object.display());
}
