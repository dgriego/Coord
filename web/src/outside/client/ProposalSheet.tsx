// The pieces a designer has chosen, each waiting for a yes or a no.
import { Check } from "lucide-preact"
import { useRef, useState } from "preact/hooks"
import type { Decision, PortalProposal, PortalProposalLine } from "../../api/types.ts"
import { Button, cx, money, plural, Swatch } from "../../ui/index.tsx"
import { Signature } from "../Signature.tsx"

type Decide = (line: string, decision: Decision, comment: string) => void
type PieceProps = { l: PortalProposalLine; file: (id: string) => string; decide: Decide }

function Piece({ l, file, decide }: PieceProps) {
  const [note, setNote] = useState(l.comment)
  const no = l.decision === "declined", yes = l.decision === "approved"
  return <article class={cx("piece", l.decision)} data-line={l.id} data-decision={l.decision} aria-label={l.name}>
    <div class="piece-photo"><Swatch color={l.color} {...(l.image && { src: file(l.image) })} />{yes && <span class="piece-yes" aria-hidden><Check /></span>}</div>
    <div class="piece-words">
      <p class="piece-room">{l.room}</p>
      <h3>{l.name}{l.qty > 1 && <span> × {l.qty}</span>}</h3>
      {l.detail && <p class="piece-detail">{l.detail}</p>}
      <p class="piece-price"><b class="num">{money(l.price)}</b>{l.freight > 0 && <span class="num">+ {money(l.freight)} estimated freight</span>}</p>
      <div class="piece-ask" role="group" aria-label={`Your answer on ${l.name}`}>
        <Button size="lg" look={l.decision === "pending" ? "primary" : "plain"} class={cx(yes && "is-yes")} aria-pressed={yes} onClick={() => decide(l.id, yes ? "pending" : "approved", "")}>{yes ? <><Check />Yes, love it</> : "Yes"}</Button>
        <Button size="lg" class={cx(no && "is-no")} aria-pressed={no} onClick={() => decide(l.id, no ? "pending" : "declined", note)}>Not this one</Button>
      </div>
      {no && <label class="piece-note"><span>What would you rather see?</span><textarea class="textarea" value={note} placeholder="A darker wood, something lower…" onInput={(e) => setNote(e.currentTarget.value)} onBlur={() => { if (note !== l.comment) decide(l.id, "declined", note) }} /></label>}
    </div>
  </article>
}

type Props = { p: PortalProposal; studio: string; file: (id: string) => string; decide: Decide; sign: (name: string) => Promise<unknown> }
export function ProposalSheet({ p, studio, file, decide, sign }: Props) {
  const box = useRef<HTMLElement>(null)
  const yes = p.lines.filter((l) => l.decision === "approved").length, left = p.lines.filter((l) => l.decision === "pending").length
  const toNext = (): void => box.current?.querySelector("[data-decision=pending]")?.scrollIntoView({ behavior: "smooth", block: "center" })
  return <section class="sheet-of-pieces" ref={box} aria-label={`Proposal ${p.version}`}>
    {p.note && <p class="note-from"><span>{p.note}</span><cite>{studio}</cite></p>}
    <div class="pieces">{p.lines.map((l) => <Piece key={l.id} l={l} file={file} decide={decide} />)}</div>
    <div class="tally" aria-live="polite">
      {yes > 0 ? <dl>
        <div><dt>{plural(yes, "piece")}</dt><dd class="num">{money(p.subtotal)}</dd></div>
        {p.freight > 0 && <div><dt>Freight, estimated</dt><dd class="num">{money(p.freight)}</dd></div>}
        <div><dt>Sales tax</dt><dd class="num">{money(p.tax)}</dd></div>
        <div class="sum"><dt>Your total</dt><dd class="num">{money(p.total)}</dd></div>
      </dl> : left > 0 && <p class="tally-none">Your total adds up here as you say yes.</p>}
      {left > 0 ? <Button size="lg" onClick={toNext}>{left === p.lines.length ? "Start with the first piece" : `${plural(left, "piece")} left to answer`}</Button>
        : yes === 0 ? <p class="tally-none">{studio} has your answers and will come back with other ideas. There's nothing to sign.</p>
        : <Signature says={ `By signing, you approve ${yes === 1 ? "this piece" : `these ${yes} pieces`}. Freight is estimated; actual freight will be billed.`} button="Sign and approve" sign={sign} />}
    </div>
  </section>
}
