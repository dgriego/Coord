//! Runs Typst inside the program: the templates and fonts are built in and nothing is fetched.
use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::LazyLock;
use typst::diag::{FileError, FileResult};
use typst::foundations::{Bytes, Datetime, Duration, Smart};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};
use typst_layout::PagedDocument;
use typst_pdf::PdfOptions;

/// File id to picture. Give small ones: a PDF holds them whole.
pub type Pictures = BTreeMap<String, Vec<u8>>;

/// The document couldn't be made. Says which step, never what was in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stuck(pub &'static str);
impl std::fmt::Display for Stuck {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.0)
    }
}
impl std::error::Error for Stuck {}

const KIT: &str = include_str!("typ/kit.typ");
static FONTS: LazyLock<Vec<Font>> = LazyLock::new(|| {
    let files: [&'static [u8]; 6] = [
        include_bytes!("../fonts/Inter-Regular.ttf"),
        include_bytes!("../fonts/Inter-Medium.ttf"),
        include_bytes!("../fonts/Inter-SemiBold.ttf"),
        include_bytes!("../fonts/Newsreader-Regular.ttf"),
        include_bytes!("../fonts/Newsreader-Italic.ttf"),
        include_bytes!("../fonts/Signature.ttf"),
    ];
    files.into_iter().flat_map(|f| Font::iter(Bytes::new(f))).collect()
});
static BOOK: LazyLock<LazyHash<FontBook>> = LazyLock::new(|| LazyHash::new(FontBook::from_fonts(FONTS.iter())));
static LIBRARY: LazyLock<LazyHash<Library>> = LazyLock::new(|| LazyHash::new(Library::default()));

struct Desk {
    main: Source,
    files: BTreeMap<String, Bytes>,
}

fn at(path: &str) -> FileId {
    RootedPath::new(VirtualRoot::Project, VirtualPath::new(path).expect("a plain path")).intern()
}

impl World for Desk {
    fn library(&self) -> &LazyHash<Library> {
        &LIBRARY
    }
    fn book(&self) -> &LazyHash<FontBook> {
        &BOOK
    }
    fn main(&self) -> FileId {
        self.main.id()
    }
    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main.id() { Ok(self.main.clone()) } else if id == at("/kit.typ") { Ok(Source::new(id, KIT.into())) } else { Err(FileError::AccessDenied) }
    }
    fn file(&self, id: FileId) -> FileResult<Bytes> {
        self.files.get(id.vpath().get_without_slash()).cloned().ok_or(FileError::AccessDenied)
    }
    fn font(&self, index: usize) -> Option<Font> {
        FONTS.get(index).cloned()
    }
    fn today(&self, _: Option<Duration>) -> Option<Datetime> {
        None
    }
}

/// Fills a template with `data`, which it reads as `json("/data.json")`. Pictures are at `/pictures/0`
/// and up: Typst never forgets a path, so ids in them would add up.
pub fn print(template: &str, data: &impl Serialize, pictures: Vec<Vec<u8>>, tagged: bool) -> Result<Vec<u8>, Stuck> {
    let data = serde_json::to_vec(data).map_err(|_| Stuck("the document's data"))?;
    let mut files: BTreeMap<String, Bytes> = pictures.into_iter().enumerate().map(|(n, b)| (format!("pictures/{n}"), Bytes::new(b))).collect();
    files.insert("data.json".into(), Bytes::new(data));
    let desk = Desk { main: Source::new(at("/main.typ"), template.into()), files };
    let made = typst::compile::<PagedDocument>(&desk).output.map_err(|e| stuck("the document's pages", &e));
    let options = PdfOptions { creator: Smart::Custom(Some("Coord".into())), tagged, ..PdfOptions::default() };
    let pdf = made.and_then(|doc| typst_pdf::pdf(&doc, &options).map_err(|e| stuck("the document's PDF", &e)));
    // Typst remembers its work between runs. Keep what the last few documents used.
    typst::comemo::evict(5);
    pdf
}

fn stuck(step: &'static str, why: &impl std::fmt::Debug) -> Stuck {
    if cfg!(test) {
        eprintln!("{step}: {why:?}");
    }
    Stuck(step)
}
