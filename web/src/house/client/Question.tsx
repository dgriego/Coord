// One piece, one question. The picture above is already standing in front of it.
import { useEffect, useRef, useState } from "preact/hooks"
import type { Decision, PortalProposalLine } from "../../api/types.ts"
import { Button, cx, money } from "../../ui/index.tsx"

interface Props { line: PortalProposalLine; lines: PortalProposalLine[]; studio: string; note: string; file: (id: string) => string; decide: (line: string, d: Decision, comment: string) => void; onNext: () => void; onPick: (line: string) => void }
export function Question({ line: l, lines, studio, note, file, decide, onNext, onPick }: Props) {
  const [comment, setComment] = useState(l.comment), leave = useRef(0), heading = useRef<HTMLHeadingElement>(null)
  const n = lines.indexOf(l), rest = lines.filter((x) => x.decision === "pending" && x.id !== l.id).length, first = lines.every((x) => x.decision === "pending")
  const yes = l.decision === "approved", no = l.decision === "declined"
  // A new question should be heard, not only seen.
  useEffect(() => { if (!first) heading.current?.focus({ preventScroll: true }); return () => clearTimeout(leave.current) }, [])
  // Long enough to watch the piece turn from a sketch into ink.
  const sayYes = (): void => { decide(l.id, "approved", ""); leave.current = window.setTimeout(onNext, 1100) }
  return <section class="ask-one" aria-label={`Question ${n + 1} of ${lines.length}`}>
    {first && note && <p class="visit-note">{note}<cite>{studio}</cite></p>}
    <div class="ask-in">
      {l.image && <img class="ask-photo" src={file(l.image)} alt="" />}
      <div class="ask-words">
        {lines.length > 1 && <div class="q-dots">{lines.map((x, i) => <button key={x.id} type="button" class={cx("q-dot", x.decision, x.id === l.id && "now")} aria-label={`${x.name}, ${{ pending: "not answered", approved: "yes", declined: "not this one" }[x.decision]}`} aria-current={x.id === l.id} onClick={() => onPick(x.id)}>{i + 1}</button>)}</div>}
        <h2 ref={heading} tabIndex={-1}>{l.name}{l.qty > 1 && ` × ${l.qty}`}</h2>
        {l.detail && <p>{l.detail}</p>}
        <p class="ask-price"><b class="num">{money(l.price)}</b>{l.freight > 0 && <span class="num">+ {money(l.freight)} estimated freight</span>}</p>
        <div class="acts" role="group" aria-label={`Your answer on ${l.name}`}>
          <Button look={no ? "plain" : "primary"} size="lg" aria-pressed={yes} onClick={sayYes}>{yes ? "Yes, love it" : "Yes"}</Button>
          <Button size="lg" aria-pressed={no} onClick={() => { clearTimeout(leave.current); decide(l.id, "declined", comment) }}>Not this one</Button>
        </div>
        {no && <form class="ask-instead" onSubmit={(e) => { e.preventDefault(); if (comment !== l.comment) decide(l.id, "declined", comment); onNext() }}>
          <label class="field"><span>What would you rather see?</span><textarea class="textarea" autofocus value={comment} placeholder="A darker wood, something lower…" onInput={(e) => setComment(e.currentTarget.value)} /></label>
          <Button type="submit" look="primary">{rest ? "Next piece" : "Done"}</Button></form>}
      </div>
    </div>
  </section>
}
