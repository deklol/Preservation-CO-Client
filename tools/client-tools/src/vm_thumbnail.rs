//! Decode Hyper-V's raw RGB565 thumbnails without a platform graphics dependency.
use crate::Result;
use image::ImageEncoder;
use std::{ffi::OsString, fs, io::Write};

fn decode(bytes: &[u8], width: u32, height: u32) -> Result<Vec<u8>> {
    if width == 0 || height == 0 || width > 4096 || height > 4096 {
        return Err("VM thumbnail dimensions must be 1..4096".into());
    }
    let pixels = (width as usize) * (height as usize);
    let offset = match bytes.len() {
        len if len == pixels * 2 => 0,
        len if len == pixels * 2 + 4 => {
            if u16::from_le_bytes([bytes[0], bytes[1]]) == 0
                || u16::from_le_bytes([bytes[2], bytes[3]]) == 0
            {
                return Err("Invalid native-display dimensions in VM thumbnail header".into());
            }
            4
        }
        _ => return Err("Unexpected VM thumbnail length".into()),
    };
    let mut rgb = Vec::with_capacity(pixels * 3);
    for pixel in bytes[offset..].chunks_exact(2) {
        let value = u16::from_le_bytes([pixel[0], pixel[1]]);
        rgb.extend_from_slice(&[
            (((value >> 11) & 31) * 255 / 31) as u8,
            (((value >> 5) & 63) * 255 / 63) as u8,
            ((value & 31) * 255 / 31) as u8,
        ]);
    }
    Ok(rgb)
}

pub fn run(args: &[OsString]) -> Result<()> {
    if args.len() != 4 {
        return Err(
            "usage: client-tools decode-vm-thumbnail <raw> <new.png> <width> <height>".into(),
        );
    }
    if fs::metadata(&args[0])?.len() > 4096 * 4096 * 2 + 4 {
        return Err("VM thumbnail is too large".into());
    }
    let width = args[2].to_str().ok_or("Invalid width")?.parse()?;
    let height = args[3].to_str().ok_or("Invalid height")?.parse()?;
    let rgb = decode(&fs::read(&args[0])?, width, height)?;
    let file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&args[1])?;
    let mut writer = std::io::BufWriter::new(file);
    image::codecs::png::PngEncoder::new(&mut writer).write_image(
        &rgb,
        width,
        height,
        image::ExtendedColorType::Rgb8,
    )?;
    writer.flush()?;
    println!("Decoded {width}x{height} VM thumbnail");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rgb565_colors_and_optional_native_size_header_are_exact() {
        let raw = [0x00, 0xf8, 0xe0, 0x07, 0x1f, 0x00];
        assert_eq!(
            decode(&raw, 3, 1).unwrap(),
            [255, 0, 0, 0, 255, 0, 0, 0, 255]
        );
        let header = [0x80, 0x07, 0x38, 0x04]; // Native display is 1920x1080, independent of thumbnail size.
        let with_header = [header.as_slice(), raw.as_slice()].concat();
        assert_eq!(
            decode(&with_header, 3, 1).unwrap(),
            decode(&raw, 3, 1).unwrap()
        );
        assert!(decode(&raw[..5], 3, 1).is_err());
        assert!(decode(&raw, 0, 1).is_err());
        assert!(decode(&raw, 4097, 1).is_err());
    }
}
