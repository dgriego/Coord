import { Check, X } from "lucide-preact"
import type { Proposal, ProposalLine } from "../../api/types.ts"
import { Link } from "../../router.tsx"
import { cx, money, Swatch } from "../../ui/index.tsx"
import { byRoom } from "./Draft.tsx"

const SAID = { approved: "Yes", declined: "No", pending: "No answer yet" }

function Answer({ l }: { l: ProposalLine }) {
  return <div class={cx("prop-line", l.decision === "declined" && "no")}>
    <Swatch color={l.color} image={l.image} />
    <span class="grow">{l.item_id ? <Link to={`/item/${l.item_id}`}><b>{l.name}</b></Link> : <b>{l.name}</b>}<span class="muted small">{[l.qty > 1 && `${l.qty} of them`, l.detail].filter(Boolean).join(" · ")}</span>
      {l.comment && <blockquote>{l.comment}</blockquote>}</span>
    <span class="num prop-price">{money(l.price)}{l.freight > 0 && <span class="muted small">+ {money(l.freight)} freight</span>}</span>
    <span class={cx("prop-said", l.decision)}>{l.decision === "approved" ? <Check /> : l.decision === "declined" ? <X /> : null}{SAID[l.decision]}</span>
  </div>
}

export function Answers({ p }: { p: Proposal }) {
  return <>
    {p.note && <p class="prop-sent-note">{p.note}</p>}
    {byRoom(p.lines).map(([room, lines]) => <section key={room}><h3 class="prop-room">{room}</h3><div class="card">{lines.map((l) => <Answer key={l.id} l={l} />)}</div></section>)}
  </>
}
