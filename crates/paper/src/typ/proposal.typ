#import "/kit.typ": *
#let d = json("/data.json")
#show: paper.with(d)
#letterhead(d)
#v(34pt)
#facts((("For", d.client), ("Project", d.project), ("Date", d.day)))
#if d.note != "" { v(26pt); block(width: 86%, { set par(leading: 0.72em); text(font: serif, size: 12.5pt, lines(d.note)) }) }

#for room in d.rooms {
  v(26pt)
  block(sticky: true, below: 9pt, title(room.name))
  hair
  for l in room.lines {
    block(breakable: false, above: 0pt, below: 0pt, inset: (y: 10pt), grid(
      columns: (40pt, 1fr, auto), column-gutter: 14pt, align: (left + top, left + horizon, right + horizon),
      picture(l),
      {
        text(size: 9.5pt, weight: "medium", l.name)
        if l.detail != "" { v(6pt, weak: true); small(lines(l.detail)) }
      },
      {
        num(size: 9.5pt, l.price)
        if l.freight != "" { v(6pt, weak: true); small(num(l.freight)) }
      },
    ))
    hair
  }
}
#v(20pt)
#totals(d.sums, ("Total", d.total))
#v(28pt)
#block(breakable: false, {
  if d.signed_by != "" {
    text(font: "Coord Signature", size: 22pt, d.signed_by)
    v(6pt, weak: true); line(length: 2.6in, stroke: 0.5pt + line-color); v(6pt, weak: true)
    small[Approved and signed by #d.signed_by on #d.signed_day]
  }
  if d.freight { v(12pt, weak: true); small[Freight is estimated; actual freight will be billed.] }
})
