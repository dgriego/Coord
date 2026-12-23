//! Reads a product out of a web page. Shops describe their products for search engines, so that's
//! read first; then what they show when a link is shared; then the page's title.
use coord_core::money::{Cents, MAX_CENTS};
use scraper::{Html, Selector};
use serde_json::Value;
use url::Url;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Product { pub name: String, pub vendor_name: String, pub brand: String, pub model: String, pub price: Option<Cents>, pub description: String, pub image: Option<Url> }

/// `base` is where the page was finally found, so short image addresses work.
pub fn read(base: &Url, html: &str) -> Product {
    let page = Html::parse_document(html);
    let data = described(&page).unwrap_or(Value::Null);
    let brand = text_of(&data["brand"]).or_else(|| text_of(&data["manufacturer"]));
    let brand = brand.or_else(|| meta(&page, &["product:brand", "og:brand"]));
    let model = ["model", "mpn", "sku"].iter().find_map(|k| text_of(&data[*k]));
    let host = base.host_str().unwrap_or_default().trim_start_matches("www.").to_owned();
    let title = || first(&page, "title").map(|t| t.text().collect::<String>());
    Product {
        name: tidy(&text_of(&data["name"]).or_else(|| meta(&page, &["og:title", "twitter:title"])).or_else(title).unwrap_or_default(), 200),
        brand: tidy(brand.as_deref().unwrap_or_default(), 200),
        model: tidy(&model.unwrap_or_default(), 200),
        vendor_name: tidy(&brand.or_else(|| meta(&page, &["og:site_name"])).unwrap_or(host), 200),
        price: offered(&data["offers"]).or_else(|| shared_price(&page)),
        description: tidy(&text_of(&data["description"]).or_else(|| meta(&page, &["og:description", "description"])).unwrap_or_default(), 1000),
        image: picture_of(&data["image"]).or_else(|| meta(&page, &["og:image:secure_url", "og:image", "twitter:image"])).and_then(|at| base.join(at.trim()).ok()),
    }
}

fn first<'a>(page: &'a Html, selector: &str) -> Option<scraper::ElementRef<'a>> {
    page.select(&Selector::parse(selector).ok()?).next()
}

/// The first of these `<meta>` names the page fills in.
fn meta(page: &Html, names: &[&str]) -> Option<String> {
    names.iter().find_map(|n| first(page, &format!("meta[property=\"{n}\"][content], meta[name=\"{n}\"][content]"))?.attr("content").filter(|s| !s.trim().is_empty()).map(Into::into))
}

/// The page's schema.org Product, wherever it is nested.
fn described(page: &Html) -> Option<Value> {
    let scripts = Selector::parse("script[type=\"application/ld+json\"]").ok()?;
    page.select(&scripts).filter_map(|s| serde_json::from_str::<Value>(&s.text().collect::<String>()).ok()).find_map(product_in)
}

fn product_in(v: Value) -> Option<Value> {
    match v {
        Value::Array(list) => list.into_iter().find_map(product_in),
        Value::Object(o) if o.get("@type").is_some_and(is_product) => Some(Value::Object(o)),
        Value::Object(o) => o.into_iter().filter(|(k, _)| matches!(k.as_str(), "@graph" | "mainEntity" | "mainEntityOfPage")).find_map(|(_, v)| product_in(v)),
        _ => None,
    }
}

fn is_product(kind: &Value) -> bool {
    match kind {
        Value::String(s) => matches!(s.rsplit(['/', '#']).next(), Some("Product" | "ProductGroup" | "IndividualProduct" | "ProductModel")),
        Value::Array(list) => list.iter().any(is_product),
        _ => false,
    }
}

/// A plain text, or the name of a thing: `"Acme"` or `{"name": "Acme"}`.
fn text_of(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()).filter(|s| !s.trim().is_empty()),
        Value::Array(list) => list.iter().find_map(text_of),
        Value::Object(o) => o.get("name").and_then(text_of),
        _ => None,
    }
}

fn picture_of(v: &Value) -> Option<String> {
    match v {
        Value::Array(list) => list.iter().find_map(picture_of),
        Value::Object(o) => o.get("url").or_else(|| o.get("contentUrl")).and_then(text_of),
        _ => text_of(v),
    }
}

/// The lowest price in dollars. A price in another currency is left out rather than shown wrong.
fn offered(v: &Value) -> Option<Cents> {
    let one = |o: &Value| {
        let dollars = |o: &Value| o["priceCurrency"].as_str().is_none_or(|c| c.eq_ignore_ascii_case("USD"));
        let spec = if o["price"].is_null() && o["lowPrice"].is_null() { &o["priceSpecification"] } else { o };
        let spec = spec.get(0).unwrap_or(spec);
        let price = if spec["price"].is_null() { &spec["lowPrice"] } else { &spec["price"] };
        // A JSON number is read as it was written, so no fraction ever holds money.
        let written = match price {
            Value::String(s) => s.clone(),
            Value::Number(n) => n.to_string(),
            _ => return None,
        };
        dollars(o).then_some(())?;
        dollars(spec).then_some(())?;
        amount(&written)
    };
    match v {
        Value::Array(list) => list.iter().filter_map(one).min(),
        _ => one(v),
    }
}

