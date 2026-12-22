#import "/kit.typ": *
#let d = json("/data.json")
#set document(title: "Design agreement", author: d.studio)
#set text(font: sans, size: 9.5pt, fill: ink, hyphenate: false)
#set par(leading: 0.72em, spacing: 1.1em)
#set page(paper: "us-letter", margin: (x: 0.95in, y: 0.9in), footer: small[A sample agreement for the demo studio. It isn't legal advice.],
  background: context for r in d.rows.filter(r => r.page == counter(page).get().first()) {
    place(top + left, dx: 0.95in, dy: r.bottom * 11in - 12pt, small(r.label))
    place(top + left, dx: r.left * 8.5in, dy: r.bottom * 11in, line(length: r.width * 8.5in, stroke: 0.5pt + line-color))
  })

#show heading: it => block(above: 20pt, below: 9pt, text(font: serif, size: 13pt, weight: "regular", it.body))
#text(font: serif, size: 24pt)[Design agreement]
#v(2pt)
#small[Between #d.studio and the client named here.]
#v(3.4in)
= What we do
We plan the rooms you ask us to, choose the furniture, fabric, lighting and finishes, order what you approve, and see it installed. We work from your home, your budget and what you tell us you love.

= How we charge
Design time is billed by the hour at the rate we agree when the project starts. Furniture and goods are quoted in proposals. You approve each piece, and we order it once its proposal is paid.

= Freight
Freight on a proposal is an estimate. If the real cost is higher or lower, the difference goes on your next invoice.
#pagebreak()
= Your first payment
#v(1.75in)
It counts toward design time. If any of it is left when the project closes, we give it back.

= If something changes
Either of us can end this agreement in writing. You pay for the hours worked and the pieces already ordered, and we hand over everything we made for you.

= Agreed
Typing your name below is your signature.
