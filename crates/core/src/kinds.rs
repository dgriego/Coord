//! What each kind of schedule asks for, and which pieces belong on it. The columns are the ones
//! trades price and build from, gathered from real lighting, plumbing, finish, hardware and appliance schedules.
use crate::types::{ScheduleColumn, ScheduleKind, ScheduleRow};
use ScheduleKind::*;

/// A column's key and heading, and how much room it wants beside the others.
type Column = (&'static str, &'static str, u8);
const WHERE: Column = ("location", "Where", 11);
const QTY: Column = ("qty", "Qty", 0);
const BRAND: Column = ("brand", "Brand", 10);
const MODEL: Column = ("model", "Model", 10);
const SIZE: Column = ("size", "Dimensions", 11);
const FINISH: Column = ("finish", "Finish", 11);
const FABRIC: Column = ("fabric", "Fabric or material", 12);

impl ScheduleKind {
    /// The heading of every column, after the photo.
    pub fn columns(self) -> Vec<ScheduleColumn> {
        self.table().map(|(key, label, _)| ScheduleColumn { key: key.into(), label: label.into() }).collect()
    }

    /// Every kind starts with what it is and ends with room for the rest.
    pub fn table(self) -> impl Iterator<Item = Column> {
        let own: &[Column] = match self {
            Lighting => &[WHERE, QTY, BRAND, MODEL, SIZE, FINISH, ("bulb", "Bulb", 9), ("watts", "Watts", 6), ("temp", "Color temp", 6), ("mount", "Mounting", 10), ("dimming", "Dimming", 8)],
            Plumbing => &[WHERE, QTY, BRAND, MODEL, SIZE, FINISH, ("rough", "Rough-in", 10), ("valve", "Valve", 10), ("mount", "Mounting", 9)],
            Finishes => &[WHERE, ("amount", "How much", 8), BRAND, ("color", "Color or style", 11), ("model", "Item number", 9), ("size", "Size", 9), ("finish", "Finish or sheen", 9), ("surface", "Goes on", 9), ("pattern", "Pattern", 9), ("grout", "Grout", 10)],
            Hardware => &[WHERE, QTY, BRAND, MODEL, ("size", "Size", 10), ("centers", "Center to center", 8), FINISH, ("function", "Function", 9), ("backset", "Backset", 7)],
            Windows => &[WHERE, QTY, BRAND, FABRIC, ("width", "Width", 8), ("length", "Length", 8), ("mount", "Mount", 9), ("style", "Style", 9), ("lining", "Lining", 8), ("control", "Control", 9), ("rod", "Hardware", 10)],
            Appliances => &[WHERE, QTY, BRAND, MODEL, ("size", "Dimensions", 12), FINISH, ("cutout", "Cutout", 11), ("power", "Power", 9), ("gas", "Gas and water", 9), ("vent", "Venting", 9)],
            Furniture => &[WHERE, QTY, BRAND, MODEL, SIZE, FINISH, FABRIC],
            Other => &[WHERE, QTY, BRAND, MODEL, SIZE, FINISH],
        };
        [("tag", "Tag", 0), ("name", "What it is", 15)].into_iter().chain(own.iter().copied()).chain([("spec", "Details", 12), ("notes", "Notes", 12)])
    }

