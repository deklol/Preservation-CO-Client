//! Native LevExp.dat: seeded 128-byte XOR key and indexed rotation, not item DAT.
use crate::ContentError;
type Result<T> = std::result::Result<T, ContentError>;
fn invalid(detail: impl Into<String>) -> ContentError {
    ContentError::InvalidData {
        context: "LevExp.dat",
        detail: detail.into(),
    }
}
pub struct Table {
    rows: Vec<(u64, u32)>,
}
impl Table {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.is_empty() || bytes.len() > 64 * 1024 {
            return Err(invalid("Invalid experience table size"));
        }
        let mut seed = 1234_u32;
        let key: [u8; 128] = std::array::from_fn(|_| {
            seed = seed.wrapping_mul(214013).wrapping_add(2531011);
            (seed >> 16) as u8
        });
        let plain: Vec<_> = bytes
            .iter()
            .enumerate()
            .map(|(i, b)| (*b ^ key[i % 128]).rotate_right((i % 8) as u32))
            .collect();
        Self::text(std::str::from_utf8(&plain).map_err(|e| invalid(e.to_string()))?)
    }
    fn text(text: &str) -> Result<Self> {
        let mut rows = vec![(0, 0)];
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            let fields: Vec<_> = line.split_whitespace().collect();
            if fields.len() != 3 || rows.len() >= 150 {
                return Err(invalid("Invalid native experience record"));
            }
            let level = fields[0]
                .parse::<usize>()
                .map_err(|e| invalid(e.to_string()))?;
            if level != rows.len() {
                return Err(invalid("Nonsequential experience table"));
            }
            rows.push((
                fields[1]
                    .parse::<u64>()
                    .map_err(|e| invalid(e.to_string()))?,
                fields[2]
                    .parse::<u32>()
                    .map_err(|e| invalid(e.to_string()))?,
            ));
        }
        if rows.len() < 3
            || rows.last().is_none_or(|r| r.0 != 0)
            || rows[1..rows.len() - 1].iter().any(|r| r.0 == 0)
        {
            return Err(invalid("Missing experience cap or threshold"));
        }
        Ok(Self { rows })
    }
    pub fn maximum(&self, level: u8) -> Option<u64> {
        if level == 0 {
            return None;
        }
        self.rows.get(usize::from(level)).map(|r| r.0)
    }
    pub fn level_count(&self) -> usize {
        self.rows.len() - 1
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn experience_preserves_wide_thresholds_and_rejects_gaps_duplicates_and_truncated_caps() {
        let t = Table::text("1 8589134588 2\n2 0 0\n").unwrap();
        assert_eq!(t.maximum(1), Some(8589134588));
        assert_eq!(t.maximum(2), Some(0));
        assert_eq!(t.maximum(200), None);
        assert_eq!(t.maximum(0), None);
        assert_eq!(t.level_count(), 2);
        for text in [
            "",
            "1 10 2",
            "1 10 2\n1 0 0",
            "2 0 0",
            "1 0 0\n2 0 0",
            "1 10 2 3\n2 0 0",
        ] {
            assert!(Table::text(text).is_err());
        }
        for bytes in [&[][..], &[0][..], &[255; 16][..]] {
            assert!(Table::parse(bytes).is_err());
        }
    }
}
