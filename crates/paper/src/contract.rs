//! Signed contracts: the studio's own PDF with the agreed words and the signature laid over it.
//! The original pages are kept as they are; nothing of them is redrawn.
use crate::press::{Stuck, print};
use coord_core::types::{ContractField, FieldKind};
use lopdf::{Dictionary, Document, Object, ObjectId, Stream, dictionary};
use serde::Serialize;
use std::collections::BTreeMap;

pub struct Signing {
    pub studio: String,
    /// What they typed.
    pub name: String,
    /// The day it was signed where the studio is, as people write it.
    pub day: String,
    /// The moment it was signed, in UTC.
    pub at: String,
}

#[derive(Serialize)]
struct Overlay { pages: Vec<Page>, name: String, studio: String, at: String }
#[derive(Serialize)]
struct Page { w: f64, h: f64, boxes: Vec<Filled> }
#[derive(Serialize)]
struct Filled { x: f64, y: f64, w: f64, h: f64, text: String, script: bool }

/// The page as people see it: its visible box and how far it is turned.
struct Sheet { id: ObjectId, x: f64, y: f64, w: f64, h: f64, turn: i64 }

impl Sheet {
    fn seen(&self) -> (f64, f64) {
        if self.turn % 180 == 0 { (self.w, self.h) } else { (self.h, self.w) }
    }
    /// Places something drawn for the page as seen onto the page as stored.
    fn placing(&self) -> [f64; 6] {
        let (left, bottom, right, top) = (self.x, self.y, self.x + self.w, self.y + self.h);
        match self.turn {
            90 => [0.0, 1.0, -1.0, 0.0, right, bottom],
            180 => [-1.0, 0.0, 0.0, -1.0, right, top],
            270 => [0.0, -1.0, 1.0, 0.0, left, top],
            _ => [1.0, 0.0, 0.0, 1.0, left, bottom],
        }
    }
}

fn open(pdf: &[u8]) -> Result<Document, Stuck> {
    let doc = Document::load_mem(pdf).map_err(|_| Stuck("reading the contract"))?;
    if doc.is_encrypted() { Err(Stuck("a locked contract")) } else { Ok(doc) }
}

/// How many pages it has. Fails when Coord couldn't stamp it later: broken, locked or empty.
pub fn page_count(pdf: &[u8]) -> Result<u32, Stuck> {
    let doc = open(pdf)?;
    let sheets = sheets(&doc)?;
    u32::try_from(sheets.len()).ok().filter(|n| *n > 0).ok_or(Stuck("an empty contract"))
}

/// A page can leave these to the pages above it.
fn inherited<'a>(doc: &'a Document, page: ObjectId, key: &[u8]) -> Option<&'a Object> {
    let mut at = doc.get_dictionary(page).ok()?;
    // A broken file can point in a circle.
    for _ in 0..32 {
        if let Ok(found) = at.get(key) {
            return doc.dereference(found).ok().map(|(_, o)| o);
        }
        at = doc.get_dictionary(at.get(b"Parent").ok()?.as_reference().ok()?).ok()?;
    }
    None
}

fn sheets(doc: &Document) -> Result<Vec<Sheet>, Stuck> {
    let sheet = |id: ObjectId| {
        let numbers = |key: &[u8]| -> Option<Vec<f64>> { inherited(doc, id, key)?.as_array().ok()?.iter().map(|n| doc.dereference(n).ok()?.1.as_float().ok().map(f64::from)).collect() };
        let b = numbers(b"CropBox").or_else(|| numbers(b"MediaBox")).filter(|b| b.len() == 4)?;
        let turn = inherited(doc, id, b"Rotate").and_then(|r| r.as_i64().ok()).unwrap_or(0).rem_euclid(360);
        Some(Sheet { id, x: b[0].min(b[2]), y: b[1].min(b[3]), w: (b[2] - b[0]).abs(), h: (b[3] - b[1]).abs(), turn }).filter(|s| s.w > 0.0 && s.h > 0.0)
    };
    doc.get_pages().into_values().map(|id| sheet(id).ok_or(Stuck("a contract page"))).collect()
}

