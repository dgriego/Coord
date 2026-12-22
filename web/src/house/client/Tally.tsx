// Every question answered: what it comes to, and one signature.
import type { PortalProposal } from "../../api/types.ts"
import { Signature } from "../../outside/Signature.tsx"
import { cx, money, plural } from "../../ui/index.tsx"

export function Tally({ p, studio, sign, onPick }: { p: PortalProposal; studio: string; sign: (name: string) => Promise<unknown>; onPick: (line: string) => void }) {
  const yes = p.lines.filter((l) => l.decision === "approved").length, left = p.lines.filter((l) => l.decision === "pending")
  return <section class="visit-tally" aria-label="Your answers">
    <div><h2>{left.length ? `${plural(left.length, "piece")} still to answer` : yes === 0 ? "Thank you. We'll find you something better." : yes === p.lines.length ? "Yes to everything" : `Yes to ${yes} of ${p.lines.length}`}</h2>
      <ul class="visit-list">{p.lines.map((l) => <li key={l.id}><button type="button" onClick={() => onPick(l.id)}><b class={cx(l.decision === "declined" && "crossed")}>{l.name}{l.qty > 1 && ` × ${l.qty}`}</b><span class="num">{l.decision === "declined" ? "Not this one" : l.decision === "pending" ? "Answer" : money(l.price)}</span></button></li>)}</ul>
      {yes > 0 && <dl class="pays">
        {p.freight > 0 && <div><dt>Freight, estimated</dt><dd class="num">{money(p.freight)}</dd></div>}
        <div><dt>Sales tax</dt><dd class="num">{money(p.tax)}</dd></div>
        <div class="sum"><dt>Your total</dt><dd class="num">{money(p.total)}</dd></div></dl>}</div>
    {left.length === 0 && (yes > 0 ? <Signature says={`By signing, you approve ${yes === 1 ? "this piece" : `these ${yes} pieces`}. Freight is estimated; actual freight will be billed.`} button="Sign and approve" sign={sign} /> : <p>{studio} has your answers and will come back with other ideas. There's nothing to sign.</p>)}
  </section>
}
