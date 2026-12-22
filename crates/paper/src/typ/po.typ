#import "/kit.typ": *
#let d = json("/data.json")
#show: paper.with(d)
#letterhead(d)
#v(34pt)
#facts((("To", d.vendor), ("Date", d.day), ("Ship to", d.ship_to), ("Your reference", d.vendor_ref)))
#v(30pt)

#set table(stroke: none, inset: (x: 0pt, y: 9pt))
#table(
  columns: (1fr, auto, auto, auto), column-gutter: 22pt,
  align: (left + top, right + top, right + top, right + top),
  table.header(label[Item], label[Quantity], label[Unit price], label[Amount]),
  table.hline(stroke: 0.5pt + line-color),
  ..d.lines.map(l => (
    { l.name; if l.note != "" { v(6pt, weak: true); small(l.note) } },
    num(l.qty), num(l.price), num(l.amount),
    table.hline(stroke: 0.5pt + line-color),
  )).flatten(),
)
#v(14pt)
#totals((), ("Total", d.total))

#if d.notes != "" { v(26pt); block(breakable: false, { label[Notes]; v(7pt, weak: true); lines(d.notes) }) }
#v(26pt)
#block(breakable: false, width: 70%, small[Please confirm this order, its price and an expected date. Put #text(fill: ink, d.number) on every box, packing slip and invoice.])