/// Stamps the words and the signature on the original and adds a page that says who signed, and when.
/// `values` are the frozen ones: field id to text.
pub fn signed_contract(pdf: &[u8], fields: &[ContractField], values: &BTreeMap<String, String>, signing: &Signing) -> Result<Vec<u8>, Stuck> {
    let mut doc = open(pdf)?;
    let sheets = sheets(&doc)?;
    let pages = sheets.iter().zip(1..).map(|(s, n)| page(s, fields.iter().filter(|f| f.page == n), values, signing)).collect();
    let data = Overlay { pages, name: signing.name.clone(), studio: signing.studio.clone(), at: signing.at.clone() };
    let mut over = open(&print(include_str!("typ/contract.typ"), &data, vec![], false)?)?;

    over.renumber_objects_with(doc.max_id + 1);
    let layers: Vec<ObjectId> = over.get_pages().into_values().collect();
    doc.max_id = over.max_id;
    doc.objects.extend(over.objects);
    let (record, stamps) = layers.split_last().ok_or(Stuck("the signing record"))?;
    for (sheet, layer) in sheets.iter().zip(stamps) {
        stamp(&mut doc, sheet, *layer).map_err(|_| Stuck("stamping the contract"))?;
    }
    append(&mut doc, *record).map_err(|_| Stuck("adding the signing record"))?;
    doc.prune_objects();
    doc.compress();
    let mut out = vec![];
    doc.save_to(&mut out).map_err(|_| Stuck("saving the contract"))?;
    Ok(out)
}

fn page<'a>(s: &Sheet, fields: impl Iterator<Item = &'a ContractField>, values: &BTreeMap<String, String>, signing: &Signing) -> Page {
    let (w, h) = s.seen();
    let filled = |f: &ContractField| {
        let text = match f.kind {
            FieldKind::Text => values.get(&f.id).cloned().unwrap_or_default(),
            FieldKind::Signature => signing.name.clone(),
            FieldKind::Initials => signing.name.split_whitespace().filter_map(|w| w.chars().next()).collect(),
            FieldKind::SignedDate => signing.day.clone(),
        };
        Filled { x: f.x * w, y: f.y * h, w: f.w * w, h: f.h * h, text, script: matches!(f.kind, FieldKind::Signature | FieldKind::Initials) }
    };
    Page { w, h, boxes: fields.map(filled).collect() }
}

/// Turns the overlay's page into a drawing and draws it on top of the original page.
fn stamp(doc: &mut Document, sheet: &Sheet, layer: ObjectId) -> lopdf::Result<()> {
    let (w, h) = sheet.seen();
    let content = doc.get_page_content(layer);
    let resources = doc.get_dictionary(layer)?.get(b"Resources")?.clone();
    let form = dictionary! { "Type" => "XObject", "Subtype" => "Form", "BBox" => vec![0.into(), 0.into(), w.into(), h.into()], "Resources" => resources };
    let form = doc.add_object(Stream::new(form, content));

    let mut resources = inherited(doc, sheet.id, b"Resources").and_then(|r| r.as_dict().ok()).cloned().unwrap_or_default();
    let mut drawings = resources.get(b"XObject").ok().and_then(|x| doc.dereference(x).ok()).and_then(|(_, x)| x.as_dict().ok()).cloned().unwrap_or_default();
    drawings.set("CoordSigned", form);
    resources.set("XObject", drawings);

    // The original is wrapped, so whatever it leaves set can't move the stamp.
    let m = sheet.placing().map(|n| format!("{n:.3}")).join(" ");
    let before = doc.add_object(Stream::new(Dictionary::new(), b"q\n".to_vec()));
    let after = doc.add_object(Stream::new(Dictionary::new(), format!("\nQ\nq {m} cm /CoordSigned Do Q\n").into_bytes()));
    let content: Vec<Object> = std::iter::once(before).chain(doc.get_page_contents(sheet.id)).chain([after]).map(Object::Reference).collect();
    let page = doc.get_dictionary_mut(sheet.id)?;
    page.set("Resources", resources);
    page.set("Contents", content);
    Ok(())
}

