//! Narrow adaptation of the 5721 loader/routing design; no 5721 offsets or cipher.
//! Only the process created by this invocation may be inspected or modified.
use reference_hook::pe::{Image, SocketApi};
use std::{
    ffi::{c_void, OsStr, OsString},
    fs::{File, OpenOptions},
    io::{Read, Write},
    mem::{size_of, zeroed},
    os::windows::{
        ffi::{OsStrExt, OsStringExt},
        fs::OpenOptionsExt,
        io::AsRawHandle,
    },
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
type Handle = *mut c_void;
#[repr(C)]
struct Module {
    size: u32,
    id: u32,
    pid: u32,
    global: u32,
    process: u32,
    base: *mut u8,
    length: u32,
    handle: Handle,
    name: [u16; 256],
    path: [u16; 260],
}
#[link(name = "kernel32")]
extern "system" {
    fn CloseHandle(h: Handle) -> i32;
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> Handle;
    fn Module32FirstW(snapshot: Handle, entry: *mut Module) -> i32;
    fn Module32NextW(snapshot: Handle, entry: *mut Module) -> i32;
    fn GetModuleHandleW(name: *const u16) -> Handle;
    fn GetModuleHandleExW(flags: u32, address: *const u16, module: *mut Handle) -> i32;
    fn GetModuleFileNameW(module: Handle, buffer: *mut u16, size: u32) -> u32;
    fn GetProcAddress(module: Handle, name: *const u8) -> *mut c_void;
    fn LoadLibraryW(name: *const u16) -> Handle;
    fn LoadLibraryExW(name: *const u16, file: Handle, flags: u32) -> Handle;
    fn FreeLibrary(module: Handle) -> i32;
    fn VirtualAllocEx(
        process: Handle,
        at: *mut c_void,
        size: usize,
        kind: u32,
        protection: u32,
    ) -> *mut c_void;
    fn VirtualFreeEx(process: Handle, at: *mut c_void, size: usize, kind: u32) -> i32;
    fn VirtualProtectEx(
        process: Handle,
        at: *mut c_void,
        size: usize,
        protection: u32,
        old: *mut u32,
    ) -> i32;
    fn ReadProcessMemory(
        process: Handle,
        at: *const c_void,
        buffer: *mut c_void,
        size: usize,
        read: *mut usize,
    ) -> i32;
    fn WriteProcessMemory(
        process: Handle,
        at: *mut c_void,
        buffer: *const c_void,
        size: usize,
        written: *mut usize,
    ) -> i32;
    fn CreateRemoteThread(
        process: Handle,
        security: *const c_void,
        stack: usize,
        start: *mut c_void,
        parameter: *mut c_void,
        flags: u32,
        id: *mut u32,
    ) -> Handle;
    fn WaitForSingleObject(handle: Handle, milliseconds: u32) -> u32;
    fn GetExitCodeThread(thread: Handle, code: *mut u32) -> i32;
}
#[link(name = "advapi32")]
extern "system" {
    fn CryptAcquireContextW(
        context: *mut usize,
        container: *const u16,
        provider: *const u16,
        kind: u32,
        flags: u32,
    ) -> i32;
    fn CryptCreateHash(
        context: usize,
        algorithm: u32,
        key: usize,
        flags: u32,
        hash: *mut usize,
    ) -> i32;
    fn CryptHashData(hash: usize, bytes: *const u8, count: u32, flags: u32) -> i32;
    fn CryptGetHashParam(
        hash: usize,
        parameter: u32,
        bytes: *mut u8,
        count: *mut u32,
        flags: u32,
    ) -> i32;
    fn CryptDestroyHash(hash: usize) -> i32;
    fn CryptReleaseContext(context: usize, flags: u32) -> i32;
}
struct OwnedHandle(Handle);
impl Drop for OwnedHandle {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}
fn check(ok: bool, operation: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(format!("{operation}: {}", std::io::Error::last_os_error()).into())
    }
}
fn wide(value: &OsStr) -> Vec<u16> {
    value.encode_wide().chain(Some(0)).collect()
}
fn text(value: &[u16]) -> OsString {
    OsString::from_wide(&value[..value.iter().position(|c| *c == 0).unwrap_or(value.len())])
}

