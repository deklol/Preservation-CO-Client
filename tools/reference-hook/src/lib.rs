//! Original 5065 reference lab only. No password or packet transformations.
pub mod pe;
pub mod wire;

#[cfg(windows)]
mod trace;
#[cfg(windows)]
pub use trace::*;

/// Return a private copy of an IPv4 sockaddr; never mutate the caller's buffer.
/// Route only account login. Native MsgServer treats loopback game connections
/// differently, so preserve the game endpoint supplied by the account redirect.
pub fn route(address: &[u8]) -> Option<[u8; 16]> {
    if address.len() < 16 || u16::from_le_bytes([address[0], address[1]]) != 2 {
        return None;
    }
    let port = u16::from_be_bytes([address[2], address[3]]);
    if port != 9958 {
        return None;
    }
    let mut copy = [0; 16];
    copy.copy_from_slice(&address[..16]);
    copy[4..8].copy_from_slice(&[127, 0, 0, 1]);
    Some(copy)
}

#[cfg(windows)]
#[link(name = "ws2_32")]
extern "system" {
    fn connect(socket: usize, address: *const u8, length: i32) -> i32;
    fn WSAGetLastError() -> i32;
    fn WSASetLastError(error: i32);
}

/// Installed by our launcher into verified import slots, outside loader lock.
/// The actual connect call remains Winsock's, including its last-error result.
///
/// # Safety
/// The caller must meet the Winsock connect pointer/length contract.
#[cfg(windows)]
#[no_mangle]
pub unsafe extern "system" fn LabConnect(socket: usize, address: *const u8, length: i32) -> i32 {
    if !address.is_null() && length >= 16 {
        // Read only the fixed sockaddr_in, even for a larger caller buffer.
        let original = std::slice::from_raw_parts(address, 16);
        if u16::from_le_bytes([original[0], original[1]]) == 2 {
            let game = u16::from_be_bytes([original[2], original[3]]) == 5816;
            trace::connecting(socket, game);
            let result = match route(original) {
                Some(copy) => connect(socket, copy.as_ptr(), 16),
                None => connect(socket, address, length),
            };
            let error = WSAGetLastError();
            trace::connected(game, result, error);
            WSASetLastError(error);
            return result;
        }
    }
    connect(socket, address, length)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_ports_and_source_preservation() {
        let mut input = [0xa5; 16];
        input[..2].copy_from_slice(&2u16.to_le_bytes());
        input[2..4].copy_from_slice(&9958u16.to_be_bytes());
        input[4..8].copy_from_slice(&[10, 50, 65, 99]);
        let saved = input;
        let result = route(&input).unwrap();
        assert_eq!(input, saved);
        assert_eq!(&result[4..8], &[127, 0, 0, 1]);
        assert_eq!(&result[..4], &input[..4]);
        assert_eq!(&result[8..], &input[8..]);
    }

    #[test]
    fn unrelated_families_ports_and_short_buffers_pass_through() {
        assert!(route(&[0; 15]).is_none());
        let mut input = [0; 16];
        input[..2].copy_from_slice(&2u16.to_le_bytes());
        input[2..4].copy_from_slice(&9959u16.to_be_bytes());
        assert!(route(&input).is_none());
        input[2..4].copy_from_slice(&5816u16.to_be_bytes());
        input[4..8].copy_from_slice(&[10, 50, 65, 2]);
        assert!(
            route(&input).is_none(),
            "Native game redirect must be preserved"
        );
        input[..2].copy_from_slice(&23u16.to_le_bytes());
        input[2..4].copy_from_slice(&9958u16.to_be_bytes());
        assert!(route(&input).is_none());
    }
}
