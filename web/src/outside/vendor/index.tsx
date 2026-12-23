// A vendor's page for one order: confirm it, send a cutting, add tracking.
import { FileText } from "lucide-preact"
import { api } from "../../api/client.ts"
import { patchData, useData } from "../../api/data.ts"
import type { VendorPo } from "../../api/types.ts"
import { formatQuantity } from "../../money/index.ts"
import { money } from "../../ui/index.tsx"
import { Off } from "../Off.tsx"
import { Confirm } from "./Confirm.tsx"
import { CuttingAsk } from "./CuttingAsk.tsx"
import { Shipping } from "./Shipping.tsx"

export type Save = (path: string, body: unknown) => Promise<void>

export default function VendorPage({ link }: { link: string }) {
  const base = `/public/${link}`, path = `${base}/po`
  const { data: po, error } = useData<VendorPo>(path)
  if (!po) return error ? <Off /> : <main class="work" aria-busy="true" />
  const save: Save = async (to, body) => { const next = await api.post<VendorPo>(`${path}/${to}`, body); patchData<VendorPo>(path, () => next) }
  const open = po.status !== "cancelled"
  const cuttings = open ? po.lines.filter((l) => l.cfa !== "off") : []
  return <main class="work">
    <header class="work-head"><p>{po.studio}</p><h1>Order {po.code}</h1>
      <p class="work-lead">{!open ? "This order was cancelled. Please don't start on it." : po.status === "sent" ? "A new order for you. Could you confirm it?" : po.lines.some((l) => l.damaged) ? "Something arrived damaged. The studio will be in touch about a replacement." : po.status === "received" ? "It all arrived. Thank you." : "Confirmed, thank you. Add tracking here when it ships."}</p></header>
    {/* What we need from them comes first, and the order stays beside it. */}
    {open && <div class="work-do">
      <Confirm po={po} save={save} />
      {cuttings.map((l) => <CuttingAsk key={l.id} line={l} save={save} photo={(id) => `/api${base}/files/${id}`} />)}
      <Shipping po={po} save={save} />
    </div>}
    <section class="work-card work-order"><h2>The order</h2>
      <ul class="work-lines">{po.lines.map((l) => <li key={l.id}><span><b>{l.name}</b><span class="num">{formatQuantity(l.qty)} {l.unit} at {money(l.unit_cost)}</span></span><span class="num">{money(l.amount)}</span></li>)}</ul>
      <p class="work-total"><span>Total</span><b class="num">{money(po.total)}</b></p>
      <dl class="work-facts">{po.ship_to ? <div><dt>Ship to</dt><dd>{po.ship_to}</dd></div> : <div><dt>Ship to</dt><dd>Ask {po.studio} before you ship</dd></div>}{po.notes && <div><dt>Note</dt><dd>{po.notes}</dd></div>}</dl>
      <a class="btn lg" href={`/api${base}/pdf/po`} target="_blank" rel="noopener"><FileText />Purchase order PDF</a></section>
  </main>
}
