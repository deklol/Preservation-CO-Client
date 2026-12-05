//! Bounded passive guild status. Native client receiver: 0x4e6c39.
use crate::{Result, packet};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Guild {
    pub identity: u32,
    pub rank: u8,
    pub leader: String,
    pub name: Option<String>,
    pub raw: Vec<u8>,
}
impl Guild {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        packet::sized(bytes, 1106, 37)?;
        if bytes.len() > 128 {
            return Err("Excessive guild status payload".into());
        }
        let leader = packet::text(packet::fixed(bytes, 21)?)?;
        Ok(Self {
            identity: packet::dword(bytes, 4)?,
            rank: bytes[20],
            leader,
            name: None,
            raw: bytes.to_vec(),
        })
    }
    pub fn position(&self) -> String {
        if self.identity == 0 {
            return "--".into();
        }
        match self.rank {
            100 => "Guild Leader".into(),
            90 => "Deputy Leader".into(),
            50 => "Member".into(),
            1 => "--".into(),
            rank => format!("Rank {rank}"),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn guild_status_preserves_unknown_tail_and_bounds_native_leader_name() {
        let mut b = vec![0; 40];
        b[0] = 40;
        b[2..4].copy_from_slice(&1106_u16.to_le_bytes());
        b[4] = 42;
        b[20] = 100;
        b[21..27].copy_from_slice(b"Leader");
        b[39] = 0xab;
        let guild = Guild::decode(&b).unwrap();
        assert_eq!(guild.leader, "Leader");
        assert_eq!(guild.position(), "Guild Leader");
        assert_eq!(guild.raw[39], 0xab);
        for end in 0..37 {
            assert!(Guild::decode(&b[..end]).is_err());
        }
        b[21..37].fill(b'x');
        assert!(Guild::decode(&b).is_err());
    }
}
