#import "/kit.typ": *
#let d = json("/data.json")
#show: paper.with(d, landscape: true)
#letterhead(d)
#v(22pt)
#facts((("Project", d.project), ("Issued", d.day), ("This revision", d.note)))
#v(20pt)

#set table(stroke: none, inset: (x: 0pt, y: 9pt))
// A column nobody filled in gives its room to the others.
#let filled(key) = d.rows.any(r => r.at(key) != "")
#let optional = (("finish", "Finish", 1.1fr), ("spec", "Specification", 1.5fr), ("notes", "Notes", 1.2fr)).filter(c => filled(c.at(0)))
#let pictures = d.rows.any(r => r.picture != none)
#let what(r) = {
  r.name
  if r.changed != "" { v(5pt, weak: true); box(fill: rgb("#fbe9c8"), inset: (x: 4pt, y: 2.5pt), radius: 3pt, text(size: 7pt, r.changed)) }
}
#table(
  columns: (..if pictures { (30pt,) }, auto, 1.5fr, 1.1fr, auto, ..optional.map(c => c.at(2))), column-gutter: 14pt,
  align: (x, y) => (if x == if pictures { 4 } else { 3 } { right } else { left }) + horizon,
  table.header(..if pictures { ([],) }, label[Tag], label[What], label[Where], label[Qty], ..optional.map(c => label(c.at(1)))),
  table.hline(stroke: 0.5pt + line-color),
  ..d.rows.map(r => (
    ..if pictures { (if r.picture != none { picture(r, size: 30pt) } else { [] },) },
    text(weight: "semibold", r.tag), what(r), r.location, num(str(r.qty)),
    ..optional.map(c => r.at(c.at(0))),
    table.hline(stroke: 0.5pt + line-color),
  )).flatten(),
)

#if d.changes.len() > 0 {
  v(18pt)
  block(sticky: true, below: 12pt, title(d.changes_title))
  for c in d.changes {
    block(breakable: false, above: 0pt, below: 9pt, grid(columns: (44pt, 1fr, 1.4fr, auto), column-gutter: 13pt,
      text(weight: "semibold", c.tag), c.what, text(fill: soft, c.reason), text(fill: soft, c.day)))
  }
}
