//! Native NPC conversations. Choices and outcomes remain server-owned.
use crate::{Result, packet};
use encoding_rs::GBK;

#[derive(Clone, Debug)]
pub struct Message {
    pub data: u32,
    pub id: u16,
    pub link: u8,
    pub kind: u8,
    pub strings: Vec<String>,
    pub raw: Vec<u8>,
}
impl Message {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        packet::sized(bytes, 2032, 16)?;
        let count = usize::from(bytes[12]);
        if count > 16 {
            return Err("Too many NPC dialog strings".into());
        }
        let mut cursor = 13;
        let mut strings = Vec::new();
        for _ in 0..count {
            let length = usize::from(*bytes.get(cursor).ok_or("Missing NPC text length")?);
            cursor += 1;
            let value = bytes
                .get(cursor..cursor + length)
                .ok_or("Truncated NPC text")?;
            if value.contains(&0) {
                return Err("Embedded NUL in NPC dialog".into());
            }
            strings.push(packet::text(value)?);
            cursor += length;
        }
        if cursor + 3 != bytes.len() {
            return Err("Trailing NPC dialog data".into());
        }
        Ok(Self {
            data: packet::dword(bytes, 4)?,
            id: packet::word(bytes, 8)?,
            link: bytes[10],
            kind: bytes[11],
            strings,
            raw: bytes.to_vec(),
        })
    }
}
pub fn contact(identity: u32) -> Result<Vec<u8>> {
    if identity == 0 {
        return Err("Invalid NPC identity".into());
    }
    let mut bytes = vec![0; 16];
    bytes[..2].copy_from_slice(&16_u16.to_le_bytes());
    bytes[2..4].copy_from_slice(&2031_u16.to_le_bytes());
    bytes[4..8].copy_from_slice(&identity.to_le_bytes());
    Ok(bytes)
}
pub fn answer(link: u8, text: &str, limit: usize) -> Result<Vec<u8>> {
    let (encoded, _, failed) = GBK.encode(text);
    if failed || encoded.len() > limit.min(127) || encoded.iter().any(|b| *b < 32) {
        return Err("NPC input exceeds its original byte limit or encoding".into());
    }
    let mut bytes = vec![0; 16];
    bytes[2..4].copy_from_slice(&2032_u16.to_le_bytes());
    bytes[10] = link;
    bytes[11] = 101;
    if !text.is_empty() {
        bytes[12] = 1;
        bytes.truncate(13);
        bytes.push(encoded.len() as u8);
        bytes.extend_from_slice(&encoded);
        bytes.extend_from_slice(&[0; 3]);
    }
    let size = bytes.len() as u16;
    bytes[..2].copy_from_slice(&size.to_le_bytes());
    Ok(bytes)
}
#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub revision: u64,
    pub npc: u32,
    pub epoch: u64,
    pub visible: bool,
    pub awaiting: bool,
    pub text: String,
    pub options: Vec<(u8, String)>,
    pub input: Option<(u8, usize, String)>,
    pub portrait: Option<(u16, u32)>,
}
#[derive(Clone, Default)]
pub struct Conversation {
    pub view: Snapshot,
    active: bool,
    parts: usize,
    staging: Snapshot,
}
impl Conversation {
    pub fn begin(&mut self, npc: u32, epoch: u64) {
        let revision = self.view.revision.wrapping_add(1);
        self.view = Snapshot {
            revision,
            npc,
            epoch,
            visible: true,
            awaiting: true,
            ..Snapshot::default()
        };
        self.staging = Snapshot::default();
        self.active = true;
        self.parts = 0;
    }
    pub fn clear(&mut self) {
        let revision = self.view.revision.wrapping_add(1);
        *self = Self::default();
        self.view.revision = revision;
    }
    pub fn receive(&mut self, message: Message) -> Result<()> {
        if !self.active {
            return Ok(());
        }
        self.parts += 1;
        if self.parts > 128 {
            return Err("NPC dialog exceeds packet bound".into());
        }
        let text = message.strings.join("");
        match message.kind {
            1 => self.staging.text.push_str(&text),
            2 => {
                if let Some(option) = self
                    .staging
                    .options
                    .iter_mut()
                    .find(|o| o.0 == message.link)
                {
                    option.1 = text;
                } else {
                    self.staging.options.push((message.link, text));
                }
            }
            3 => {
                self.staging.input =
                    Some((message.link, usize::from(message.id).clamp(1, 127), text))
            }
            4 => self.staging.portrait = Some((message.id, message.data)),
            100 => {
                let mut next = std::mem::take(&mut self.staging);
                next.npc = self.view.npc;
                next.epoch = self.view.epoch;
                next.revision = self.view.revision.wrapping_add(1);
                next.visible =
                    !next.text.is_empty() || !next.options.is_empty() || next.input.is_some();
                self.view = next;
                self.parts = 0;
            }
            _ => {}
        }
        if self.staging.text.len() > 8192
            || self.staging.options.len() > 32
            || self.staging.options.iter().any(|o| o.1.len() > 1024)
        {
            return Err("NPC dialog exceeds presentation bounds".into());
        }
        Ok(())
    }
    pub fn reply(&mut self, revision: u64, link: u8, text: &str) -> Result<Vec<u8>> {
        if revision != self.view.revision
            || !self.active
            || !self.view.visible
            || self.view.awaiting
        {
            return Err("NPC dialog page is no longer current".into());
        }
        if link != 255
            && !self.view.options.iter().any(|o| o.0 == link)
            && self.view.input.as_ref().is_none_or(|i| i.0 != link)
        {
            return Err("NPC did not offer this choice".into());
        }
        let input = self.view.input.as_ref().filter(|i| i.0 == link);
        let bytes = answer(
            link,
            if input.is_some() { text } else { "" },
            input.map_or(0, |i| i.1),
        )?;
        self.view.visible = false;
        self.view.awaiting = true;
        self.view.revision = self.view.revision.wrapping_add(1);
        self.staging = Snapshot::default();
        self.parts = 0;
        if link == 255 {
            self.active = false;
        }
        Ok(bytes)
    }
    pub fn cancel(&mut self, revision: u64) -> Result<Option<Vec<u8>>> {
        if revision != self.view.revision {
            return Ok(None);
        }
        let active = self.active;
        self.clear();
        if active {
            Ok(Some(answer(255, "", 0)?))
        } else {
            Ok(None)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn message(kind: u8, link: u8, text: &str) -> Message {
        let mut bytes = answer(link, text, 127).unwrap();
        bytes[11] = kind;
        Message::decode(&bytes).unwrap()
    }
    #[test]
    fn original_string_table_has_count_at_twelve_and_three_trailing_bytes() {
        let mut bytes = vec![
            0x14, 0, 0xf0, 7, 0, 0, 0, 0, 0, 0, 0xff, 1, 1, 3, b'H', b'i', b'!', 0, 0, 0,
        ];
        let value = Message::decode(&bytes).unwrap();
        assert_eq!(value.strings, ["Hi!"]);
        assert_eq!(value.raw, bytes);
        for end in 0..bytes.len() {
            assert!(Message::decode(&bytes[..end]).is_err());
        }
        bytes[13] = 255;
        assert!(Message::decode(&bytes).is_err());
        assert_eq!(
            contact(123).unwrap(),
            [16, 0, 0xef, 7, 123, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        assert!(contact(0).is_err());
        assert_eq!(
            answer(255, "", 0).unwrap(),
            [16, 0, 0xf0, 7, 0, 0, 0, 0, 0, 0, 255, 101, 0, 0, 0, 0]
        );
    }
    #[test]
    fn native_input_limit_counts_encoded_bytes_and_rejects_controls() {
        assert!(answer(1, &"x".repeat(127), 127).is_ok());
        assert!(answer(1, &"x".repeat(128), 128).is_err());
        assert!(answer(1, "中文", 3).is_err());
        assert!(answer(1, "中文", 4).is_ok());
        assert!(answer(1, "\n", 127).is_err());
        assert!(answer(1, "😀", 127).is_err());
        assert_eq!(
            Message::decode(&answer(1, "name", 10).unwrap())
                .unwrap()
                .strings,
            ["name"]
        );
    }
    #[test]
    fn pages_publish_atomically_and_reject_stale_or_unoffered_choices() {
        let mut state = Conversation::default();
        state.begin(10080, 3);
        let first = state.view.revision;
        state.receive(message(1, 255, "Hello~there")).unwrap();
        state.receive(message(2, 7, "Continue")).unwrap();
        assert!(state.view.awaiting);
        assert!(state.reply(first, 7, "").is_err());
        state.receive(message(100, 255, "")).unwrap();
        let rev = state.view.revision;
        assert_eq!(state.view.text, "Hello~there");
        assert_eq!(state.view.epoch, 3);
        assert!(state.reply(first, 7, "").is_err());
        assert!(state.reply(rev, 8, "").is_err());
        state.reply(rev, 7, "").unwrap();
        assert!(state.view.awaiting);
        assert!(state.reply(rev, 7, "").is_err());
        state.cancel(state.view.revision).unwrap();
        state.receive(message(1, 255, "Late")).unwrap();
        state.receive(message(100, 255, "")).unwrap();
        assert!(!state.view.visible);
    }
    #[test]
    fn malformed_and_oversized_pages_are_bounded() {
        let mut state = Conversation::default();
        state.begin(1, 0);
        for i in 0..32 {
            state.receive(message(2, i, "Choice")).unwrap();
        }
        assert!(state.receive(message(2, 32, "Too many")).is_err());
        let mut bytes = answer(1, "hi", 127).unwrap();
        bytes[14] = 0;
        assert!(Message::decode(&bytes).is_err());
    }
}