    /// How a person says it: "this schedule is for window treatments".
    pub const fn said(self) -> &'static str {
        match self {
            Lighting => "lighting", Plumbing => "plumbing", Finishes => "finishes", Hardware => "hardware",
            Windows => "window treatments", Appliances => "appliances", Furniture => "furniture", Other => "anything else",
        }
    }

    /// Which schedule a piece belongs on, from what it's called. "Ceramic table lamp, oat glaze" is a lamp:
    /// the thing itself comes last, before any comma. `None` when no word says.
    pub fn of(name: &str) -> Option<Self> {
        let words = words_in(name.split([',', '(']).next().unwrap_or_default());
        let end = words.iter().position(|w| ["with", "for", "over", "in", "on"].contains(&w.as_str())).filter(|at| *at > 0).unwrap_or(words.len());
        let last = |words: &[String]| (0..words.len()).rev().find_map(|i| pair(words, i).or_else(|| word(&words[i])));
        last(&words[..end]).or_else(|| last(&words_in(name)))
    }

    /// Whether something typed by hand may go here. Only a name that clearly says something else is refused.
    pub fn takes(self, name: &str) -> bool {
        self == Other || Self::of(name).is_none_or(|k| k == self) || words_in(name).iter().any(|w| word(w) == Some(self))
    }
}

/// Lower case, without a plural's "s", so "Sconces" is a sconce.
fn words_in(s: &str) -> Vec<String> {
    let one = |w: &str| { let w = w.to_lowercase(); w.strip_suffix('s').filter(|short| short.len() > 2 && !short.ends_with('s')).map(Into::into).unwrap_or(w) };
    s.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(one).collect()
}

/// Two words that mean something else together.
fn pair(words: &[String], end: usize) -> Option<ScheduleKind> {
    let before = words.get(end.checked_sub(1)?)?;
    match (before.as_str(), words[end].as_str()) {
        ("lamp", "shade") | ("ceiling", "fan") | ("flush", "mount") | ("light", "switch") => Some(Lighting),
        ("drapery" | "curtain" | "window", "hardware" | "rod" | "track" | "pull") => Some(Windows),
        ("towel", "bar" | "ring" | "rack") | ("paper", "holder") | ("cabinet" | "door" | "drawer", "hardware") => Some(Hardware),
        ("case", "good") => Some(Furniture),
        _ => None,
    }
}

fn word(w: &str) -> Option<ScheduleKind> {
    Some(match w {
        "light" | "lighting" | "lamp" | "pendant" | "sconce" | "chandelier" | "downlight" | "uplight" | "spotlight" | "lantern" | "led" | "flushmount" | "luminaire" | "dimmer" => Lighting,
        "plumbing" | "faucet" | "sink" | "toilet" | "tub" | "bathtub" | "shower" | "showerhead" | "handshower" | "lavatory" | "bidet" | "filler" | "drain" | "valve" | "basin" | "urinal" => Plumbing,
        "finish" | "finishe" | "tile" | "paint" | "wallpaper" | "wallcovering" | "grout" | "flooring" | "countertop" | "slab" | "backsplash" | "zellige" | "terrazzo" | "plaster" | "stain" | "carpet" | "baseboard" | "molding" | "paneling" => Finishes,
        "hardware" | "knob" | "pull" | "hinge" | "handle" | "lever" | "lockset" | "deadbolt" | "latch" | "hook" | "doorstop" | "escutcheon" => Hardware,
        "window" | "drapery" | "drape" | "curtain" | "shade" | "blind" | "shutter" | "valance" | "sheer" => Windows,
        "appliance" | "range" | "oven" | "refrigerator" | "fridge" | "freezer" | "dishwasher" | "microwave" | "cooktop" | "hood" | "washer" | "dryer" | "icemaker" => Appliances,
        "furniture" | "seating" | "sofa" | "sectional" | "loveseat" | "chair" | "armchair" | "stool" | "bench" | "ottoman" | "table" | "desk" | "bed" | "headboard" | "nightstand" | "dresser" | "credenza" | "console" | "bookcase" | "armoire" | "sideboard" | "rug" | "mirror" => Furniture,
        _ => return None,
    })
}

