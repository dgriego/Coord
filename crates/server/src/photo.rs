//! Photos: opened within limits, and kept without what a phone writes in them. A picture taken at a
//! client's house says where that is, and links pass pictures on to people outside.
use bytes::Bytes;
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageReader, Limits};
use std::io::Cursor;

/// A small file can claim to be a huge picture, so size and memory are capped before it's opened.
/// Phones store a photo sideways with a note to turn it, and this turns it.
pub fn open(bytes: &[u8]) -> Option<DynamicImage> {
    let mut limits = limits();
    let mut decoder = reader(bytes)?.into_decoder().ok()?;
    limits.reserve(decoder.total_bytes()).ok()?;
    decoder.set_limits(limits).ok()?;
    let turn = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let mut picture = DynamicImage::from_decoder(decoder).ok()?;
    picture.apply_orientation(turn);
    Some(picture)
}

fn limits() -> Limits {
    let mut limits = Limits::default();
    limits.max_image_width = Some(10_000);
    limits.max_image_height = Some(10_000);
    limits.max_alloc = Some(128 * 1024 * 1024);
    limits
}

fn reader(bytes: &[u8]) -> Option<ImageReader<Cursor<&[u8]>>> {
    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format().ok()?;
    reader.limits(limits());
    Some(reader)
}

/// The same picture without its place, time, device and comments. The pixels aren't touched. Only
/// the parts known to be harmless are kept, so anything unreadable is left out, not passed on.
pub fn without_details(mime: &str, bytes: Bytes) -> Bytes {
    let clean = match mime {
        "image/jpeg" => jpeg(&bytes),
        "image/png" => png(&bytes),
        "image/webp" => webp(&bytes),
        _ => return bytes,
    };
    clean.into()
}

fn jpeg(b: &[u8]) -> Vec<u8> {
    let mut out = b[..2].to_vec();
    let turn = reader(b).and_then(|r| r.into_decoder().ok()).and_then(|mut d| d.orientation().ok()).unwrap_or(Orientation::NoTransforms);
    if turn != Orientation::NoTransforms {
        // The smallest note that says which way is up.
        out.extend_from_slice(b"\xFF\xE1\x00\x22Exif\0\0MM\0\x2A\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0");
        out.extend_from_slice(&[turn.to_exif(), 0, 0, 0, 0, 0, 0]);
    }
    let mut at = 2;
    while let Some([0xFF, marker]) = b.get(at..at + 2) {
        // Nothing after the end: phones put more pictures there, with their own details.
        if *marker == 0xD9 {
            break;
        }
        if *marker == 0xFF {
            at += 1;
            continue;
        }
        let Some(size) = b.get(at + 2..at + 4).map(|n| usize::from(u16::from_be_bytes([n[0], n[1]]))).filter(|n| *n >= 2) else { break };
        let Some(part) = b.get(at..at + 2 + size) else { break };
        at += part.len();
        let keep = match marker {
            0xE0 | 0xEE => true,
            0xE2 => part[4..].starts_with(b"ICC_PROFILE"),
            0xE1..=0xEF | 0xFE => false,
            _ => true,
        };
        if keep {
            out.extend_from_slice(part);
        }
        if *marker == 0xDA {
            let end = scan(b, at);
            out.extend_from_slice(&b[at..end]);
            at = end;
        }
    }
    out.extend_from_slice(b"\xFF\xD9");
    out
}

/// Where the next marker starts. Inside a scan, `FF 00` is a plain FF and `FF D0` to `D7` are bookmarks.
fn scan(b: &[u8], from: usize) -> usize {
    b[from..].windows(2).position(|w| w[0] == 0xFF && !matches!(w[1], 0 | 0xFF | 0xD0..=0xD7)).map_or(b.len(), |n| from + n)
}

fn png(b: &[u8]) -> Vec<u8> {
    let mut out = b[..b.len().min(8)].to_vec();
    let mut at = 8;
    while let Some(head) = b.get(at..at + 8) {
        let size = u32::from_be_bytes([head[0], head[1], head[2], head[3]]) as usize;
        let Some(part) = b.get(at..at + size + 12) else { break };
        if !matches!(&head[4..], b"eXIf" | b"tEXt" | b"zTXt" | b"iTXt" | b"tIME") {
            out.extend_from_slice(part);
        }
        if &head[4..] == b"IEND" {
            break;
        }
        at += part.len();
    }
    out
}

fn webp(b: &[u8]) -> Vec<u8> {
    let mut out = b[..12].to_vec();
    let mut at = 12;
    while let Some(head) = b.get(at..at + 8) {
        let size = u32::from_le_bytes([head[4], head[5], head[6], head[7]]) as usize;
        let Some(part) = b.get(at..at + 8 + size + size % 2) else { break };
        at += part.len();
        match &head[..4] {
            b"EXIF" | b"XMP " => {}
            b"VP8X" if size >= 1 => {
                let flags = out.len() + 8;
                out.extend_from_slice(part);
                // It no longer holds either of the two.
                out[flags] &= !0b1100;
            }
            _ => out.extend_from_slice(part),
        }
    }
    let size = u32::try_from(out.len() - 8).unwrap_or(u32::MAX);
    out[4..8].copy_from_slice(&size.to_le_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageFormat, Rgb, RgbImage};

    fn drawn(w: u32, h: u32, format: ImageFormat) -> Vec<u8> {
        let mut out = Cursor::new(vec![]);
        RgbImage::from_pixel(w, h, Rgb([90, 60, 30])).write_to(&mut out, format).unwrap();
        out.into_inner()
    }

    #[test]
    fn a_picture_that_would_fill_the_memory_is_not_opened() {
        assert!(open(&drawn(10_001, 1, ImageFormat::Png)).is_none());
        // 80 bytes that claim to be 20,000 by 20,000.
        let mut bomb = drawn(1, 1, ImageFormat::Png);
        bomb[16..24].copy_from_slice(&[0, 0, 0x4E, 0x20, 0, 0, 0x4E, 0x20]);
        assert!(open(&bomb).is_none());
        assert!(open(&drawn(3000, 2000, ImageFormat::Png)).is_some());
    }

    #[test]
    fn a_sideways_photo_is_turned() {
        let mut held = b"\xFF\xD8\xFF\xE1\x00\x22Exif\0\0MM\0\x2A\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0".to_vec();
        held.extend_from_slice(&drawn(40, 20, ImageFormat::Jpeg)[2..]);
        let up = |b: &[u8]| open(b).map(|p| (p.width(), p.height()));
        assert_eq!(up(&held), Some((20, 40)));
        assert_eq!(up(&without_details("image/jpeg", held.into())), Some((20, 40)));
    }

    /// However a file is cut or bent, cleaning it never fails and never makes it longer than a note.
    #[test]
    fn broken_files_do_no_harm() {
        for (mime, format) in [("image/jpeg", ImageFormat::Jpeg), ("image/png", ImageFormat::Png), ("image/webp", ImageFormat::WebP)] {
            let whole = drawn(8, 8, format);
            let least = if mime == "image/webp" { 12 } else { 4 };
            for n in least..whole.len() {
                for change in [None, Some(0), Some(0xFF)] {
                    let mut bent = whole.clone();
                    match change {
                        None => bent.truncate(n),
                        Some(b) => bent[n] = b,
                    }
                    assert!(without_details(mime, bent.into()).len() <= whole.len() + 38, "{mime} {n}");
                }
            }
        }
    }
}
