//! Native Conquer TME sequence records (0x48745e / 0x4875d4).
#[derive(Clone, Debug)]
pub struct Entry {
    pub effect: String,
    pub delay_ms: u32,
    pub parameter: i32,
    pub offset: [f32; 2],
    pub raw: [u8; 144],
}
#[derive(Clone, Debug)]
pub struct Sequence {
    pub entries: Vec<Entry>,
}
impl Entry {
    /// Native 0x491b55 quantizes the direction before scaling the distance.
    pub fn directed_offset(&self, delta: [f32; 2]) -> [f32; 2] {
        let length = delta[0].hypot(delta[1]);
        if length < 0.001 {
            return [0.; 2];
        }
        let ratio = if delta[1].abs() < 0.001 {
            2.
        } else {
            (delta[0] / delta[1]).abs().min(2.)
        };
        let scale = 16. + ratio * 8.;
        delta.map(|n| ((n / length * scale).trunc() * (self.offset[0] / 32.).abs()).trunc())
    }
}
impl Sequence {
    pub fn parse(bytes: &[u8]) -> Result<Self, Box<dyn std::error::Error>> {
        let count =
            u32::from_le_bytes(bytes.get(..4).ok_or("Truncated TME header")?.try_into()?) as usize;
        if count > 256 || bytes.len() != 4 + count * 144 {
            return Err("Invalid native TME count/size".into());
        }
        let mut entries = Vec::with_capacity(count);
        for row in bytes[4..].chunks_exact(144) {
            let end = row[..128]
                .iter()
                .position(|b| *b == 0)
                .ok_or("Unterminated TME name")?;
            let effect = std::str::from_utf8(&row[..end])?;
            if effect.is_empty() || effect.len() > 127 || effect.chars().any(char::is_control) {
                return Err("Invalid TME effect name".into());
            }
            let word = |o| i32::from_le_bytes(row[o..o + 4].try_into().expect("checked TME row"));
            let delay = word(128);
            let x = word(136);
            let y = word(140);
            if !(0..=60_000).contains(&delay)
                || !(0..=60_000).contains(&word(132))
                || x.unsigned_abs() > 32_768
                || y.unsigned_abs() > 32_768
            {
                return Err("TME timing/offset outside bounded profile".into());
            }
            entries.push(Entry {
                effect: effect.to_owned(),
                delay_ms: delay as u32,
                parameter: word(132),
                offset: [-(x as f32), y as f32],
                raw: row.try_into()?,
            });
        }
        Ok(Self { entries })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_sequence_keeps_padding_and_negates_authored_x() {
        let mut b = vec![0xcc; 148];
        b[..4].copy_from_slice(&1u32.to_le_bytes());
        b[4..15].copy_from_slice(b"swordgas-m\0");
        b[132..136].copy_from_slice(&50i32.to_le_bytes());
        b[136..140].copy_from_slice(&0i32.to_le_bytes());
        b[140..144].copy_from_slice(&60i32.to_le_bytes());
        b[144..148].copy_from_slice(&25i32.to_le_bytes());
        let s = Sequence::parse(&b).unwrap();
        assert_eq!(s.entries[0].effect, "swordgas-m");
        assert_eq!(s.entries[0].offset, [-60., 25.]);
        assert_eq!(s.entries[0].delay_ms, 50);
        assert_eq!(s.entries[0].raw[127], 0xcc);
        assert!(Sequence::parse(&b[..147]).is_err());
        let row = &s.entries[0];
        assert_eq!(row.directed_offset([64., 0.]), [60., 0.]);
        assert_eq!(row.directed_offset([0., -64.]), [0., -30.]);
        assert_eq!(row.directed_offset([64., 32.]), [52., 26.]);
        assert_eq!(row.directed_offset([0., 0.]), [0., 0.]);
        b[136..140].copy_from_slice(&(-1i32).to_le_bytes());
        assert!(Sequence::parse(&b).is_err());
    }
}
