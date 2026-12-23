// What the client is asked, all of it on one page: every piece with its answer, and what it comes to beside them.
import { Check } from "lucide-preact"
import { useState } from "preact/hooks"
import type { Decision, PortalProposal, PortalProposalLine } from "../../api/types.ts"
import { Signature } from "../../outside/Signature.tsx"
import { Button, cx, money, plural } from "../../ui/index.tsx"
import { Art } from "../Drawn.tsx"
import { specsOf } from "./words.ts"

type Decide = (line: string, d: Decision, comment: string) => void
interface Props { p: PortalProposal; studio: string; file: (id: string) => string; decide: Decide; sign: (name: string) => Promise<unknown> }

export function Choices({ p, studio, file, decide, sign }: Props) {
  const rooms = [...new Set(p.lines.map((l) => l.room))], left = p.lines.filter((l) => l.decision === "pending").length
  return <div class="choose">
    <section aria-label="Pieces to choose">
      <h2>{plural(p.lines.length, "piece")} for you to look over</h2>
      {p.note && <p class="visit-note">{p.note}<cite>{studio}</cite></p>}
      {rooms.map((room) => <section key={room} class="choose-room" aria-label={room} data-room={room}><h3>{room}</h3>
        <ul>{p.lines.filter((l) => l.room === room).map((l) => <Choice key={l.id} line={l} file={file} decide={decide} />)}</ul></section>)}
    </section>
    {/* On a phone the total is far below, so what's left stays in reach until it's on screen. */}
    <div class="choose-bar"><span><b class="num">{money(p.total)}</b>{left ? `${left} left to answer` : "All answered"}</span><Button look="primary" onClick={() => document.getElementById(`sum-${p.id}`)?.scrollIntoView({ behavior: "smooth" })}>{left ? "See the total" : "Finish"}</Button></div>
    <Sum p={p} left={left} studio={studio} sign={sign} />
  </div>
}

function Choice({ line: l, file, decide }: { line: PortalProposalLine; file: Props["file"]; decide: Decide }) {
  const [comment, setComment] = useState(l.comment), yes = l.decision === "approved", no = l.decision === "declined", specs = specsOf(l.detail)
  const tell = (): void => { if (comment.trim() !== l.comment) decide(l.id, "declined", comment.trim()) }
  return <li class={cx("choice", l.decision)}>
    <Art name={l.name} color={l.color} image={l.image && file(l.image)} stage={yes ? "yes" : "asked"} />
    <div class="choice-words">
      <h4>{l.name}{l.qty > 1 && ` × ${l.qty}`}</h4>
      {specs ? <dl class="choice-specs">{specs.map(([k, v]) => <div key={k}><dt>{k}</dt><dd>{v}</dd></div>)}</dl> : l.detail && <p>{l.detail}</p>}
    </div>
    <p class="choice-price"><b class="num">{money(l.price)}</b>{l.freight > 0 && <span class="num">+ {money(l.freight)} estimated freight</span>}</p>
    <div class="choice-acts" role="group" aria-label={`Your answer on ${l.name}`}>
      <Button size="lg" class="choice-yes" aria-pressed={yes} onClick={() => decide(l.id, "approved", "")}>{yes && <Check />}Yes</Button>
      <Button size="lg" aria-pressed={no} onClick={() => decide(l.id, "declined", comment)}>Not this one</Button>
    </div>
    {no && <label class="field choice-instead"><span>What would you rather see?</span><textarea class="textarea" value={comment} placeholder="A darker wood, something lower…" onInput={(e) => setComment(e.currentTarget.value)} onBlur={tell} /></label>}
  </li>
}

function Sum({ p, left, studio, sign }: { p: PortalProposal; left: number; studio: string; sign: Props["sign"] }) {
  const all = p.lines.length, yes = p.lines.filter((l) => l.decision === "approved").length, answered = all - left
  return <aside id={`sum-${p.id}`} class="choose-sum" aria-label="Your answers">
    <h2 aria-live="polite">{left ? `${answered} of ${all} answered` : yes === all ? "Yes to everything" : yes ? `Yes to ${yes} of ${all}` : "Thank you"}</h2>
    <div class="choose-line" aria-hidden><i style={{ width: `${(answered / all) * 100}%` }} /></div>
    {yes > 0 && <dl class="pays">
      <div><dt>{plural(yes, "piece")}</dt><dd class="num">{money(p.subtotal)}</dd></div>
      {p.freight > 0 && <div><dt>Freight, estimated</dt><dd class="num">{money(p.freight)}</dd></div>}
      <div><dt>Sales tax</dt><dd class="num">{money(p.tax)}</dd></div>
      <div class="sum"><dt>{left ? "Total so far" : "Your total"}</dt><dd class="num">{money(p.total)}</dd></div></dl>}
    {left > 0 ? <p class="muted">{yes ? "" : "Say yes to the pieces you like, and they add up here. "}You can sign once every piece has an answer.</p>
      : yes > 0 ? <Signature says={`By signing, you approve ${yes === 1 ? "this piece" : `these ${yes} pieces`}. Freight is estimated; actual freight will be billed.`} button="Sign and approve" sign={sign} />
        : <p>{studio} has your answers and will come back with other ideas. There's nothing to sign.</p>}
  </aside>
}
