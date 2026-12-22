//! A browser won't let the try-it page read other sites, so pasted links are kept but not read.
use url::Url;

pub struct Page { pub url: Url, pub html: bool, pub bytes: Vec<u8> }
#[derive(Debug, PartialEq, Eq)]
pub struct Refused;

pub async fn get(_: Url) -> Result<Page, Refused> {
    Err(Refused)
}
