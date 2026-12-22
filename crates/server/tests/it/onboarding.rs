use crate::desk::Desk;
use crate::world::{PNG, Reply};
use coord_core::types::*;
use serde_json::{Value, json};

/// A real PDF to use as the studio's contract.
pub fn a_pdf() -> &'static [u8] {
    let po = VendorPo { studio: String::new(), code: "CONTRACT".into(), status: PoStatus::Sent, ship_to: String::new(), notes: "We agree to work together.".into(), lines: vec![], total: Cents(0), vendor_ref: String::new(), eta: None, shipments: vec![] };
    let head = coord_paper::Head { studio: "Example Studio".into(), address: String::new() };
    coord_paper::purchase_order(&head, "Client", "2026-01-01", &po).unwrap().leak()
}

pub fn text(pdf: &[u8]) -> String {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.pdf");
    std::fs::write(&path, pdf).unwrap();
    let out = std::process::Command::new("pdftotext").args(["-layout".as_ref(), path.as_os_str(), "-".as_ref()]).output().expect("pdftotext is installed");
    String::from_utf8(out.stdout).unwrap()
}

fn field(id: &str, y: f64, kind: &str, fills: &str) -> Value {
    json!({"id": id, "page": 1, "x": 0.1, "y": y, "w": 0.5, "h": 0.03, "kind": kind, "fills": fills, "label": id})
}

/// A pending client, and the studio's contract with a few boxes on it.
async fn pending() -> (Desk, Id) {
    let d = Desk::new().await;
    d.sql("UPDATE projects SET status = 'pending', rate = NULL, contract_status = 'none', contract_signed = NULL, upfront_paid = NULL").await;
    let file: FileInfo = d.sam.upload("agreement.pdf", a_pdf(), false).await.ok();
    let t: ContractTemplate = d.sam.post("/api/contracts", json!({"name": "Design agreement", "file": file.id})).await.ok();
    let fields = json!({"fields": [
        field("client", 0.40, "text", "client.name"), field("amount", 0.45, "text", "upfront.amount"), field("day", 0.50, "text", "today"), field("Start", 0.55, "text", ""),
        field("sign", 0.60, "signature", ""), field("when", 0.65, "signed_date", ""),
    ]});
    d.sam.patch(&format!("/api/contracts/{}", t.id), fields).await.is(200);
    (d, t.id)
}
async fn get(d: &Desk) -> Onboarding {
    d.sam.get("/api/projects/hill/onboarding").await.ok()
}
async fn fill(d: &Desk, template: &str, values: Value) -> Reply {
    d.sam.send(axum::http::Method::PUT, "/api/projects/hill/contract", Some(json!({"template_id": template, "values": values}))).await
}
async fn status(d: &Desk) -> String {
    d.one("SELECT status FROM projects WHERE id = 'hill'").await
}

#[tokio::test]
async fn a_client_signs_pays_in_two_parts_and_the_project_starts() {
    let (d, template) = pending().await;
    let o = get(&d).await;
    assert_eq!((o.template_id.as_deref(), o.values["client"].as_str(), o.values["amount"].as_str()), (Some(template.as_str()), "The Hollis family", "$4,500.00"));

    let refused = d.sam.post("/api/projects/hill/contract/send", json!({})).await.is(422);
    assert!(refused.json()["message"].as_str().unwrap().contains("“Start”"));
    fill(&d, &template, json!({"Start": "January 5", "client": "The Hollis family"})).await.is(200);
    // Typing the same name again isn't an override, so a correction still reaches the contract.
    d.sql("UPDATE projects SET client_name = 'Dana Hollis'").await;
    let sent = d.sam.post("/api/projects/hill/contract/send", json!({})).await.is(200).json();
    let link: ShareLink = serde_json::from_value(sent["link"].clone()).unwrap();
    assert_eq!(sent["onboarding"]["values"]["client"], "Dana Hollis");

    // Frozen: nothing that changes now reaches what the client signs.
    d.sql("UPDATE projects SET client_name = 'Someone else', upfront = upfront").await;
    d.sam.patch(&format!("/api/contracts/{template}"), json!({"fields": []})).await.is(200);
    d.sam.post("/api/projects/hill/first-payment", json!({"amount": 1})).await.is(409);
    let (client, id) = d.w.holding(&link).await;
    client.post(&format!("/api/public/{id}/contract/sign"), json!({"name": "Dana Hollis"})).await.is(200);
    assert_eq!(status(&d).await, "pending", "signed, and not paid yet");

    let o = get(&d).await;
    let file = o.signed_file.expect("a signed copy");
    let words = text(&d.sam.get(&format!("/api/files/{file}")).await.is(200).bytes);
    for wanted in ["We agree to work together", "Dana Hollis", "$4,500.00", "January 5", "Signing record", "UTC"] {
        assert!(words.contains(wanted), "{wanted} in {words}");
    }
    assert!(!words.contains("Someone else"));
    assert_eq!(get(&d).await.signed_file, Some(file.clone()), "made once");
    client.get(&format!("/api/public/{id}/files/{file}")).await.is(200);
    client.get(&format!("/api/public/{id}/pdf/contract")).await.is(200);

    let part: Onboarding = d.sam.post("/api/projects/hill/first-payment", json!({"paid": {"amount": 200_000, "note": "Check 1"}})).await.ok();
    assert_eq!((part.upfront_paid.is_some(), part.upfront_received, status(&d).await.as_str()), (false, Cents(200_000), "pending"));
    let rest: Onboarding = d.sam.post("/api/projects/hill/first-payment", json!({"paid": {"note": "Check 2"}})).await.ok();
    assert_eq!((rest.upfront_paid.is_some(), rest.upfront_received, rest.payments.len()), (true, Cents(450_000), 2));
    assert_eq!(status(&d).await, "active");
    assert_eq!(d.one::<i64>("SELECT rate FROM projects").await, 15_000, "the studio's rate, until someone sets another");
    assert_eq!(d.one::<i64>("SELECT COUNT(*) FROM activity WHERE good AND text LIKE 'is on board%'").await, 1);
}

