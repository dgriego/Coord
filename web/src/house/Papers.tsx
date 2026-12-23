// What a house stands on: the agreement, the money and the hours. In the ground, out of the way.
import { useState } from "preact/hooks"
import { api } from "../api/client.ts"
import { useData } from "../api/data.ts"
import type { Hub, Invoice, Onboarding, Po, Proposal, Schedule, TimeEntry } from "../api/types.ts"
import { go } from "../router.tsx"
import { personById, signedIn } from "../me.ts"
import { prepaidWords } from "../screens/project/words.ts"
import { formatDuration } from "../money/index.ts"
import { Action, Button, dayOf, money, niceDay, plural } from "../ui/index.tsx"
import { type Drafted, sendOrder } from "./acts.ts"
import { save } from "../screens/project/save.ts"
import { Slip } from "./Slip.tsx"

const Open = ({ to, children }: { to: string; children: string }) => <a class="pdf-link" href={to} onClick={(e) => { e.preventDefault(); go(to) }}>{children}</a>
const PO: Record<Po["status"], string> = { draft: "Not sent", sent: "Not confirmed", acknowledged: "Confirmed", shipped: "On a truck", received: "Here", cancelled: "Cancelled" }

export function OrderRows({ orders, studio }: { orders: Drafted[]; studio: string }) {
  const [sent, setSent] = useState<Record<string, string>>({})
  return <ul class="paper-rows">{orders.map(({ po, names }) => <li key={po.id}>
    <div class="paper-row"><b>{po.vendor_name}</b><span>{names.join(", ")}</span>{po.total !== null && <span class="num">{money(po.total)}</span>}
      {!sent[po.id] && <Action look="primary" run={async () => { const m = await sendOrder(po, studio); if (m) setSent((x) => ({ ...x, [po.id]: m })) }}>Send this order</Action>}</div>
    {sent[po.id] && <Slip text={sent[po.id]!} to={po.vendor_name} />}
  </li>)}</ul>
}