/// The column a piece's own detail fills in, when the schedule has it. `None` goes under Details.
pub fn column_for(detail: &str) -> Option<&'static str> {
    Some(match detail.trim().to_lowercase().as_str() {
        "brand" | "manufacturer" => "brand",
        "model" | "model number" | "item number" | "sku" | "style number" => "model",
        "dimensions" | "size" | "overall size" => "size",
        "finish" | "sheen" => "finish",
        "lamping" | "bulb" | "lamp" | "light source" => "bulb",
        "watts" | "wattage" => "watts",
        "color temperature" | "color temp" => "temp",
        "mounting height" | "mounting" | "mount" | "center height" => "mount",
        "dimmable" | "dimming" => "dimming",
        "rough-in" | "rough in" => "rough",
        "valve" => "valve",
        "color" | "style" | "colorway" => "color",
        "pattern" => "pattern",
        "grout" => "grout",
        "center to center" => "centers",
        "function" => "function",
        "backset" => "backset",
        "fabric" | "material" => "fabric",
        "finished width" | "width" => "width",
        "finished length" | "length" => "length",
        "header style" | "fold style" => "style",
        "lining" => "lining",
        "control" => "control",
        "hardware" => "rod",
        "cutout" => "cutout",
        "power" | "voltage" | "electrical" => "power",
        "gas" | "gas and water" => "gas",
        "venting" => "vent",
        _ => return None,
    })
}

/// Names the maker or the exact product. A contractor needs it, and a client could shop around with it.
pub fn names_the_maker(detail: &str) -> bool {
    matches!(column_for(detail), Some("brand" | "model"))
}

impl ScheduleRow {
    /// What a column says on this line.
    pub fn cell(&self, key: &str) -> String {
        match key {
            "tag" => self.tag.clone(),
            "name" => self.name.clone(),
            "location" => self.location.clone(),
            "qty" => self.qty.to_string(),
            "finish" => self.finish.clone(),
            "spec" => self.spec.clone(),
            "notes" => self.notes.clone(),
            _ => self.details.get(key).cloned().unwrap_or_default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_piece_belongs_where_its_name_says() {
        for (name, kind) in [
            ("Ceramic table lamp, oat glaze", Some(Lighting)), ("Under-cabinet LED tape", Some(Lighting)), ("Vanity sconces", Some(Lighting)), ("Picture light over sofa", Some(Lighting)), ("Lamp shade", Some(Lighting)),
            ("Sink faucet", Some(Plumbing)), ("Shower tile", Some(Finishes)), ("Zellige wall tile, chalk", Some(Finishes)), ("Cabinet pull", Some(Hardware)), ("Towel bar, 24 in", Some(Hardware)),
            ("Pinch-pleat drapery, pair", Some(Windows)), ("Roman shades", Some(Windows)), ("Range hood", Some(Appliances)), ("Sofa table", Some(Furniture)), ("Case goods", Some(Furniture)),
            ("Hand-knotted wool rug, 9 × 12", Some(Furniture)), ("Something nice", None), ("", None), ("In", None),
        ] {
            assert_eq!(ScheduleKind::of(name), kind, "{name}");
        }
    }

    #[test]
    fn a_schedule_refuses_only_what_is_clearly_something_else() {
        assert!(Lighting.takes("Recessed downlight") && Lighting.takes("Track, 4 ft") && Lighting.takes("Shower light") && Lighting.takes("Lamp table"));
        assert!(!Lighting.takes("Leather sofa") && !Plumbing.takes("Brass sconce") && Other.takes("Leather sofa"));
    }

    #[test]
    fn every_column_a_detail_fills_is_on_some_schedule() {
        let keys: Vec<_> = ScheduleKind::ALL.iter().flat_map(|k| k.table()).map(|c| c.0).collect();
        for detail in ["Brand", "SKU", "Size", "Lamping", "Wattage", "Color temp", "Center height", "Dimmable", "Rough-in", "Valve", "Color", "Pattern", "Grout", "Center to center", "Function", "Backset", "Material", "Width", "Length", "Header style", "Lining", "Control", "Hardware", "Cutout", "Power", "Gas", "Venting"] {
            assert!(keys.contains(&column_for(detail).unwrap()), "{detail}");
        }
    }
}
