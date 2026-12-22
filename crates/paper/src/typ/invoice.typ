#import "/kit.typ": *
#let d = json("/data.json")
#show: paper.with(d)
#letterhead(d)
#v(34pt)
#facts((("For", d.client), ("Project", d.project), ("Date", d.day)))
#v(30pt)
#hair
#for l in d.lines {
  block(breakable: false, above: 0pt, below: 0pt, inset: (y: 11pt), grid(
    columns: (1fr, auto), column-gutter: 24pt, align: (left + top, right + top),
    { text(size: 9.5pt, l.text); if l.detail != "" { v(6pt, weak: true); small(num(l.detail)) } },
    num(size: 9.5pt, l.amount),
  ))
  hair
}
#v(20pt)
#totals(d.sums, d.due)
#if d.refund != "" {
  v(18pt)
  align(right, block(width: 2.6in, fill: paper-tint, radius: 4pt, inset: 11pt, align(left, [
    #text(weight: "medium")[#num(d.refund) to come back to you]
    #v(4pt, weak: true)
    #small(d.refund_why)
  ])))
}
#if d.pay != "" { v(30pt); block(breakable: false, width: 70%, { label[How to pay]; v(7pt, weak: true); lines(d.pay) }) }