fn modules(pid: u32) -> Result<Vec<Module>> {
    unsafe {
        // Windows documents ERROR_BAD_LENGTH while the loader list changes.
        // A DLL load just completed here; retry that one transient error only.
        let mut attempts = 0;
        let raw = loop {
            let raw = CreateToolhelp32Snapshot(8 | 16, pid);
            if raw != -1isize as Handle {
                break raw;
            }
            let error = std::io::Error::last_os_error();
            if error.raw_os_error() != Some(24) || attempts >= 40 {
                return Err(format!("Snapshot modules: {error}").into());
            }
            attempts += 1;
            std::thread::sleep(Duration::from_millis(25));
        };
        let snapshot = OwnedHandle(raw);
        let mut entry: Module = zeroed();
        entry.size = size_of::<Module>() as u32;
        check(
            Module32FirstW(snapshot.0, &mut entry) != 0,
            "Read first module",
        )?;
        let mut result = Vec::new();
        loop {
            result.push(entry);
            entry = zeroed();
            entry.size = size_of::<Module>() as u32;
            if Module32NextW(snapshot.0, &mut entry) == 0 {
                break;
            }
            if result.len() > 1024 {
                return Err("Too many modules".into());
            }
        }
        Ok(result)
    }
}
fn find<'a>(entries: &'a [Module], name: &OsStr) -> Result<&'a Module> {
    entries
        .iter()
        .find(|m| {
            text(&m.name)
                .to_string_lossy()
                .eq_ignore_ascii_case(&name.to_string_lossy())
        })
        .ok_or_else(|| format!("Module not ready: {}", name.to_string_lossy()).into())
}
fn sha256(bytes: &[u8]) -> Result<String> {
    unsafe {
        let mut context = 0;
        check(
            CryptAcquireContextW(&mut context, null(), null(), 24, 0xf0000000) != 0,
            "Acquire SHA256 provider",
        )?;
        let mut hash = 0;
        let result = (|| {
            check(
                CryptCreateHash(context, 0x800c, 0, 0, &mut hash) != 0,
                "Create SHA256",
            )?;
            check(
                CryptHashData(hash, bytes.as_ptr(), bytes.len() as u32, 0) != 0,
                "Hash file",
            )?;
            let mut digest = [0; 32];
            let mut size = 32;
            check(
                CryptGetHashParam(hash, 2, digest.as_mut_ptr(), &mut size, 0) != 0 && size == 32,
                "Read SHA256",
            )?;
            Ok(digest.iter().map(|v| format!("{v:02x}")).collect())
        })();
        if hash != 0 {
            CryptDestroyHash(hash);
        }
        CryptReleaseContext(context, 0);
        result
    }
}
fn locked(path: &Path, expected: Option<&str>) -> Result<(File, Vec<u8>)> {
    let mut file = OpenOptions::new().read(true).share_mode(1).open(path)?;
    if file.metadata()?.len() > 64 * 1024 * 1024 {
        return Err("Image exceeds 64 MiB".into());
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    if let Some(hash) = expected {
        if sha256(&bytes)? != hash {
            return Err(format!("Unsupported binary: {}", path.display()).into());
        }
    }
    Image::parse(&bytes)?;
    Ok((file, bytes))
}

/// Resolve forwarded LoadLibraryW relative to its actual owner in the child.
fn remote_loader(entries: &[Module]) -> Result<usize> {
    unsafe {
        let kernel = GetModuleHandleW(wide(OsStr::new("kernel32.dll")).as_ptr());
        let function = GetProcAddress(kernel, c"LoadLibraryW".as_ptr().cast());
        check(!function.is_null(), "Resolve LoadLibraryW")?;
        let mut owner = null_mut();
        check(
            GetModuleHandleExW(6, function.cast(), &mut owner) != 0,
            "Find LoadLibraryW owner",
        )?;
        let mut path = [0u16; 32768];
        let length = GetModuleFileNameW(owner, path.as_mut_ptr(), path.len() as u32);
        check(
            length > 0 && length < path.len() as u32,
            "Read loader owner path",
        )?;
        let name = PathBuf::from(text(&path));
        let remote = find(
            entries,
            name.file_name().ok_or("Missing loader module name")?,
        )?;
        let offset = (function as usize)
            .checked_sub(owner as usize)
            .ok_or("Invalid loader address")?;
        if offset >= remote.length as usize {
            return Err("Loader offset outside module".into());
        }
        Ok(remote.base as usize + offset)
    }
}
fn load_hook(child: &Child, dll: &Path, entries: &[Module]) -> Result<(u32, [u32; 6])> {
    unsafe {
        // Map exports without running DLL code or resolving its dependencies here.
        let local = LoadLibraryExW(wide(dll.as_os_str()).as_ptr(), null_mut(), 1);
        check(!local.is_null(), "Map hook exports")?;
        let names = [
            c"LabConnect",
            c"LabSend",
            c"LabRecv",
            c"LabClose",
            c"LabTrace",
            c"LabWire",
        ];
        let mut offsets = [0u32; 6];
        for (index, name) in names.iter().enumerate() {
            let function = GetProcAddress(local, name.as_ptr().cast());
            offsets[index] = (function as usize)
                .checked_sub(local as usize)
                .filter(|n| *n > 0 && *n < 64 * 1024 * 1024)
                .unwrap_or(0) as u32;
        }
        FreeLibrary(local);
        if offsets.contains(&0) {
            return Err("Missing routing/trace exports".into());
        }
        let path = wide(dll.as_os_str());
        let size = path.len() * 2;
        let process = child.as_raw_handle();
        let remote = VirtualAllocEx(process, null_mut(), size, 0x3000, 4);
        check(!remote.is_null(), "Allocate remote DLL path")?;
        let mut written = 0;
        if WriteProcessMemory(process, remote, path.as_ptr().cast(), size, &mut written) == 0
            || written != size
        {
            VirtualFreeEx(process, remote, 0, 0x8000);
            return Err("Write remote DLL path failed".into());
        }
        let loader = remote_loader(entries)?;
        let thread = CreateRemoteThread(
            process,
            null(),
            0,
            loader as *mut c_void,
            remote,
            0,
            null_mut(),
        );
        if thread.is_null() {
            VirtualFreeEx(process, remote, 0, 0x8000);
            return Err("Create hook loader thread failed".into());
        }
        let thread = OwnedHandle(thread);
        // On timeout the outer owner kills its child before releasing process memory.
        check(
            WaitForSingleObject(thread.0, 10000) == 0,
            "Wait for hook loader",
        )?;
        VirtualFreeEx(process, remote, 0, 0x8000);
        let mut base = 0;
        check(
            GetExitCodeThread(thread.0, &mut base) != 0 && base != 0,
            "Load hook DLL",
        )?;
        if WaitForSingleObject(process, 0) != 0x102 {
            return Err(
                format!("Client exited during hook loading (thread result 0x{base:08x})").into(),
            );
        }
        let entries = modules(child.id())?;
        let loaded = find(&entries, dll.file_name().ok_or("Missing hook name")?)?;
        if PathBuf::from(text(&loaded.path)).canonicalize()? != dll
            || loaded.base as usize != base as usize
            || offsets.iter().any(|offset| *offset >= loaded.length)
        {
            return Err("Loaded hook identity/address mismatch".into());
        }
        Ok((base, offsets))
    }
}
fn install(
    child: &mut Child,
    dll: &Path,
    images: &[(PathBuf, Vec<u8>)],
    trace: bool,
) -> Result<(usize, u32, u32)> {
    let start = Instant::now();
    let entries = loop {
        if child.try_wait()?.is_some() {
            return Err("New client exited before hook setup".into());
        }
        if let Ok(entries) = modules(child.id()) {
            if find(&entries, images[0].0.file_name().unwrap()).is_ok()
                && remote_loader(&entries).is_ok()
            {
                break entries;
            }
        }
        if start.elapsed() > Duration::from_secs(20) {
            return Err("Client modules not ready within 20 seconds".into());
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let mut slots = Vec::new();
    for (path, bytes) in images {
        let module = match find(&entries, path.file_name().ok_or("Missing image name")?) {
            Ok(module) => module,
            Err(_) if path.file_name() == Some(OsStr::new("Net.dll")) => {
                println!("Net.dll is not loaded; using the verified Conquer.exe Winsock path. No DLL is force-loaded.");
                continue;
            }
            Err(error) => return Err(error),
        };
        let image = Image::parse(bytes)?;
        if PathBuf::from(text(&module.path)).canonicalize()? != *path || image.size != module.length
        {
            return Err(format!(
                "Remote module identity mismatch: {} (PE size {}, mapped {})",
                path.display(),
                image.size,
                module.length
            )
            .into());
        }
        for (rva, api) in image.socket_slots()? {
            if trace || api == SocketApi::Connect {
                slots.push((module.base as usize + rva as usize, api));
            }
        }
    }
    if slots.is_empty() {
        return Err("No verified connect imports found".into());
    }
    let (base, offsets) = load_hook(child, dll, &entries)?;
    let addresses = offsets.map(|offset| base.checked_add(offset).ok_or("Hook address overflow"));
    let mut replacements = [0; 6];
    for (index, address) in addresses.into_iter().enumerate() {
        replacements[index] = address?;
    }
    // Validate every current pointer before touching any slot. No function bytes,
    // cipher keys, login packets, Flash checks or self-address guards are patched.
    let entries = modules(child.id())?;
    let mut expected = vec![Vec::new(); 4];
    unsafe {
        for name in ["wsock32.dll", "ws2_32.dll"] {
            let local = LoadLibraryW(wide(OsStr::new(name)).as_ptr());
            if local.is_null() {
                return Err("Winsock module unavailable".into());
            }
            for (index, api) in [c"connect", c"send", c"recv", c"closesocket"]
                .iter()
                .enumerate()
            {
                let target = GetProcAddress(local, api.as_ptr().cast());
                let mut owner = null_mut();
                let identified =
                    !target.is_null() && GetModuleHandleExW(6, target.cast(), &mut owner) != 0;
                if identified {
                    let mut path = [0; 32768];
                    let n = GetModuleFileNameW(owner, path.as_mut_ptr(), path.len() as u32);
                    if n > 0 && n < path.len() as u32 {
                        let path = PathBuf::from(text(&path));
                        if let Ok(remote) = find(&entries, path.file_name().unwrap()) {
                            let delta = target as usize - owner as usize;
                            if delta < remote.length as usize {
                                expected[index].push(remote.base as usize + delta);
                            }
                        }
                    }
                }
            }
            FreeLibrary(local);
        }
        for &(slot, api) in &slots {
            let mut pointer = 0u32;
            let mut read = 0;
            check(
                ReadProcessMemory(
                    child.as_raw_handle(),
                    slot as *const c_void,
                    (&mut pointer as *mut u32).cast(),
                    4,
                    &mut read,
                ) != 0
                    && read == 4,
                "Read connect import",
            )?;
            if !expected[api.index()].contains(&(pointer as usize)) {
                return Err("Socket import differs from original Winsock export".into());
            }
        }
        for &(slot, api) in &slots {
            let replacement = replacements[api.index()];
            let mut old = 0;
            let mut written = 0;
            check(
                VirtualProtectEx(child.as_raw_handle(), slot as *mut c_void, 4, 4, &mut old) != 0,
                "Unprotect import slot",
            )?;
            let ok = WriteProcessMemory(
                child.as_raw_handle(),
                slot as *mut c_void,
                (&replacement as *const u32).cast(),
                4,
                &mut written,
            ) != 0
                && written == 4;
            let mut ignored = 0;
            let restored = VirtualProtectEx(
                child.as_raw_handle(),
                slot as *mut c_void,
                4,
                old,
                &mut ignored,
            ) != 0;
            check(ok && restored, "Write/protect connect import")?;
        }
    }
    Ok((slots.len(), replacements[4], replacements[5]))
}

fn snapshot(child: &Child, address: u32) -> Result<[u32; 16]> {
    let mut values = [0u32; 16];
    let mut read = 0;
    unsafe {
        check(
            ReadProcessMemory(
                child.as_raw_handle(),
                address as *const c_void,
                values.as_mut_ptr().cast(),
                64,
                &mut read,
            ) != 0
                && read == 64,
            "Read game counters",
        )?;
    }
    if values[0] != 1 {
        return Err("Unsupported trace snapshot".into());
    }
    Ok(values)
}

fn read_remote(child: &Child, address: u32, bytes: &mut [u8]) -> Result<()> {
    let mut read = 0;
    unsafe {
        check(
            ReadProcessMemory(
                child.as_raw_handle(),
                address as *const c_void,
                bytes.as_mut_ptr().cast(),
                bytes.len(),
                &mut read,
            ) != 0
                && read == bytes.len(),
            "Read owned-child wire journal",
        )
    }
}
fn drain_wire(
    child: &Child,
    address: u32,
    file: &mut File,
    copied: &mut usize,
) -> Result<(u32, u32)> {
    let mut header = [0; 16];
    read_remote(child, address, &mut header)?;
    let used = u32::from_le_bytes(header[4..8].try_into()?) as usize;
    let dropped = u32::from_le_bytes(header[8..12].try_into()?);
    if used < *copied || used > reference_hook::wire::CAPACITY {
        return Err("Invalid journal bounds".into());
    }
    if used > *copied {
        let mut bytes = vec![0; used - *copied];
        read_remote(
            child,
            address
                .checked_add(16 + *copied as u32)
                .ok_or("Wire address overflow")?,
            &mut bytes,
        )?;
        file.write_all(&bytes)?;
        file.flush()?;
        *copied = used;
    }
    Ok((used as u32, dropped))
}
fn monitor(
    child: &mut Child,
    dll: &Path,
    address: u32,
    wire_address: u32,
    capture: bool,
) -> Result<()> {
    let path = dll
        .parent()
        .unwrap()
        .join(format!("game-trace-{}.log", child.id()));
    let mut log = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    println!("Game counters: {} (120-second limit)", path.display());
    let start = Instant::now();
    let mut wire = if capture {
        let path = dll
            .parent()
            .unwrap()
            .join(format!("game-wire-{}.bin", child.id()));
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;
        file.write_all(b"COWIRE01")?;
        let mut written = 0;
        unsafe {
            check(
                WriteProcessMemory(
                    child.as_raw_handle(),
                    wire_address as *mut c_void,
                    1u32.to_le_bytes().as_ptr().cast(),
                    4,
                    &mut written,
                ) != 0
                    && written == 4,
                "Enable game-only capture",
            )?;
        }
        println!("Private game-only stream journal: {}", path.display());
        Some(file)
    } else {
        None
    };
    let mut copied = 0;
    let mut wire_status = (0, 0);
    let mut previous = [u32::MAX; 16];
    for _ in 0..120 {
        if let Some(exit) = child.try_wait()? {
            writeln!(log, "client_exit={exit}")?;
            break;
        }
        let v = snapshot(child, address)?;
        if let Some(file) = wire.as_mut() {
            wire_status = drain_wire(child, wire_address, file, &mut copied)?;
        }
        if v != previous {
            // Counters are approximate across concurrent socket calls; final
            // stable samples establish byte counts without reading packet data.
            writeln!(log, "t={} connects={} result={} error={} sends={} sent={} send_result={} send_error={} recvs={} received={} recv_result={} recv_error={} closes={} first_receive={}",
                start.elapsed().as_secs(), v[2], v[3] as i32, v[4], v[5], v[6], v[7] as i32, v[8], v[9], v[10], v[11] as i32, v[12], v[13], v[14])?;
            previous = v;
        }
        std::thread::sleep(Duration::from_secs(1));
    }
    if let Some(file) = wire.as_mut() {
        if child.try_wait()?.is_none() {
            let mut written = 0;
            unsafe {
                check(
                    WriteProcessMemory(
                        child.as_raw_handle(),
                        wire_address as *mut c_void,
                        0u32.to_le_bytes().as_ptr().cast(),
                        4,
                        &mut written,
                    ) != 0
                        && written == 4,
                    "Disable game-only capture",
                )?;
            }
            std::thread::sleep(Duration::from_millis(50));
            wire_status = drain_wire(child, wire_address, file, &mut copied)?;
        }
        writeln!(
            log,
            "wire_bytes={} wire_dropped={} account_bytes_excluded=true",
            wire_status.0, wire_status.1
        )?;
        if wire_status.1 != 0 {
            return Err("Wire capture dropped records; cannot certify stream continuity".into());
        }
    }
    writeln!(
        log,
        "monitor_end; original client is left running if still open"
    )?;
    Ok(())
}

pub fn run(args: &[OsString]) -> Result<()> {
    if size_of::<usize>() != 4 {
        return Err("Build the Windows x86 launcher".into());
    }
    if args.len() == 1 && args[0] == "--fixture" {
        return fixture();
    }
    let exe = std::env::current_exe()?.canonicalize()?;
    let dll = exe
        .parent()
        .unwrap()
        .join("reference_hook.dll")
        .canonicalize()?;
    let (_dll_lock, _) = locked(&dll, None)?;
    if args.len() == 1 && args[0] == "--smoke" {
        return smoke(&exe, &dll);
    }
    if args.len() != 2
        || (args[0] != "--client" && args[0] != "--trace-client" && args[0] != "--capture-client")
    {
        return Err("Usage: reference-launcher --client <prepared-client-directory> | --trace-client <directory> | --capture-client <directory> | --smoke | --inspect <PE32>".into());
    }
    let capture = args[0] == "--capture-client";
    let trace = args[0] == "--trace-client" || capture;
    let root = PathBuf::from(&args[1]).canonicalize()?;
    // Only a disposable VM transfer copy; never launch the frozen assets tree.
    let allowed = Path::new("C:\\Users\\Public\\Documents\\ConquerLab").canonicalize()?;
    let prepared = root
        .parent()
        .and_then(Path::file_name)
        .and_then(OsStr::to_str)
        .and_then(|name| name.strip_prefix("5065-"))
        .is_some_and(|id| id.len() == 12 && id.bytes().all(|byte| byte.is_ascii_hexdigit()));
    if root.parent().and_then(Path::parent) != Some(allowed.as_path())
        || !prepared
        || root.file_name() != Some(OsStr::new("client"))
    {
        return Err("Use a prepared ConquerLab guest client copy".into());
    }
    let mut locks = Vec::new();
    let mut images = Vec::new();
    for (name, hash) in [
        (
            "Conquer.exe",
            "97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89",
        ),
        (
            "Net.dll",
            "89fc6bd533530684aca82dee5748ccea06bc0918986e057e6e158505a49fb3b0",
        ),
    ] {
        let path = root.join(name).canonicalize()?;
        let (file, bytes) = locked(&path, Some(hash))?;
        locks.push(file);
        images.push((path, bytes));
    }
    // Canonical paths use \\?\ on Windows. Keep those for identity checks, but
    // give the 2008 executable an ordinary DOS path for its own path handling.
    let legacy_root = PathBuf::from(
        root.as_os_str()
            .to_string_lossy()
            .strip_prefix(r"\\?\")
            .ok_or("Expected a local canonical DOS path")?,
    );
    let mut child = Command::new(legacy_root.join("Conquer.exe"))
        .arg("blacknull")
        .current_dir(&legacy_root)
        .spawn()?;
    match install(&mut child, &dll, &images, trace) {
        Ok((count, address, wire_address)) => {
            println!("5065 reference routing ready: PID {}, {count} imports; account 9958 -> loopback; game redirect preserved. Encryption unchanged.", child.id());
            if trace {
                monitor(&mut child, &dll, address, wire_address, capture)
            } else {
                Ok(())
            }
        }
        Err(error) => {
            if child.try_wait()?.is_none() {
                child.kill().map_err(|e| {
                    format!("{error}; close new client {} manually: {e}", child.id())
                })?;
                let _ = child.wait();
            }
            Err(error)
        }
    }
}

// An owned synthetic process tests actual remote loading/import patching and
// byte-exact streams without game assets, account credentials or legacy services.
fn smoke(exe: &Path, dll: &Path) -> Result<()> {
    let first = std::net::TcpListener::bind(("127.0.0.1", 9958))?;
    let second = std::net::TcpListener::bind(("127.0.0.1", 5816))?;
    let (_, bytes) = locked(exe, None)?;
    let mut child = Command::new(exe)
        .arg("--fixture")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let result = (|| {
        let (count, address, wire_address) =
            install(&mut child, dll, &[(exe.to_owned(), bytes)], true)?;
        let mut written = 0;
        unsafe {
            check(
                WriteProcessMemory(
                    child.as_raw_handle(),
                    wire_address as *mut c_void,
                    1u32.to_le_bytes().as_ptr().cast(),
                    4,
                    &mut written,
                ) != 0
                    && written == 4,
                "Enable fixture wire capture",
            )?;
        }
        let mut input = child.stdin.take().ok_or("Missing fixture gate")?;
        input.write_all(b"go\n")?;
        for listener in [first, second] {
            listener.set_nonblocking(true)?;
            let start = Instant::now();
            let mut stream = loop {
                match listener.accept() {
                    Ok((stream, _)) => break stream,
                    Err(e)
                        if e.kind() == std::io::ErrorKind::WouldBlock
                            && start.elapsed() < Duration::from_secs(10) =>
                    {
                        std::thread::sleep(Duration::from_millis(20))
                    }
                    Err(e) => return Err(e.into()),
                }
            };
            stream.set_read_timeout(Some(Duration::from_secs(5)))?;
            stream.set_write_timeout(Some(Duration::from_secs(5)))?;
            let mut data = [0; 16];
            stream.read_exact(&mut data)?;
            if data != *b"unchanged-stream" {
                return Err("Fixture bytes changed".into());
            }
            stream.write_all(&data)?;
        }
        let deadline = Instant::now();
        let counters = loop {
            let counters = snapshot(&child, address)?;
            if counters[10] == 16 && counters[13] == 1 {
                break counters;
            }
            if deadline.elapsed() > Duration::from_secs(3) {
                return Err("Trace counters did not complete".into());
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        if counters[2] != 1 || counters[6] != 16 {
            return Err("Game-only trace counters incorrect".into());
        }
        let mut journal = [0; 16];
        read_remote(&child, wire_address, &mut journal)?;
        let used = u32::from_le_bytes(journal[4..8].try_into()?) as usize;
        if used > reference_hook::wire::CAPACITY
            || u32::from_le_bytes(journal[8..12].try_into()?) != 0
        {
            return Err("Game-only wire fixture incorrect".into());
        }
        let mut saved = vec![0; used];
        read_remote(&child, wire_address + 16, &mut saved)?;
        let mut cursor = 0;
        let mut sent = Vec::new();
        let mut received = Vec::new();
        let mut connects = 0;
        let mut closes = 0;
        while cursor < saved.len() {
            let header = saved
                .get(cursor..cursor + 16)
                .ok_or("Truncated fixture event")?;
            let kind = u32::from_le_bytes(header[..4].try_into()?);
            let length = u32::from_le_bytes(header[12..16].try_into()?) as usize;
            cursor += 16;
            let payload = saved
                .get(cursor..cursor + length)
                .ok_or("Truncated fixture payload")?;
            cursor += length;
            match kind {
                1 => sent.extend_from_slice(payload),
                2 => received.extend_from_slice(payload),
                3 if length == 0 => connects += 1,
                4 if length == 0 => closes += 1,
                _ => return Err("Invalid fixture event".into()),
            }
        }
        if sent != b"unchanged-stream"
            || received != b"unchanged-stream"
            || connects != 1
            || closes != 1
        {
            return Err("Game journal changed payloads or included account traffic".into());
        }
        input.write_all(b"done\n")?;
        drop(input);
        let start = Instant::now();
        loop {
            if let Some(status) = child.try_wait()? {
                if !status.success() {
                    return Err("Fixture failed".into());
                }
                break;
            }
            if start.elapsed() > Duration::from_secs(10) {
                return Err("Fixture exit timeout".into());
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        println!("PASS: {count} real IAT slots; account routing, game pass-through, game-only counters, unchanged payloads and source addresses.");
        Ok(())
    })();
    if result.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    result
}

fn fixture() -> Result<()> {
    #[link(name = "ws2_32")]
    extern "system" {
        fn WSAStartup(version: u16, data: *mut u8) -> i32;
        fn socket(family: i32, kind: i32, protocol: i32) -> usize;
        fn connect(socket: usize, address: *const u8, length: i32) -> i32;
        fn send(socket: usize, bytes: *const u8, length: i32, flags: i32) -> i32;
        fn recv(socket: usize, bytes: *mut u8, length: i32, flags: i32) -> i32;
        fn closesocket(socket: usize) -> i32;
        fn WSACleanup() -> i32;
        fn WSAGetLastError() -> i32;
    }
    let mut gate = String::new();
    std::io::stdin().read_line(&mut gate)?;
    if gate != "go\n" {
        return Err("Fixture gate missing".into());
    }
    unsafe {
        let mut data = [0; 512];
        if WSAStartup(0x202, data.as_mut_ptr()) != 0 {
            return Err("WSAStartup failed".into());
        }
        for port in [9958u16, 5816] {
            let socket = socket(2, 1, 6);
            if socket == usize::MAX {
                WSACleanup();
                return Err("Socket failed".into());
            }
            let result = (|| {
                let mut address = [0; 16];
                address[..2].copy_from_slice(&2u16.to_le_bytes());
                address[2..4].copy_from_slice(&port.to_be_bytes());
                address[4..8].copy_from_slice(if port == 9958 {
                    &[192, 0, 2, 1]
                } else {
                    &[127, 0, 0, 1]
                });
                let original = address;
                if connect(socket, address.as_ptr(), 16) != 0 || address != original {
                    return Err("Routed connect/address preservation failed".into());
                }
                let bytes = b"unchanged-stream";
                let mut sent = 0;
                while sent < bytes.len() {
                    let n = send(
                        socket,
                        bytes[sent..].as_ptr(),
                        (bytes.len() - sent) as i32,
                        0,
                    );
                    if n <= 0 {
                        return Err("Fixture send failed".into());
                    }
                    sent += n as usize;
                }
                let mut reply = [0; 16];
                // Peek bytes must not be double-counted as consumed traffic.
                if recv(socket, reply.as_mut_ptr(), 1, 2) != 1 {
                    return Err("Fixture peek failed".into());
                }
                let mut read = 0;
                while read < reply.len() {
                    let n = recv(
                        socket,
                        reply[read..].as_mut_ptr(),
                        (reply.len() - read) as i32,
                        0,
                    );
                    if n <= 0 {
                        return Err("Fixture recv failed".into());
                    }
                    read += n as usize;
                }
                if &reply != bytes {
                    return Err("Fixture reply changed".into());
                }
                Ok(())
            })();
            closesocket(socket);
            if result.is_err() {
                WSACleanup();
                return result;
            }
        }
        if send(usize::MAX, b"x".as_ptr(), 1, 0) != -1 || WSAGetLastError() != 10038 {
            WSACleanup();
            return Err("Winsock error was not preserved".into());
        }
        WSACleanup();
    }
    gate.clear();
    std::io::stdin().read_line(&mut gate)?;
    if gate != "done\n" {
        return Err("Fixture completion gate missing".into());
    }
    Ok(())
}
