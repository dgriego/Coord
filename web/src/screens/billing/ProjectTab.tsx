// Billing for one project. It only talks about the way this studio bills.
import { Plus } from "lucide-preact"
import { useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { refresh, useData } from "../../api/data.ts"
import type { Hub, Invoice, Onboarding } from "../../api/types.ts"
import { signedIn } from "../../me.ts"
import { go, Link } from "../../router.tsx"
import { Action, Button, dayOf, Dialog, Empty, Ghost, money, Pill } from "../../ui/index.tsx"
import { invoiceSays, shortDay } from "../proposals/words.ts"
import OnboardingSteps from "./Onboarding.tsx"
import { Milestones } from "./Milestones.tsx"
import { Now } from "./Now.tsx"
import { PaymentList } from "./Payments.tsx"
import { RateForm } from "./RateForm.tsx"
import "../../styles/docs.css"
import "../../styles/billing.css"

const isOpen = (v: Invoice): boolean => v.status !== "draft"

function Row({ v }: { v: Invoice }) {
  const says = invoiceSays(v, signedIn.value.today)
  return <Link to={`/invoice/${v.id}`} class="doc-row"><span class="grow"><b>Invoice {v.number}</b><span class="muted small">{[v.is_final && "Last one", v.sent && `Sent ${shortDay(dayOf(v.sent))}`].filter(Boolean).join(", ")}</span></span><Pill tone={says.tone}>{says.text}</Pill><span class="num doc-total">{money(v.total)}</span></Link>
}

function MakeInvoice({ project, name, onClose }: { project: string; name: string; onClose: () => void }) {
  const make = async (is_final: boolean): Promise<void> => { const v = await api.post<Invoice>(`/projects/${project}/invoices`, { is_final }); go(`/invoice/${v.id}`); await refresh() }
  return <Dialog title="Which kind?" onClose={onClose}>
    <div class="choices"><Action run={() => make(false)} class="choice"><b>Along the way</b><span>Everything not billed so far.</span></Action>
      <Action run={() => make(true)} class="choice"><b>The last one</b><span>The same, and settles what's left of the {name}. Anything over goes back to the client.</span></Action></div>
  </Dialog>
}

export default function ProjectTab({ hub }: { hub: Hub }) {
  const { studio, person } = signedIn.value, id = hub.project.id, can = person.sees_costs
  const { data: invoices } = useData<Invoice[]>(can ? `/projects/${id}/invoices` : null)
  const { data: start } = useData<Onboarding>(`/projects/${id}/onboarding`)
  const [asking, setAsking] = useState(false)
  if (hub.onboarding) return <OnboardingSteps hub={hub} />
  if (!can) return <Empty title="Billing stays with the people who see costs"><p>Your own hours are under Time.</p></Empty>
  if (!invoices) return <Ghost height={260} />
  if (hub.project.rate === null && studio.billing !== "flat") return <RateForm project={hub.project} />
  const first = start !== undefined && start.upfront_received > 0
  const owed = invoices.filter(isOpen).reduce((s, v) => s + Math.max(0, v.total - v.received), 0), credit = invoices.filter(isOpen).reduce((s, v) => s + Math.max(0, v.received - v.total), 0)
  const make = async (): Promise<void> => { const v = await api.post<Invoice>(`/projects/${id}/invoices`, { is_final: false }); go(`/invoice/${v.id}`); await refresh() }
  const settles = first && (studio.billing === "held" || studio.billing === "prepaid")
  return <div class="bill-grid">
    <div class="doc-stack">
      <Now hub={hub} start={start} invoices={invoices} />
      {studio.billing === "flat" && <Milestones project={id} />}
      <section class="doc-group"><div class="tab-head"><h2>Invoices</h2>{settles ? <Button look="primary" onClick={() => setAsking(true)}><Plus />Make an invoice</Button> : <Action look="primary" run={make}><Plus />Make an invoice</Action>}</div>
        {invoices.length > 0 ? <div class="card doc-list">{invoices.map((v) => <Row key={v.id} v={v} />)}</div> : <p class="muted">None yet.</p>}</section>
    </div>
    <aside class="card pad balance" aria-label="Balance">
      <div><span>Client owes</span><b class="num">{money(owed)}</b></div>
      {credit > 0 && <div class="credit"><span>Credit to give back</span><b class="num">{money(credit)}</b></div>}
      {first && <div><span>{studio.upfront_name} received</span><b class="num">{money(start.upfront_received)}</b></div>}
      {first && <PaymentList payments={start.payments} after={`${hub.project.name} waits for its ${studio.upfront_name.toLowerCase()} until you record it again.`} />}
    </aside>
    {asking && <MakeInvoice project={id} name={studio.upfront_name.toLowerCase()} onClose={() => setAsking(false)} />}
  </div>
}
