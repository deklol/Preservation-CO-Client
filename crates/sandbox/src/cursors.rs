//! Bounded Windows CUR/ANI readers, presented through winit on Windows and Linux.
use crate::assets::{Assets, Result};
use std::time::Duration;
use winit::{
    event_loop::ActiveEventLoop,
    window::{CursorIcon, CustomCursor, Window},
};
#[derive(Clone)]
pub struct Frame {
    pub rgba: Vec<u8>,
    pub width: u16,
    pub height: u16,
    pub hotspot: [u16; 2],
}
fn u16at(b: &[u8], p: usize) -> Result<u16> {
    Ok(u16::from_le_bytes(
        b.get(p..p + 2).ok_or("Truncated cursor u16")?.try_into()?,
    ))
}
fn u32at(b: &[u8], p: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(
        b.get(p..p + 4).ok_or("Truncated cursor u32")?.try_into()?,
    ))
}
pub fn cur(b: &[u8]) -> Result<Frame> {
    if b.len() < 22
        || b.len() > 2 * 1024 * 1024
        || u16at(b, 0)? != 0
        || ![1, 2].contains(&u16at(b, 2)?)
        || !(1..=32).contains(&u16at(b, 4)?)
    {
        return Err("Invalid CUR directory".into());
    }
    let w = match *b.get(6).ok_or("Missing cursor size")? {
        0 => 256,
        n => u16::from(n),
    };
    let h = match b[7] {
        0 => 256,
        n => u16::from(n),
    };
    let hotspot = if u16at(b, 2)? == 2 {
        [u16at(b, 10)?, u16at(b, 12)?]
    } else {
        [0, 0]
    };
    if hotspot[0] >= w || hotspot[1] >= h {
        return Err("Cursor hotspot outside image".into());
    }
    let length = u32at(b, 14)? as usize;
    let offset = u32at(b, 18)? as usize;
    let end = offset.checked_add(length).ok_or("Cursor offset overflow")?;
    if offset < 22 {
        return Err("Cursor image overlaps directory".into());
    }
    let dib = b.get(offset..end).ok_or("Truncated cursor image")?;
    let header = u32at(dib, 0)? as usize;
    if !(40..=124).contains(&header)
        || header > dib.len()
        || u32at(dib, 4)? != u32::from(w)
        || u32at(dib, 8)? != u32::from(h) * 2
        || u16at(dib, 12)? != 1
        || u32at(dib, 16)? != 0
    {
        return Err("Unsupported cursor DIB".into());
    }
    let depth = u16at(dib, 14)? as usize;
    if ![1, 4, 8, 24, 32].contains(&depth) {
        return Err("Unsupported cursor depth".into());
    }
    let colors = if depth <= 8 {
        let specified = u32at(dib, 32)? as usize;
        if specified == 0 {
            1 << depth
        } else {
            specified
        }
    } else {
        0
    };
    if colors > 256 {
        return Err("Cursor palette too large".into());
    }
    let start = header + colors * 4;
    let row = (usize::from(w) * depth).div_ceil(32) * 4;
    let mask_row = usize::from(w).div_ceil(32) * 4;
    let pixels = row * usize::from(h);
    let mask_start = start + pixels;
    if dib.len() < mask_start + mask_row * usize::from(h) {
        return Err("Truncated cursor pixels or mask".into());
    }
    let alpha_present = depth == 32
        && (0..usize::from(h))
            .any(|y| (0..usize::from(w)).any(|x| dib[start + y * row + x * 4 + 3] != 0));
    let mut rgba = vec![0; usize::from(w) * usize::from(h) * 4];
    for y in 0..usize::from(h) {
        let sy = usize::from(h) - 1 - y;
        for x in 0..usize::from(w) {
            let pos = start + sy * row;
            let rgb = if depth <= 8 {
                let index = match depth {
                    1 => (dib[pos + x / 8] >> (7 - x % 8)) & 1,
                    4 => (dib[pos + x / 2] >> (if x % 2 == 0 { 4 } else { 0 })) & 15,
                    _ => dib[pos + x],
                } as usize;
                if index >= colors {
                    return Err("Cursor palette index out of range".into());
                }
                let p = header + index * 4;
                [dib[p + 2], dib[p + 1], dib[p], 255]
            } else {
                let p = pos + x * (depth / 8);
                [
                    dib[p + 2],
                    dib[p + 1],
                    dib[p],
                    if alpha_present { dib[p + 3] } else { 255 },
                ]
            };
            let p = (y * usize::from(w) + x) * 4;
            rgba[p..p + 4].copy_from_slice(&rgb);
            if dib[mask_start + sy * mask_row + x / 8] & (0x80 >> (x % 8)) != 0 {
                rgba[p + 3] = 0;
            }
        }
    }
    Ok(Frame {
        rgba,
        width: w,
        height: h,
        hotspot,
    })
}
pub struct Animation {
    pub frames: Vec<Frame>,
    pub sequence: Vec<usize>,
    pub rates: Vec<u32>,
}
pub fn ani(b: &[u8]) -> Result<Animation> {
    if b.len() > 4 * 1024 * 1024
        || b.get(..4) != Some(b"RIFF")
        || b.get(8..12) != Some(b"ACON")
        // The supplied ANI stores total file length rather than RIFF payload length.
        || ![b.len(),b.len().saturating_sub(8)].contains(&(u32at(b,4)? as usize))
    {
        return Err("Invalid ANI container".into());
    }
    let mut frames = Vec::new();
    let mut sequence = Vec::new();
    let mut rates = Vec::new();
    let mut steps = 0;
    let mut default_rate = 10;
    let mut declared_frames = 0;
    let mut at = 12;
    while at < b.len() {
        let size = u32at(b, at + 4)? as usize;
        let end = at.checked_add(8 + size).ok_or("ANI size overflow")?;
        let data = b.get(at + 8..end).ok_or("Truncated ANI chunk")?;
        match &b[at..at + 4] {
            b"anih" => {
                if data.len() != 36 {
                    return Err("Invalid ANI header".into());
                }
                declared_frames = u32at(data, 4)? as usize;
                steps = u32at(data, 8)? as usize;
                default_rate = u32at(data, 28)?;
                if declared_frames == 0 || declared_frames > 128 || steps == 0 || steps > 512 {
                    return Err("ANI frame count exceeds bound".into());
                }
            }
            b"rate" | b"seq " => {
                if !size.is_multiple_of(4) || size > 512 * 4 {
                    return Err("Invalid ANI sequence size".into());
                }
                let entries = (0..size / 4)
                    .map(|i| u32at(data, i * 4))
                    .collect::<Result<Vec<_>>>()?;
                if &b[at..at + 4] == b"rate" {
                    rates = entries
                } else {
                    sequence = entries.into_iter().map(|n| n as usize).collect()
                }
            }
            b"LIST" if data.get(..4) == Some(b"fram") => {
                let mut pos = 4;
                while pos < data.len() {
                    let len = u32at(data, pos + 4)? as usize;
                    let end = pos.checked_add(8 + len).ok_or("ANI icon overflow")?;
                    let icon = data.get(pos + 8..end).ok_or("Truncated ANI icon")?;
                    if &data[pos..pos + 4] == b"icon" {
                        if frames.len() >= 128 {
                            return Err("Too many ANI frames".into());
                        }
                        frames.push(cur(icon)?)
                    }
                    pos = end + (len % 2);
                }
            }
            _ => {}
        }
        at = end + (size % 2);
    }
    if frames.len() != declared_frames || steps == 0 {
        return Err("ANI frame count mismatch".into());
    }
    if sequence.is_empty() {
        sequence = (0..steps).map(|i| i % frames.len()).collect()
    }
    if rates.is_empty() {
        rates = vec![default_rate; steps]
    }
    if sequence.len() != steps
        || rates.len() != steps
        || sequence.iter().any(|i| *i >= frames.len())
        || rates.iter().any(|n| *n == 0 || *n > 600)
    {
        return Err("Invalid ANI playback sequence".into());
    }
    Ok(Animation {
        frames,
        sequence,
        rates,
    })
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Normal,
    Button,
    Text,
    Pickup,
    Npc,
    Repair,
}
pub struct Cursors {
    fix: CustomCursor,
    npc: Vec<CustomCursor>,
    npc_sequence: Vec<usize>,
    npc_rates: Vec<u32>,
    pickup: Vec<CustomCursor>,
    pickup_sequence: Vec<usize>,
    pickup_rates: Vec<u32>,
    normal: Vec<CustomCursor>,
    button: CustomCursor,
    sequence: Vec<usize>,
    rates: Vec<u32>,
    current: Option<usize>,
}
pub fn export_pickup(assets: &mut Assets, output: &std::path::Path) -> Result<()> {
    let animation = ani(&assets.read("data/Cursor/pickup.ani")?)?;
    std::fs::write(
        output.join("pickup-cursor.json"),
        serde_json::to_vec_pretty(&serde_json::json!({
            "source":"data/Cursor/pickup.ani", "frames":animation.frames.len(),
            "sequence":animation.sequence, "ratesJiffies":animation.rates,
            "hotspots":animation.frames.iter().map(|f|f.hotspot).collect::<Vec<_>>(),
        }))?,
    )?;
    for (i, f) in animation.frames.into_iter().enumerate() {
        image::RgbaImage::from_raw(u32::from(f.width), u32::from(f.height), f.rgba)
            .ok_or("Invalid decoded cursor size")?
            .save(output.join(format!("pickup-cursor-{i}.png")))?;
    }
    let npc = ani(&assets.read("data/Cursor/Npc.ani")?)?;
    std::fs::write(
        output.join("npc-cursor.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"source":"data/Cursor/Npc.ani","frames":npc.frames.len(),"sequence":npc.sequence,"ratesJiffies":npc.rates}),
        )?,
    )?;
    for (i, frame) in npc.frames.into_iter().enumerate() {
        image::RgbaImage::from_raw(u32::from(frame.width), u32::from(frame.height), frame.rgba)
            .ok_or("Invalid NPC cursor size")?
            .save(output.join(format!("npc-cursor-{i}.png")))?;
    }
    let fix = cur(&assets.read("data/Cursor/Fix.cur")?)?;
    image::RgbaImage::from_raw(u32::from(fix.width), u32::from(fix.height), fix.rgba)
        .ok_or("Invalid repair cursor size")?
        .save(output.join("repair-cursor.png"))?;
    Ok(())
}
impl Cursors {
    pub fn load(assets: &mut Assets, event_loop: &ActiveEventLoop) -> Result<Self> {
        let animation = ani(&assets.read("data/Cursor/Normal.ani")?)?;
        let button = cur(&assets.read("data/Cursor/Button.cur")?)?;
        let pickup = ani(&assets.read("data/Cursor/pickup.ani")?)?;
        let npc = ani(&assets.read("data/Cursor/Npc.ani")?)?;
        let fix = cur(&assets.read("data/Cursor/Fix.cur")?)?;
        let convert = |f: Frame| -> Result<CustomCursor> {
            Ok(event_loop.create_custom_cursor(CustomCursor::from_rgba(
                f.rgba,
                f.width,
                f.height,
                f.hotspot[0],
                f.hotspot[1],
            )?))
        };
        let normal = animation
            .frames
            .into_iter()
            .map(convert)
            .collect::<Result<Vec<_>>>()?;
        Ok(Self {
            fix: convert(fix)?,
            npc: npc
                .frames
                .into_iter()
                .map(convert)
                .collect::<Result<Vec<_>>>()?,
            npc_sequence: npc.sequence,
            npc_rates: npc.rates,
            pickup: pickup
                .frames
                .into_iter()
                .map(convert)
                .collect::<Result<Vec<_>>>()?,
            pickup_sequence: pickup.sequence,
            pickup_rates: pickup.rates,
            normal,
            button: convert(button)?,
            sequence: animation.sequence,
            rates: animation.rates,
            current: None,
        })
    }
    pub fn update(&mut self, window: &Window, now: Duration, kind: Kind) {
        let text = kind == Kind::Text;
        let button = kind == Kind::Button;
        let pickup = kind == Kind::Pickup;
        let npc = kind == Kind::Npc;
        let index = if text {
            usize::MAX
        } else if button {
            usize::MAX - 1
        } else if kind == Kind::Repair {
            usize::MAX - 2
        } else {
            let rates = if npc {
                &self.npc_rates
            } else if pickup {
                &self.pickup_rates
            } else {
                &self.rates
            };
            let sequence = if npc {
                &self.npc_sequence
            } else if pickup {
                &self.pickup_sequence
            } else {
                &self.sequence
            };
            let total: u64 = rates.iter().map(|n| u64::from(*n)).sum();
            let mut tick = (now.as_millis() as u64 * 60 / 1000) % total;
            let mut step = 0;
            for (i, rate) in rates.iter().enumerate() {
                if tick < u64::from(*rate) {
                    step = i;
                    break;
                }
                tick -= u64::from(*rate)
            }
            sequence[step]
                + if npc {
                    2048
                } else if pickup {
                    1024
                } else {
                    0
                }
        };
        if self.current == Some(index) {
            return;
        }
        self.current = Some(index);
        if text {
            window.set_cursor(CursorIcon::Text)
        } else if button {
            window.set_cursor(self.button.clone())
        } else if kind == Kind::Repair {
            window.set_cursor(self.fix.clone())
        } else if npc {
            window.set_cursor(self.npc[index - 2048].clone())
        } else if pickup {
            window.set_cursor(self.pickup[index - 1024].clone())
        } else {
            window.set_cursor(self.normal[index].clone())
        }
    }
    /// The OS may replace the active cursor when focus or pointer ownership changes.
    pub fn invalidate(&mut self) {
        self.current = None;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn malformed_cursor_offsets_and_hotspots_are_rejected() {
        for b in [vec![], vec![0; 22], b"RIFF\0\0\0\0ACON".to_vec()] {
            assert!(cur(&b).is_err());
            assert!(ani(&b).is_err());
        }
    }
    #[test]
    fn dib_mask_and_hotspot_are_preserved() {
        let mut b = vec![0u8; 22 + 40 + 8];
        b[2] = 2;
        b[4] = 1;
        b[6] = 1;
        b[7] = 1;
        b[14..18].copy_from_slice(&48u32.to_le_bytes());
        b[18..22].copy_from_slice(&22u32.to_le_bytes());
        b[22..26].copy_from_slice(&40u32.to_le_bytes());
        b[26..30].copy_from_slice(&1u32.to_le_bytes());
        b[30..34].copy_from_slice(&2u32.to_le_bytes());
        b[34] = 1;
        b[36] = 32;
        b[62..66].copy_from_slice(&[10, 20, 30, 255]);
        assert_eq!(cur(&b).unwrap().rgba, vec![30, 20, 10, 255]);
        for length in 0..b.len() {
            assert!(cur(&b[..length]).is_err());
        }
        b[66] = 128;
        assert_eq!(cur(&b).unwrap().rgba[3], 0);
        b[10] = 2;
        assert!(cur(&b).is_err());
    }
}
