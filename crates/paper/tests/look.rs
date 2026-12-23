//! Prints one of each document. `COORD_PAPER_OUT=/tmp/x cargo test -p coord-paper` keeps them to look at.
use coord_core::types::*;
use coord_paper::*;

fn head() -> Head { Head { studio: "Rivera & Park".into(), address: "418 Alder Street, Studio 2\nPortland, OR 97205".into() } }
fn to() -> To { To { client: "The Hollis family".into(), project: "Hillside Residence".into() } }

fn keep(name: &str, pdf: Vec<u8>) -> String {
    let dir = tempfile::tempdir().unwrap();
    let dir = std::env::var_os("COORD_PAPER_OUT").map_or(dir.path().to_owned(), Into::into);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, pdf).unwrap();
    let out = std::process::Command::new("pdftotext").args(["-layout".as_ref(), path.as_os_str(), "-".as_ref()]).output().expect("pdftotext is installed");
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn a_purchase_order() {
    let line = |name: &str, qty, unit: &str, cost, amount, cfa| VendorPoLine { id: "l".into(), name: name.into(), qty: Milli(qty), unit: unit.into(), unit_cost: Cents(cost), amount: Cents(amount), cfa, cfa_note: String::new(), cutting_file: None, damaged: false };
    let po = VendorPo {
        studio: "Rivera & Park".into(), code: "HILL-02".into(), status: PoStatus::Sent, ship_to: "Northside Upholstery\n220 Mill Road\nPortland, OR 97210".into(), notes: "Sidemark: Hillside / living room.\n#let x = *not markup*".into(),
        lines: vec![line("Wren linen, Moss", 14_000, "yd", 18_500, 259_000, CfaStatus::Waiting), line("Harbor sheer, Mist", 22_500, "yd", 6_445, 145_013, CfaStatus::Waiting), line("Memo samples", 2_000, "ea", 0, 0, CfaStatus::Off)],
        total: Cents(404_013), vendor_ref: "LL-88213".into(), eta: None, shipments: vec![],
    };
    let text = keep("po.pdf", purchase_order(&head(), "Linen & Loom", "2026-12-02", &po).unwrap());
    for wanted in ["HILL-02", "Linen & Loom", "22.5 yd", "$64.45 / yd", "$1,450.13", "$4,040.13", "#let x = *not markup*"] {
        assert!(text.contains(wanted), "{wanted} in {text}");
    }
}

fn offer(signed: bool) -> PortalProposal {
    let line = |room: &str, name: &str, detail: &str, qty, color: &str, price, freight| PortalProposalLine { id: name.into(), room: room.into(), name: name.into(), detail: detail.into(), qty, color: color.into(), image: None, price: Cents(price), freight: Cents(freight), decision: Decision::Approved, comment: String::new() };
    PortalProposal {
        id: "p".into(), version: 2, status: ProposalStatus::Sent, note: "Here is the next round for the living room and bedroom. The rug sets the tone for everything else, so start there.".into(),
        lines: vec![
            line("Living room", "Tight-back sofa, 96 in", "Track arm, Wren linen in Moss, walnut feet", 1, "#7b8b69", 1_000_000, 80_000),
            line("Living room", "Ceramic table lamp, oat glaze", "Linen drum shade", 2, "#d8cbb3", 106_600, 0),
            line("Primary bedroom", "Pinch-pleat drapery, pair", "Harbor sheer in Mist, blackout lining", 1, "#9fb0c4", 355_075, 12_000),
        ],
        subtotal: Cents(1_461_675), freight: Cents(92_000), tax: Cents(128_178), total: Cents(1_681_853), received: Cents(0),
        signed: signed.then_some(At(1)), signed_by: if signed { "Dana Hollis".into() } else { String::new() }, stamp: String::new(),
    }
}

#[test]
fn a_proposal() {
    let text = keep("proposal.pdf", proposal(&head(), &to(), "2026-12-13", "", &offer(false), Pictures::new()).unwrap());
    for wanted in ["The Hollis family", "$10,000.00", "+ $800.00 freight", "$1,281.78", "$16,818.53", "Freight is estimated; actual freight will be billed."] {
        assert!(text.contains(wanted), "{wanted} in {text}");
    }
    let text = keep("proposal-signed.pdf", proposal(&head(), &to(), "2026-12-13", "2026-12-15", &offer(true), Pictures::new()).unwrap());
    assert!(text.contains("Approved and signed by Dana Hollis on December 15, 2026"));
}

