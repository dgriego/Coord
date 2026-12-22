// One invoice, as the client reads it, with what's been paid beside it.
import { Download, Link2, MoreHorizontal, Send, Trash2 } from "lucide-preact"
import { useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { refresh, useData } from "../../api/data.ts"
import type { Hub, Invoice, ShareLink } from "../../api/types.ts"
import { signedIn } from "../../me.ts"
import { back, Link } from "../../router.tsx"
import { Action, attempt, dayOf, Dot, Empty, Ghost, Menu, money, toast } from "../../ui/index.tsx"
import { clientMessage } from "../proposals/message.ts"
import { invoiceSays, midSentence, shortDay } from "../proposals/words.ts"
import { Payments } from "./Payments.tsx"
import { ShareDialog } from "./ShareDialog.tsx"
import "../../styles/docs.css"
import "../../styles/billing.css"

function Sheet({ v, hub }: { v: Invoice; hub: Hub | undefined }) {
  return <section class="card invoice-sheet">
    <header><div><span class="muted small">For</span><b>{hub?.project.client_name}</b></div><div class="r"><span class="muted small">{v.sent ? "Sent" : "Made"}</span><b>{shortDay(dayOf(v.sent ?? v.created))}</b></div></header>
    <ul>{v.lines.map((l) => <li key={`${l.kind}${l.text}${l.detail}`}><span class="grow"><b>{l.text}</b>{l.detail && <span class="muted small">{l.detail}</span>}</span><span class="num">{money(l.amount)}</span></li>)}</ul>
    <p class="invoice-total"><span>Total</span><b class="num">{money(v.total)}</b></p>
    {v.refund > 0 && <p class="invoice-refund">Send {money(v.refund)} back to {midSentence(hub?.project.client_name ?? "the client")}. It's what was left of the {signedIn.value.studio.upfront_name.toLowerCase()}.</p>}
  </section>
}

export default function InvoicePage({ params }: { params: Record<string, string> }) {
  const path = `/invoices/${params.id}`
  const { data: v, error } = useData<Invoice>(path)
  const { data: hub } = useData<Hub>(v ? `/projects/${v.project_id}` : null)
  const [link, setLink] = useState<ShareLink | null>(null)
  if (error && !v) return <div class="page"><Empty title="This invoice isn't here">{error.message}</Empty></div>
  if (!v) return <div class="page"><Ghost height={420} /></div>
  const draft = v.status === "draft", me = signedIn.value
  const send = async (): Promise<void> => { setLink((await api.post<{ link: ShareLink }>(`${path}/send`)).link); await refresh() }
  const remove = async (): Promise<void> => { if (await attempt(() => api.delete(path))) { toast("Draft deleted. Its hours can be billed again."); back(); await refresh() } }
  return <div class="page">
    <header class="doc-head"><div class="grow">
      <Link to={`/p/${v.project_id}/billing`} class="doc-from">{hub && <><Dot color={hub.project.color} />{hub.project.name}</>}</Link>
      <h1>Invoice {v.number}</h1><p class="doc-story">{draft ? "Check it over, then send it." : `${invoiceSays(v, me.today).text}.`}</p></div>
      <div class="row"><Menu label="More" trigger={<MoreHorizontal />} items={[{ label: "Download PDF", icon: <Download />, run: () => { window.open(`/api${path}/pdf`, "_blank", "noopener") } }, ...(draft ? [{ label: "Delete draft", icon: <Trash2 />, danger: true, run: () => void remove() }] : [])]} />
        {draft ? <Action look="primary" size="lg" run={send}><Send />Send to {midSentence(hub?.project.client_name ?? "the client")}</Action> : <Action size="lg" run={async () => setLink(await api.post<ShareLink>(`/links/client/${v.project_id}`))}><Link2 />Client link</Action>}</div></header>
    <div class="prop-grid"><Sheet v={v} hub={hub} />{!draft && <aside class="prop-side"><Payments primary={v.received < v.total} total={v.total} received={v.received} payments={v.payments} what={`invoice ${v.number}`} save={(b) => api.post(`${path}/payments`, b)} /></aside>}</div>
    {link && <ShareDialog title={`Invoice ${v.number} is ready to send`} url={link.url} email={hub?.project.client_email ?? ""} subject={`Invoice ${v.number} from ${me.studio.name}`} onClose={() => setLink(null)} message={clientMessage(hub, me.person.name, `Invoice ${v.number} for ${hub?.project.name ?? "your project"} is on your page, along with how to pay.`)} />}
  </div>
}