/// Adds a page at the end.
fn append(doc: &mut Document, page: ObjectId) -> lopdf::Result<()> {
    let root = doc.catalog()?.get(b"Pages")?.as_reference()?;
    doc.get_dictionary_mut(page)?.set("Parent", root);
    let tree = doc.get_dictionary_mut(root)?;
    let count = tree.get(b"Count")?.as_i64()?;
    tree.get_mut(b"Kids")?.as_array_mut()?.push(page.into());
    tree.set("Count", count + 1);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A plain contract, its one page turned by `turn` degrees.
    fn blank(turn: i64) -> Vec<u8> {
        let mut doc = Document::with_version("1.5");
        let root = doc.new_object_id();
        let content = doc.add_object(Stream::new(Dictionary::new(), b"0.9 g 20 20 100 100 re f 2 0 0 2 0 0 cm".to_vec()));
        let page = doc.add_object(dictionary! { "Type" => "Page", "Parent" => root, "Contents" => content });
        let pages = dictionary! { "Type" => "Pages", "Kids" => vec![page.into()], "Count" => 1, "Rotate" => turn, "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()] };
        doc.objects.insert(root, Object::Dictionary(pages));
        let catalog = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => root });
        doc.trailer.set("Root", catalog);
        let mut out = vec![];
        doc.save_to(&mut out).unwrap();
        out
    }
    fn field(id: &str, y: f64, kind: FieldKind) -> ContractField {
        ContractField { id: id.into(), page: 1, x: 0.1, y, w: 0.4, h: 0.04, kind, fills: String::new(), label: String::new() }
    }

    #[test]
    fn a_contract_keeps_its_pages_and_gains_a_signing_record() {
        for turn in [0, 90, 180, 270] {
            let fields = [field("name", 0.1, FieldKind::Text), field("sign", 0.8, FieldKind::Signature), field("init", 0.7, FieldKind::Initials)];
            let values = BTreeMap::from([("name".to_owned(), "Zoë Łukasz-O'Brien".to_owned())]);
            let signing = Signing { studio: "Example Studio".into(), name: "Zoë Brown".into(), day: "December 22, 2026".into(), at: "December 22, 2026, 18:04 UTC".into() };
            let out = signed_contract(&blank(turn), &fields, &values, &signing).unwrap();
            assert_eq!(page_count(&out), Ok(2));
            if let Some(dir) = std::env::var_os("COORD_PAPER_OUT") {
                std::fs::write(std::path::Path::new(&dir).join(format!("contract-{turn}.pdf")), out).unwrap();
            }
        }
    }

    /// The blank page has a gray square near its bottom left. A box over it hides it, as on the client's screen.
    #[test]
    fn what_was_printed_in_a_blank_never_shows_through() {
        let gray_at = |value: &str| {
            let signing = Signing { studio: "S".into(), name: "Zoë Brown".into(), day: String::new(), at: String::new() };
            let out = signed_contract(&blank(0), &[field("name", 0.88, FieldKind::Text)], &BTreeMap::from([("name".into(), value.into())]), &signing).unwrap();
            let dir = tempfile::tempdir().unwrap();
            let pdf = dir.path().join("signed.pdf");
            std::fs::write(&pdf, out).unwrap();
            let seen = std::process::Command::new("pdftoppm").args(["-r", "72", "-gray", "-f", "1", "-l", "1"]).arg(&pdf).output().expect("pdftoppm is installed").stdout;
            // The right end of the box, past the words and still over the square.
            seen[seen.len() - 612 * 792 + 612 * 713 + 115]
        };
        assert!(gray_at("") < 240);
        assert_eq!(gray_at("Zoë"), 255);
    }

    #[test]
    fn a_broken_file_is_refused() {
        assert_eq!(page_count(b"%PDF-1.7 not really"), Err(Stuck("reading the contract")));
    }
}
