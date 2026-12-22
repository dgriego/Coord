//! A stand-in for the contract a studio would upload, so the demo studio has one to fill and sign.
use crate::press::{Stuck, print};
use coord_core::types::{ContractField, FieldKind};
use serde::Serialize;

/// Page, distance from the top, what goes there, what Coord fills it with, and its label.
const BOXES: [(u32, f64, FieldKind, &str, &str); 9] = [
    (1, 0.250, FieldKind::Text, "client.name", "Client"),
    (1, 0.290, FieldKind::Text, "client.address", "Address"),
    (1, 0.330, FieldKind::Text, "project.name", "Project"),
    (1, 0.370, FieldKind::Text, "today", "Date"),
    (1, 0.410, FieldKind::Text, "", "Start date"),
    (2, 0.170, FieldKind::Text, "upfront.name", "First payment"),
    (2, 0.210, FieldKind::Text, "upfront.amount", "Amount"),
    (2, 0.560, FieldKind::Signature, "", "Signature"),
    (2, 0.620, FieldKind::SignedDate, "", "Signed on"),
];
const LEFT: f64 = 0.32;
const WIDTH: f64 = 0.53;
const HEIGHT: f64 = 0.026;

#[derive(Serialize)]
struct Data<'a> { studio: &'a str, rows: Vec<Row<'a>> }
#[derive(Serialize)]
struct Row<'a> { page: u32, bottom: f64, left: f64, width: f64, label: &'a str }

/// The PDF, and the boxes on it.
pub fn sample_contract(studio: &str) -> Result<(Vec<u8>, Vec<ContractField>), Stuck> {
    let tall = |kind| if kind == FieldKind::Signature { HEIGHT * 1.7 } else { HEIGHT };
    let rows = BOXES.iter().map(|(page, y, _, _, label)| Row { page: *page, bottom: y + HEIGHT, left: LEFT, width: WIDTH, label }).collect();
    let fields = BOXES.iter().zip(1..).map(|((page, y, kind, fills, label), n)| ContractField {
        id: format!("f{n}"), page: *page, x: LEFT, y: y + HEIGHT - tall(*kind), w: WIDTH, h: tall(*kind), kind: *kind, fills: (*fills).into(), label: (*label).into(),
    }).collect();
    Ok((print(include_str!("typ/sample.typ"), &Data { studio, rows }, vec![], true)?, fields))
}