export function Papers({ hub }: { hub: Hub }) {
  const { person, studio } = signedIn.value, id = hub.project.id, sees = person.sees_costs
  const proposals = useData<Proposal[]>(`/projects/${id}/proposals`).data ?? [], orders = useData<Po[]>(`/projects/${id}/pos`).data ?? []
  const invoices = useData<Invoice[]>(sees ? `/projects/${id}/invoices` : null).data ?? [], schedules = useData<Schedule[]>(`/projects/${id}/schedules`).data ?? []
  const time = useData<{ entries: TimeEntry[] }>(`/projects/${id}/time`).data?.entries ?? []
  const o = useData<Onboarding>(`/projects/${id}/onboarding`).data
  const [draft, setDraft] = useState<Drafted | null>(null)
  return <div class="papers">
    {o && <section><h3>Agreement</h3><p>{o.contract === "signed" ? `Signed by ${o.signed_by || "the client"}${o.signed ? `, ${niceDay(dayOf(o.signed))}` : ""}.` : o.contract === "sent" ? "Sent, not signed yet." : "Not sent yet."}{o.upfront > 0 && !o.upfront_waived && ` ${studio.upfront_name}: ${money(o.upfront_received)} of ${money(o.upfront)} in.`}</p>{hub.project.status === "pending" && <Open to={`/p/${id}/start`}>Contract and first payment</Open>}</section>}
    <section><h3>Hours</h3><p>{prepaidWords(hub.time) ?? `${formatDuration(hub.time.total)} so far, ${formatDuration(hub.time.unbilled)} not billed yet.`}</p>
      <ul class="paper-rows">{time.slice(0, 5).map((t) => <li key={t.id} class="paper-row"><b class="num">{formatDuration(t.time)}</b><span>{t.task}</span><span>{personById(t.person)?.name.split(" ")[0]}, {niceDay(t.day)}</span></li>)}</ul><Open to={`/p/${id}/time`}>All hours</Open></section>
    <section><h3>What they've been asked</h3>{proposals.length === 0 && <p>Nothing yet.</p>}
      <ul class="paper-rows">{proposals.map((p) => <li key={p.id} class="paper-row"><b>{plural(p.lines.length, "piece")}</b><span>{p.status === "paid" ? "Paid" : p.status === "signed" ? `Signed, ${money(p.received)} in` : p.status === "sent" ? p.opened ? "Opened, no answer yet" : "Not opened yet" : p.status === "draft" ? "Not sent" : "Replaced"}</span><span class="num">{money(p.total)}</span><Open to={`/proposal/${p.id}`}>Open</Open></li>)}</ul></section>
    <section><h3>Orders</h3>{orders.length === 0 && <p>None yet.</p>}
      <ul class="paper-rows">{orders.map((p) => <li key={p.id} class="paper-row"><b>{p.status === "draft" ? p.vendor_name : `${p.code}, ${p.vendor_name}`}</b><span>{p.flag ?? PO[p.status]}{p.eta && p.status !== "received" && `, due ${niceDay(p.eta)}`}</span>{p.total !== null && <span class="num">{money(p.total)}</span>}{p.status === "draft" && sees ? <Button onClick={() => setDraft({ po: p, names: [plural(p.lines, "piece")] })}>Look it over</Button> : <Open to={`/po/${p.id}`}>Open</Open>}</li>)}</ul>
      {draft && <OrderRows orders={[draft]} studio={studio.name} />}{orders.length > 0 && <Open to={`/orders?project=${id}`}>See them on the order board</Open>}</section>
    <section><h3>For the contractor</h3><ul class="paper-rows">{schedules.map((s) => <li key={s.id} class="paper-row"><b>{s.name}</b><span>{s.changes.length ? `${plural(s.changes.length, "change")} not issued yet` : s.revisions.length ? "Up to date" : "Not issued yet"}</span><Open to={`/schedule/${s.id}`}>Open</Open></li>)}</ul><Open to={`/p/${id}/schedules`}>{schedules.length ? "All schedules" : "Start a schedule"}</Open></section>
    {sees && <section><h3>Invoices</h3><ul class="paper-rows">{invoices.map((v) => <li key={v.id} class="paper-row"><b>No. {v.number}</b><span>{v.status === "draft" ? "Not sent" : v.status === "paid" ? "Paid" : `${money(v.received)} in`}</span><span class="num">{money(v.total)}</span><Open to={`/invoice/${v.id}`}>Open</Open></li>)}</ul><Open to={`/p/${id}/billing`}>Bill this project</Open></section>}
  </div>
}

/** A new client: nothing real yet, so the house is still a sketch. */
export function Sketch({ hub }: { hub: Hub }) {
  const { person, studio } = signedIn.value, o = useData<Onboarding>(`/projects/${hub.project.id}/onboarding`).data
  if (!o) return null
  const id = hub.project.id, waits = studio.billing !== "plain" && !o.upfront_waived && o.upfront_paid === null
  return <div class="need big"><div class="need-words"><h2>Still a sketch</h2><p>{hub.project.name} becomes real once {hub.project.client_name} signs{waits ? ` and the ${studio.upfront_name.toLowerCase()} is in` : ""}. You can plan the rooms until then.</p></div>
    <div class="acts">
      {o.contract !== "signed" && person.owner && <><Button look="primary" onClick={() => go(`/p/${id}/start`)}>{o.contract === "sent" ? "See the agreement" : "Send the agreement"}</Button><Action run={() => save(() => api.post(`/projects/${id}/contract/signed-elsewhere`))}>They signed on paper</Action></>}
      {waits && person.sees_costs && <>{o.upfront > 0 ? <Action look={o.contract === "signed" ? "primary" : "plain"} run={() => save(() => api.post(`/projects/${id}/first-payment`, { paid: { note: "" } }))}>The {studio.upfront_name.toLowerCase()} came in, {money(o.upfront)}</Action> : o.contract === "signed" && <Button look="primary" onClick={() => go(`/p/${id}/start`)}>Set the {studio.upfront_name.toLowerCase()}</Button>}<Action look="ghost" run={() => save(() => api.post(`/projects/${id}/first-payment`, { waived: true }))}>Skip it for them</Action></>}
    </div></div>
}
