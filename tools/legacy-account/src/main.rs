//! Compatibility build for the isolated 32-bit Windows 8.1 reference VM.
#[path="../../client-tools/src/lab_account.rs"]
#[allow(dead_code)]
mod lab_account;
type Result<T> = std::result::Result<T,Box<dyn std::error::Error>>;
fn account_nonce()->std::io::Result<u32> {
    #[cfg(windows)]
    {
        #[link(name="advapi32")]
        extern "system" { #[link_name="SystemFunction036"] fn random(buffer:*mut u8,length:u32)->u8; }
        let mut bytes=[0u8;4];
        // RtlGenRandom is available on the reference Windows versions.
        if unsafe { random(bytes.as_mut_ptr(),4) }==0 {return Err(std::io::Error::last_os_error());}
        Ok(u32::from_le_bytes(bytes).max(1))
    }
    #[cfg(not(windows))]
    {
        use std::io::Read;
        let mut bytes=[0u8;4];std::fs::File::open("/dev/urandom")?.read_exact(&mut bytes)?;
        Ok(u32::from_le_bytes(bytes).max(1))
    }
}
fn main() {
    if let Err(error)=lab_account::run(&std::env::args_os().skip(1).collect::<Vec<_>>()) {
        eprintln!("legacy-account: {error}");std::process::exit(1);
    }
}