#[tokio::test]
async fn signed_elsewhere_and_waived_starts_the_project() {
    let (d, _) = pending().await;
    let waived: Onboarding = d.sam.post("/api/projects/hill/first-payment", json!({"waived": true})).await.ok();
    assert!(waived.upfront_waived);
    assert_eq!(status(&d).await, "pending");
    let o: Onboarding = d.sam.post("/api/projects/hill/contract/signed-elsewhere", json!({})).await.ok();
    assert_eq!((o.contract, o.signed_file), (ContractStatus::Signed, None));
    assert_eq!(status(&d).await, "active");
    d.sam.post("/api/projects/hill/contract/signed-elsewhere", json!({})).await.is(409);
    d.sam.post("/api/projects/hill/first-payment", json!({"waived": false})).await.is(409);
}

#[tokio::test]
async fn paying_first_waits_for_the_signature() {
    let (d, _) = pending().await;
    d.sam.post("/api/projects/hill/first-payment", json!({"amount": 0})).await.is(200);
    d.sam.post("/api/projects/hill/first-payment", json!({"paid": {"note": "Check"}})).await.is(422);
    let o: Onboarding = d.sam.post("/api/projects/hill/first-payment", json!({"amount": 300_000, "paid": {"note": "Check"}})).await.ok();
    assert_eq!((o.upfront, o.upfront_received, o.upfront_paid.is_some()), (Cents(300_000), Cents(300_000), true));
    assert_eq!(status(&d).await, "pending");
    d.sam.post("/api/projects/hill/contract/signed-elsewhere", json!({})).await.is(200);
    assert_eq!(status(&d).await, "active");
}

#[tokio::test]
async fn changing_a_sent_contract_takes_it_back() {
    let (d, template) = pending().await;
    fill(&d, &template, json!({"Start": "May"})).await.is(200);
    let sent = d.sam.post("/api/projects/hill/contract/send", json!({})).await.is(200).json();
    let (client, id) = d.w.holding(&serde_json::from_value(sent["link"].clone()).unwrap()).await;
    let o: Onboarding = fill(&d, &template, json!({"Start": "June"})).await.ok();
    assert_eq!((o.contract, o.sent), (ContractStatus::Draft, None));
    client.post(&format!("/api/public/{id}/contract/sign"), json!({"name": "Dana"})).await.is(409);
    d.sam.post("/api/projects/hill/contract/send", json!({})).await.is(200);
    client.post(&format!("/api/public/{id}/contract/sign"), json!({"name": "Dana"})).await.is(200);
    fill(&d, &template, json!({})).await.is(409);
}

#[tokio::test]
async fn contracts_are_checked_when_they_are_added() {
    let (d, template) = pending().await;
    let photo: FileInfo = d.sam.upload("a.png", PNG, false).await.ok();
    d.sam.post("/api/contracts", json!({"name": "A", "file": photo.id})).await.is(422);
    let broken: FileInfo = d.sam.upload("b.pdf", b"%PDF-1.7 broken", false).await.ok();
    d.sam.post("/api/contracts", json!({"name": "B", "file": broken.id})).await.is(422);
    let url = format!("/api/contracts/{template}");
    let mut off = field("a", 0.99, "text", "");
    d.sam.patch(&url, json!({"fields": [off.clone()]})).await.is(422);
    off["y"] = json!(0.5);
    d.sam.patch(&url, json!({"fields": [off.clone(), off.clone()]})).await.is(422);
    off["page"] = json!(9);
    d.sam.patch(&url, json!({"fields": [off]})).await.is(422);
    d.sam.patch(&url, json!({"fields": [field("a", 0.5, "text", "client.secret")]})).await.is(422);
    d.sam.delete(&url).await.is(204);
    assert!(d.sam.get("/api/contracts").await.ok::<Vec<ContractTemplate>>().is_empty());
    d.sam.post("/api/projects/hill/contract/send", json!({})).await.is(409);
}
