import type { Cents, PortalHome, PortalInvoice } from "../../api/types.ts"
import { money } from "../../ui/index.tsx"

type PayProps = { title: string; amount: Cents; how: string; after: string; pdf?: string }
export function Pay({ title, amount, how, after, pdf }: PayProps) {
  return <section class="pay-card" aria-label={title}>
    <h2>{title}</h2><p class="pay-amount num">{money(amount)}</p>
    {how && <p class="pay-how">{how}</p>}
    <p class="pay-after">{after}{pdf && <> <a href={pdf} target="_blank" rel="noopener">See the details</a></>}</p>
  </section>
}

function Invoice({ v, how, pdf }: { v: PortalInvoice; how: string; pdf: string }) {
  const due = v.status === "sent"
  return <details class="invoice" open={due}>
    <summary><span>Invoice {v.number}</span><span class="num">{money(v.total)}</span><span class={due ? "due" : "paid"}>{due ? "To pay" : "Paid"}</span></summary>
    <dl>{v.lines.map((l) => <div key={`${l.text}${l.detail}`}><dt>{l.text}<span>{l.detail}</span></dt><dd class="num">{money(l.amount)}</dd></div>)}</dl>
    {due && how && <p class="pay-how">{how}</p>}
    <a href={pdf} target="_blank" rel="noopener">Save a copy</a>
  </details>
}

export function Invoices({ home, pdf }: { home: PortalHome; pdf: (id: string) => string }) {
  if (home.invoices.length === 0) return null
  return <section class="invoices"><h2>Invoices</h2>{home.invoices.map((v) => <Invoice key={v.id} v={v} how={home.studio.pay_instructions} pdf={pdf(v.id)} />)}</section>
}
