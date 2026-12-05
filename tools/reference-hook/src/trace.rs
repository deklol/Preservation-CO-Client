//! Counters and explicitly enabled game-only wire diagnostics; no account bytes.
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
#[link(name = "kernel32")]
extern "system" {
    fn GetTickCount() -> u32;
}
fn record(direction: u32, socket: usize, bytes: &[u8]) {
    super::wire::LabWire.record(direction, unsafe { GetTickCount() }, socket as u32, bytes);
}

// Stable 16-DWORD snapshot, read only by our launcher's owned-child monitor.
#[repr(C)]
pub struct Trace {
    pub version: AtomicU32,
    pub socket: AtomicU32,
    pub connects: AtomicU32,
    pub connect_result: AtomicU32,
    pub connect_error: AtomicU32,
    pub sends: AtomicU32,
    pub sent: AtomicU32,
    pub send_result: AtomicU32,
    pub send_error: AtomicU32,
    pub recvs: AtomicU32,
    pub received: AtomicU32,
    pub recv_result: AtomicU32,
    pub recv_error: AtomicU32,
    pub closes: AtomicU32,
    pub first_receive: AtomicU32,
    pub reserved: AtomicU32,
}
#[no_mangle]
pub static LabTrace: Trace = Trace {
    version: AtomicU32::new(1),
    socket: AtomicU32::new(u32::MAX),
    connects: AtomicU32::new(0),
    connect_result: AtomicU32::new(0),
    connect_error: AtomicU32::new(0),
    sends: AtomicU32::new(0),
    sent: AtomicU32::new(0),
    send_result: AtomicU32::new(0),
    send_error: AtomicU32::new(0),
    recvs: AtomicU32::new(0),
    received: AtomicU32::new(0),
    recv_result: AtomicU32::new(0),
    recv_error: AtomicU32::new(0),
    closes: AtomicU32::new(0),
    first_receive: AtomicU32::new(0),
    reserved: AtomicU32::new(0),
};
pub fn connecting(socket: usize, game: bool) {
    if game {
        LabTrace.socket.store(socket as u32, Relaxed);
        LabTrace.connects.fetch_add(1, Relaxed);
        record(3, socket, &[]);
    } else if LabTrace.socket.load(Relaxed) == socket as u32 {
        // A recycled authentication socket must never count as game traffic.
        LabTrace.socket.store(u32::MAX, Relaxed);
    }
}
pub fn connected(game: bool, result: i32, error: i32) {
    if game {
        LabTrace.connect_result.store(result as u32, Relaxed);
        LabTrace.connect_error.store(error as u32, Relaxed);
    }
}
fn is_game(socket: usize) -> bool {
    socket != usize::MAX && LabTrace.socket.load(Relaxed) == socket as u32
}
#[link(name = "ws2_32")]
extern "system" {
    fn send(socket: usize, bytes: *const u8, length: i32, flags: i32) -> i32;
    fn recv(socket: usize, bytes: *mut u8, length: i32, flags: i32) -> i32;
    fn closesocket(socket: usize) -> i32;
}

/// # Safety
/// The caller must meet the Winsock send buffer/length contract.
#[no_mangle]
pub unsafe extern "system" fn LabSend(
    socket: usize,
    bytes: *const u8,
    length: i32,
    flags: i32,
) -> i32 {
    let result = send(socket, bytes, length, flags);
    let error = super::WSAGetLastError();
    if is_game(socket) {
        LabTrace.sends.fetch_add(1, Relaxed);
        if result > 0 {
            LabTrace.sent.fetch_add(result as u32, Relaxed);
            if result <= length && !bytes.is_null() {
                record(
                    1,
                    socket,
                    std::slice::from_raw_parts(bytes, result as usize),
                );
            }
        }
        LabTrace.send_result.store(result as u32, Relaxed);
        LabTrace.send_error.store(error as u32, Relaxed);
    }
    super::WSASetLastError(error);
    result
}
/// # Safety
/// The caller must meet the Winsock recv buffer/length contract.
#[no_mangle]
pub unsafe extern "system" fn LabRecv(
    socket: usize,
    bytes: *mut u8,
    length: i32,
    flags: i32,
) -> i32 {
    let result = recv(socket, bytes, length, flags);
    let error = super::WSAGetLastError();
    if is_game(socket) {
        LabTrace.recvs.fetch_add(1, Relaxed);
        // MSG_PEEK does not consume stream bytes.
        if result > 0 && flags & 2 == 0 {
            LabTrace.received.fetch_add(result as u32, Relaxed);
            if result <= length && !bytes.is_null() {
                record(
                    2,
                    socket,
                    std::slice::from_raw_parts(bytes, result as usize),
                );
            }
            let _ = LabTrace
                .first_receive
                .compare_exchange(0, result as u32, Relaxed, Relaxed);
        }
        LabTrace.recv_result.store(result as u32, Relaxed);
        LabTrace.recv_error.store(error as u32, Relaxed);
    }
    super::WSASetLastError(error);
    result
}
/// # Safety
/// The caller must provide a Winsock socket handle (invalid handles pass through).
#[no_mangle]
pub unsafe extern "system" fn LabClose(socket: usize) -> i32 {
    let result = closesocket(socket);
    let error = super::WSAGetLastError();
    if is_game(socket) {
        LabTrace.closes.fetch_add(1, Relaxed);
        if result == 0 {
            record(4, socket, &[]);
        }
        if result == 0 || !matches!(error, 10035 | 10036 | 10004) {
            LabTrace.socket.store(u32::MAX, Relaxed);
        }
    }
    super::WSASetLastError(error);
    result
}
