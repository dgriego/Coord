#import "/kit.typ": *
#let d = json("/data.json")
#show: paper.with(d, landscape: true)
#letterhead(d)
#v(22pt)
#facts((("Project", d.project), ("Issued", d.day), ("This revision", d.note)))
#v(20pt)

// The more there is to say, the smaller it's said, so a full schedule still fits across the page.
#let crowded = d.columns.len() > 10
#set table(stroke: 0.5pt + line-color, inset: (x: if crowded { 4pt } else { 6pt }, y: 6pt))
#let what(name, changed) = {
  text(weight: "medium", name)
  if changed != "" { v(4pt, weak: true); box(fill: rgb("#fbe9c8"), inset: (x: 3pt, y: 2pt), radius: 2pt, text(size: 6.5pt, changed)) }
}
#let cell(key, value, r) = if key == "tag" { text(weight: "semibold", value) } else if key == "name" { what(value, r.changed) } else if key == "qty" { num(value) } else { value }
#let photo = if crowded { 44pt } else { 52pt }
#[
  #set text(size: if crowded { 7pt } else { 8pt })
  #set par(leading: 0.5em)
  #table(
    columns: (photo + 8pt, ..d.columns.map(c => if c.share == 0 { auto } else { c.share * 1fr })),
    align: (x, y) => (if x > 0 and d.columns.at(x - 1).key == "qty" { right } else { left }) + (if y == 0 { bottom } else { horizon }),
    fill: (x, y) => if y == 0 { paper-tint },
    table.header(label[Photo], ..d.columns.map(c => label(c.label))),
    ..d.rows.map(r => (
      table.cell(inset: 4pt, if r.picture != none { picture(r, size: photo) } else { v(photo) }),
      ..d.columns.zip(r.cells).map(((c, v)) => cell(c.key, v, r)),
    )).flatten(),
  )
]

#if d.changes.len() > 0 {
  v(18pt)
  block(sticky: true, below: 12pt, title(d.changes_title))
  for c in d.changes {
    block(breakable: false, above: 0pt, below: 9pt, grid(columns: (44pt, 1fr, 1.4fr, auto), column-gutter: 13pt,
      text(weight: "semibold", c.tag), c.what, text(fill: soft, c.reason), text(fill: soft, c.day)))
  }
}
