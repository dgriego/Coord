// What every document shares: paper, type, and the letterhead.
#let ink = rgb("#1f1d1a")
#let soft = rgb("#77726a")
#let line-color = rgb("#dcd7ce")
#let paper-tint = rgb("#f6f3ed")
#let serif = ("Newsreader", "Inter")
#let sans = ("Inter",)

#let small(body) = text(size: 8pt, fill: soft, body)
#let label(body) = text(size: 7.5pt, fill: soft, weight: "medium", body)
#let title(body) = text(font: serif, size: 13pt, body)
#let num(body, ..a) = text(number-width: "tabular", ..a, body)
#let hair = line(length: 100%, stroke: 0.5pt + line-color)

#let lines(s) = s.split("\n").map(l => l.trim()).filter(l => l != "").join(linebreak())

#let paper(d, landscape: false, body) = {
  set document(title: d.title, author: d.studio)
  set text(font: sans, size: 9pt, fill: ink, lang: "en", hyphenate: false, fallback: true)
  set par(leading: 0.62em, spacing: 0.9em)
  set page(
    paper: "us-letter", flipped: landscape,
    margin: if landscape { (x: 0.7in, top: 0.7in, bottom: 0.75in) } else { (x: 0.95in, top: 0.9in, bottom: 0.95in) },
    footer: context {
      let last = counter(page).final().first()
      set text(size: 7.5pt, fill: soft)
      grid(columns: (1fr, auto), d.foot, if last > 1 [#counter(page).display() of #last])
    },
  )
  body
}

// The studio at the top, the document's own name opposite.
#let letterhead(d) = {
  grid(
    columns: (1fr, auto), column-gutter: 24pt, align: (left + top, right + top),
    {
      text(font: serif, size: 22pt, tracking: -0.2pt, d.studio)
      if d.address != "" { v(9pt, weak: true); small(lines(d.address)) }
    },
    {
      v(5pt)
      text(size: 9pt, weight: "medium", d.kind)
      if d.number != "" { v(6pt, weak: true); small(d.number) }
    },
  )
}

// Quiet label over value, side by side.
#let facts(pairs) = {
  // An address needs more room than a date does.
  let room(p) = if p.at(1).contains("\n") { 1.5fr } else { 1fr }
  let shown = pairs.filter(p => p.at(1) != "")
  grid(
    columns: if shown.len() == 0 { 1 } else { shown.map(room) }, column-gutter: 20pt,
    ..shown.map(p => stack(spacing: 6pt, label(p.at(0)), { set par(leading: 0.55em); lines(p.at(1)) })),
  )
}

// Rows of a label and an amount; the last one speaks up. An aside sits in the empty space
// beside them, so it never ends up alone on a page.
#let totals(rows, total, aside: none) = block(breakable: false, grid(columns: (1fr, 2.6in), column-gutter: 24pt, aside, {
  for r in rows {
    grid(columns: (1fr, auto), align: (left, right), text(fill: soft, r.at(0)), num(r.at(1)))
    v(8pt, weak: true)
  }
  if rows.len() > 0 { v(10pt, weak: true); hair; v(12pt, weak: true) }
  grid(columns: (1fr, auto), align: (left + bottom, right + bottom), text(weight: "medium", total.at(0)), num(font: serif, size: 19pt, total.at(1)))
}))

// A photo when there is one, otherwise the item's own color.
#let picture(p, size: 40pt) = box(width: size, height: size, radius: 4pt, clip: true, fill: rgb(p.color),
  if p.picture != none { image("/pictures/" + str(p.picture), width: size, height: size, fit: "cover") })
