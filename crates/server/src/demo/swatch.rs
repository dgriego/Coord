//! Small pictures that look like cloth and wood, drawn here so the sample needs no downloads.
use crate::error::{Fail, Res};
use image::{Rgb, RgbImage};
use std::io::Cursor;

const SIZE: u32 = 420;

/// The same number for the same spot, every time.
fn grain(x: u32, y: u32, seed: u32) -> f32 {
    let mut h = x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263) ^ seed.wrapping_mul(2_147_483_647);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    f32::from(u8::try_from((h >> 16) & 0xff).unwrap_or(0)) / 255.0 - 0.5
}

fn color(hex: &str) -> [f32; 3] {
    let part = |i: usize| f32::from(u8::from_str_radix(hex.get(i..i + 2).unwrap_or("80"), 16).unwrap_or(128));
    [part(1), part(3), part(5)]
}

/// Threads over and under, each a little different from the next.
pub fn weave(hex: &str) -> Res<Vec<u8>> {
    draw(hex, |x, y| {
        const THREAD: u32 = 6;
        let (tx, ty) = (x / THREAD, y / THREAD);
        let over = (tx + ty) % 2 == 0;
        let across = if over { y % THREAD } else { x % THREAD };
        let round = 1.0 - (f32::from(u8::try_from(across).unwrap_or(0)) - 2.5).abs() / 2.5;
        let thread = if over { grain(0, ty, 1) } else { grain(tx, 0, 2) };
        round.mul_add(16.0, -8.0) + if over { 4.0 } else { -5.0 } + thread * 13.0 + grain(x, y, 3) * 7.0
    })
}

/// Long lines that drift, like oiled walnut.
pub fn wood(hex: &str) -> Res<Vec<u8>> {
    draw(hex, |x, y| {
        let (fx, fy) = (x as f32, y as f32);
        let bend = (fy / 90.0).sin() * 9.0 + (fy / 37.0).sin() * 3.0;
        let ring = ((fx + bend) / 11.0).sin() * 8.0 + ((fx + bend * 1.6) / 3.7).sin() * 4.0;
        ring + grain(x, y / 24, 5) * 10.0
    })
}

fn draw(hex: &str, light: impl Fn(u32, u32) -> f32) -> Res<Vec<u8>> {
    let base = color(hex);
    let picture = RgbImage::from_fn(SIZE, SIZE, |x, y| {
        let l = light(x, y);
        Rgb(base.map(|c| (c + l).clamp(0.0, 255.0) as u8))
    });
    let mut out = Cursor::new(vec![]);
    picture.write_to(&mut out, image::ImageFormat::Png).map_err(|_| Fail::internal("demo", "a swatch"))?;
    Ok(out.into_inner())
}
