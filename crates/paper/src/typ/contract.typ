// Laid over the studio's own pages, one for one, then a page that says who signed and when.
#let d = json("/data.json")
#set document(title: "Signed contract")
#set text(fill: rgb("#1f1d1a"), hyphenate: false)
#set par(leading: 0.45em)

// As large as reads well, smaller when the words need it. White underneath, as on the client's screen,
// so a printed [CLIENT NAME] or underline never shows through what was filled in.
#let fit(b, words) = context {
  let size = calc.min(b.h * 0.74, if b.script { 26 } else { 10.5 }) * 1pt
  let set-in(size) = text(font: if b.script { ("Coord Signature", "Inter") } else { ("Inter",) }, size: size, words)
  while size > 4pt and measure(block(width: b.w * 1pt, set-in(size))).height > b.h * 1pt { size -= 0.5pt }
  box(width: b.w * 1pt, height: b.h * 1pt, fill: if words == "" { none } else { white }, align(left + horizon, set-in(size)))
}

#for p in d.pages {
  page(width: p.w * 1pt, height: p.h * 1pt, margin: 0pt, fill: none, {
    for b in p.boxes { place(top + left, dx: b.x * 1pt, dy: b.y * 1pt, fit(b, b.text)) }
  })
}

#import "/kit.typ": facts, hair, serif, small
#page(paper: "us-letter", margin: 1in, fill: none, {
  set text(font: "Inter", size: 9pt)
  set par(leading: 0.62em)
  text(font: serif, size: 22pt)[Signing record]
  v(28pt)
  text(font: ("Coord Signature", "Inter"), size: 30pt, d.name)
  v(8pt, weak: true); hair; v(16pt)
  facts((("Signed by", d.name), ("Signed at", d.at), ("Pages signed", str(d.pages.len()))))
  v(28pt)
  block(width: 78%, small[#d.name typed their name to sign the contract on the pages before this one, using a private link from #d.studio. The words filled in on those pages are the ones they saw when they signed.])
})