fn shared_price(page: &Html) -> Option<Cents> {
    let currency = meta(page, &["product:price:currency", "og:price:currency"]);
    if currency.is_some_and(|c| !c.trim().eq_ignore_ascii_case("USD")) {
        return None;
    }
    amount(&meta(page, &["product:price:amount", "og:price:amount"])?)
}

/// `1,299.50` in whole cents, by the money policy's rules for typed amounts. Anything unclear is no price.
fn amount(s: &str) -> Option<Cents> {
    let s = s.trim();
    let s = s.strip_prefix('$').unwrap_or(s);
    let (whole, part) = s.split_once('.').unwrap_or((s, "0"));
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let mut groups = whole.split(',');
    let lead = groups.next()?;
    let grouped = !whole.contains(',') || lead.len() <= 3;
    if !digits(lead) || !grouped || !groups.all(|g| g.len() == 3 && digits(g)) || !digits(part) || part.len() > 2 {
        return None;
    }
    let dollars: i64 = whole.replace(',', "").parse().ok()?;
    let cents = dollars.checked_mul(100)?.checked_add(format!("{part:0<2}").parse::<i64>().ok()?)?;
    (1..=MAX_CENTS).contains(&cents).then_some(Cents(cents))
}

/// Plain words: tags and entities out, spaces evened, and cut to fit.
fn tidy(s: &str, max: usize) -> String {
    let words = Html::parse_fragment(s).root_element().text().flat_map(|t| t.split_whitespace().map(str::to_owned).collect::<Vec<_>>()).collect::<Vec<_>>().join(" ");
    words.chars().take(max).collect::<String>().trim_end().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(html: &str) -> Product {
        read(&Url::parse("https://www.lamps.example/p/arc?ref=1").unwrap(), html)
    }

    #[test]
    fn reads_what_shops_tell_search_engines_first() {
        let p = page(r#"<html><head><title>Arc | Lamps</title><meta property="og:title" content="Wrong name">
            <script type="application/ld+json">not json</script>
            <script type="application/ld+json">{"@context":"https://schema.org","@graph":[{"@type":"BreadcrumbList","name":"Lighting"},
              {"@type":["Product","Thing"],"name":"Arc floor lamp &amp; shade","sku":"ARC-90","brand":{"@type":"Brand","name":"Santa &amp; Cole"},
               "description":"<p>Brass   stem.</p><p>Linen shade.</p>","image":[{"@type":"ImageObject","url":"/img/arc.jpg"}],
               "offers":[{"@type":"Offer","price":"1,349.00","priceCurrency":"USD"},{"@type":"Offer","price":1299.5,"priceCurrency":"USD"}]}]}</script></head></html>"#);
        assert_eq!(p, Product {
            name: "Arc floor lamp & shade".into(), vendor_name: "Santa & Cole".into(), brand: "Santa & Cole".into(), model: "ARC-90".into(), price: Some(Cents(129_950)), description: "Brass stem. Linen shade.".into(),
            image: Some(Url::parse("https://www.lamps.example/img/arc.jpg").unwrap()),
        });
    }

    #[test]
    fn falls_back_to_what_is_shared_then_to_the_title() {
        let p = page(r#"<head><title>Arc | Lamps</title><meta property="og:title" content="Arc lamp"><meta property="og:site_name" content="Lamps Inc">
            <meta property="og:image" content="//cdn.example/arc.png"><meta name="description" content="A lamp."><meta property="product:price:amount" content="$89.5"></head>"#);
        assert_eq!((p.name.as_str(), p.vendor_name.as_str(), p.brand.as_str(), p.price, p.description.as_str()), ("Arc lamp", "Lamps Inc", "", Some(Cents(8950)), "A lamp."));
        assert_eq!(p.image.unwrap().as_str(), "https://cdn.example/arc.png");
        let bare = page("<title> Arc\n lamp </title>");
        assert_eq!((bare.name.as_str(), bare.vendor_name.as_str(), bare.price, bare.image), ("Arc lamp", "lamps.example", None, None));
        assert_eq!(page("").name, "");
    }

    #[test]
    fn a_price_is_exact_or_left_out() {
        for (typed, cents) in [("1234.56", 123_456), ("$1,234.56", 123_456), ("1,234.5", 123_450), ("0.29", 29), ("1299.0", 129_900), (" 40 ", 4000)] {
            assert_eq!(amount(typed), Some(Cents(cents)), "{typed}");
        }
        for unclear in ["", "$", "12.345", "1e3", "0x10", "1.250,00", "12abc", "1,2345", "1234,567", ",123", "-12", "(12.00)", "12.", ".", "0", "99999999999999999999", "1000000000.01"] {
            assert_eq!(amount(unclear), None, "{unclear}");
        }
        let offer = |o: &str| offered(&serde_json::from_str(o).unwrap());
        assert_eq!(offer(r#"{"@type":"AggregateOffer","lowPrice":19.99,"highPrice":40,"priceCurrency":"USD"}"#), Some(Cents(1999)));
        assert_eq!(offer(r#"{"priceSpecification":[{"price":"75.00","priceCurrency":"USD"}]}"#), Some(Cents(7500)));
        assert_eq!(offer(r#"{"price":"1299","priceCurrency":"EUR"}"#), None);
        assert_eq!(offer(r#"{"priceSpecification":{"price":"75.00","priceCurrency":"GBP"}}"#), None);
        assert_eq!(page(r#"<meta property="og:price:amount" content="75"><meta property="og:price:currency" content="GBP">"#).price, None);
    }
}
