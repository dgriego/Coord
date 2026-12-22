//! Paste a product's address and Coord fills in the item. `fetch.rs` decides what may be reached;
//! `product.rs` reads the page.
use crate::access::{Actor, Api, Body, Who};
use crate::app::Ctx;
use crate::error::{Fail, Res};
use crate::routes::fetch::{self, Refused};
use crate::routes::files;
use crate::routes::product::{self, Product};
use axum::Json;
use axum::extract::State;
use coord_core::types::*;
use image::{DynamicImage, ImageReader, Limits};
use std::io::Cursor;
use url::Url;

pub fn routes(api: Api) -> Api {
    api.post("/api/clip", Who::Member, clip)
}

async fn clip(State(ctx): State<Ctx>, actor: Actor, Body(b): Body<ClipIn>) -> Res<Json<Clip>> {
    let url = typed(&b.url)?;
    let page = fetch::get(url.clone()).await.ok().filter(|p| p.html).ok_or_else(unread)?;
    let found = blocking(move || product::read(&page.url, &String::from_utf8_lossy(&page.bytes))).await?;
    let picture = match &found.image {
        Some(at) => picture(at.clone()).await.ok(),
        None => None,
    };
    let (image, color) = match picture {
        Some((bytes, color)) => {
            let name = if found.name.is_empty() { "photo" } else { &found.name };
            (Some(files::store(&ctx, &actor.db, &actor.studio_id, name, bytes.into(), false).await?.id), Some(color))
        }
        None => (None, None),
    };
    let Product { name, vendor_name, price, description, .. } = found;
    Ok(Json(Clip { url: url.into(), name, vendor_name, price, description, image, color }))
}

fn unread() -> Fail {
    Fail::field("url", "Coord couldn't read that page. You can still fill this in by hand.")
}

/// People leave out the `https://`.
fn typed(s: &str) -> Res<Url> {
    let s = s.trim();
    let full = if s.contains("://") { s.to_owned() } else { format!("https://{s}") };
    let url = if s.len() > 2000 { None } else { Url::parse(&full).ok() };
    url.filter(|u| u.host().is_some()).ok_or_else(|| Fail::field("url", "That doesn't look like a web address."))
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Res<T> {
    tokio::task::spawn_blocking(f).await.map_err(|_| unread())
}

/// The product photo and its main color. Anything that isn't a picture Coord can open is skipped.
async fn picture(at: Url) -> Result<(Vec<u8>, String), Refused> {
    let bytes = fetch::get(at).await?.bytes;
    tokio::task::spawn_blocking(move || {
        let color = main_color(&open(&bytes).ok_or(Refused)?);
        Ok((bytes, color))
    }).await.map_err(|_| Refused)?
}

/// A small file can claim to be a huge picture, so size and memory are capped before it's opened.
fn open(bytes: &[u8]) -> Option<DynamicImage> {
    let mut limits = Limits::default();
    limits.max_image_width = Some(10_000);
    limits.max_image_height = Some(10_000);
    limits.max_alloc = Some(128 * 1024 * 1024);
    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format().ok()?;
    reader.limits(limits);
    reader.decode().ok()
}

/// The most common color, leaving out the white and clear background product photos have.
fn main_color(picture: &DynamicImage) -> String {
    let small = picture.thumbnail(48, 48).to_rgba8();
    let seen = || small.pixels().filter(|p| p[3] > 127).map(|p| [p[0], p[1], p[2]].map(u32::from));
    let subject: Vec<[u32; 3]> = seen().filter(|p| p.iter().any(|c| *c < 236)).collect();
    // A white lamp on a white wall is still white.
    let pixels = if subject.len() * 50 < small.pixels().len() { seen().collect() } else { subject };
    let mut groups: std::collections::BTreeMap<[u32; 3], Vec<[u32; 3]>> = std::collections::BTreeMap::new();
    for p in pixels {
        groups.entry(p.map(|c| c / 40)).or_default().push(p);
    }
    let Some(most) = groups.into_values().max_by_key(Vec::len) else { return "#ffffff".into() };
    let count = u32::try_from(most.len()).unwrap_or(1);
    let [r, g, b] = [0, 1, 2].map(|i| most.iter().map(|p| p[i]).sum::<u32>() / count);
    format!("#{r:02x}{g:02x}{b:02x}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageFormat, Rgb, RgbImage};

    #[test]
    fn the_main_color_is_the_products_not_the_backgrounds() {
        let sofa = RgbImage::from_fn(200, 200, |x, y| if (60..140).contains(&x) && (60..140).contains(&y) { Rgb([20, 90, 60]) } else { Rgb([255, 255, 255]) });
        let mut png = Cursor::new(vec![]);
        sofa.write_to(&mut png, ImageFormat::Png).unwrap();
        assert_eq!(main_color(&open(png.get_ref()).unwrap()), "#145a3c");
        assert_eq!(main_color(&DynamicImage::ImageRgb8(RgbImage::from_pixel(50, 50, Rgb([250, 250, 250])))), "#fafafa");
        assert!(open(b"<script>alert(1)</script>").is_none());
    }

    #[test]
    fn an_address_can_be_typed_without_https() {
        assert_eq!(typed(" example.com/sofa ").unwrap().as_str(), "https://example.com/sofa");
        assert!(typed("javascript:alert(1)").is_err());
        assert!(typed("").is_err());
        assert!(typed("two words").is_err());
    }
}