#[test]
fn an_invoice() {
    let line = |kind, text: &str, detail: &str, amount| InvoiceLine { kind, text: text.into(), detail: detail.into(), amount: Cents(amount) };
    let inv = Invoice {
        id: "i".into(), project_id: "p".into(), number: 14, status: InvoiceStatus::Sent,
        lines: vec![line(InvoiceLineKind::Time, "Design time, Sam Rivera", "27.5 h × $150.00", 412_500), line(InvoiceLineKind::Time, "Design time, Jo Park", "7.5 h × $150.00", 112_500), line(InvoiceLineKind::Upfront, "Retainer applied", "$4,500.00 received, $0.00 left after this invoice", -450_000), line(InvoiceLineKind::Freight, "Freight adjustment: Tight-back sofa, 96 in", "$845.00 actual, $800.00 estimated", 4_500)],
        total: Cents(79_500), refund: Cents(0), is_final: false, created: At(0), sent: None, paid: None, received: Cents(0), payments: vec![],
    };
    let pay = "Checks to Rivera & Park, 418 Alder Street, or wire to the account on your contract.";
    let text = keep("invoice.pdf", invoice(&head(), &to(), "2026-12-20", "Retainer", pay, &inv).unwrap());
    for wanted in ["Invoice 14", "7.5 h × $150.00", "−$4,500.00", "$795.00", "How to pay"] {
        assert!(text.contains(wanted), "{wanted} in {text}");
    }
    let last = Invoice { is_final: true, total: Cents(0), refund: Cents(350_000), ..inv };
    let text = keep("invoice-final.pdf", invoice(&head(), &to(), "2026-12-20", "Retainer", pay, &last).unwrap());
    assert!(text.contains("$3,500.00 to come back to you") && !text.contains("How to pay"), "{text}");
}

#[test]
fn a_schedule() {
    let row = |id: &str, name: &str, location: &str, qty, finish: &str, details: &[(&str, &str)]| ScheduleRow {
        id: id.into(), item_id: None, tag: id.into(), name: name.into(), location: location.into(), qty, finish: finish.into(), spec: String::new(), notes: String::new(),
        details: details.iter().map(|(k, v)| ((*k).into(), (*v).into())).collect(), image: None,
    };
    let change = |id: &str, name: &str, what: &str, reason: &str| RowChange { row_id: id.into(), tag: id.into(), name: name.into(), what: what.into(), reason: reason.into(), day: Some("2026-12-11".into()) };
    let s = TradeSchedule {
        id: "s".into(), name: "Lighting".into(), kind: ScheduleKind::Lighting, columns: ScheduleKind::Lighting.columns(),
        revision: Revision { number: 2, issued: At(0), by: "sam".into(), note: "Two more downlights, bath sconces added".into(), changes: vec![change("L-2", "Recessed downlight, 3 in trimless", "Quantity 10 → 12", "The island grew by two feet"), change("L-4", "Vanity sconce, aged brass", "Added", "Bath joined the scope")] },
        rows: vec![
            row("L-1", "Blown-glass pendant, smoke", "Over island", 3, "Smoke glass, black canopy", &[("brand", "Bright Room"), ("model", "BR-PND-14-SMK"), ("size", "14 in dia × 16 in H"), ("bulb", "E26 LED"), ("watts", "9 W"), ("temp", "2700K"), ("mount", "30 in above island"), ("dimming", "ELV")]),
            row("L-2", "Recessed downlight, 3 in trimless", "Kitchen ceiling", 12, "Flush white", &[("temp", "2700K")]), row("L-3", "Under-cabinet LED tape", "Under uppers", 4, "Aluminum channel", &[]), row("L-4", "Vanity sconce, aged brass", "Either side of mirror", 2, "Aged brass", &[]),
        ],
    };
    let text = keep("schedule.pdf", schedule(&head(), "Hillside Residence", "2026-12-12", &s, Pictures::new()).unwrap());
    for wanted in ["Lighting schedule", "Revision 2", "Quantity 10 → 12", "The island grew by two feet", "L-4", "Bright Room", "2700K"] {
        assert!(text.contains(wanted), "{wanted} in {text}");
    }
    assert!(!text.contains("Notes"), "an empty column is left out");
}

#[test]
fn the_sample_contract_signed() {
    let (pdf, fields) = sample_contract("Rivera & Park").unwrap();
    let words = ["The Hollis family", "12 Hill Road, Portland, OR 97221", "Hillside Residence", "December 1, 2026", "January 5, 2027", "Retainer", "$5,250.00"];
    let values = fields.iter().zip(words).map(|(f, w)| (f.id.clone(), w.to_owned())).collect();
    let signing = Signing { studio: "Rivera & Park".into(), name: "Dana Hollis".into(), day: "December 3, 2026".into(), at: "December 3, 2026, 18:04 UTC".into() };
    let text = keep("contract.pdf", signed_contract(&pdf, &fields, &values, &signing).unwrap());
    for wanted in ["$5,250.00", "Signing record", "December 3, 2026, 18:04 UTC", "Dana Hollis"] {
        assert!(text.contains(wanted), "{wanted} in {text}");
    }
}
