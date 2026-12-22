// One purchase order: where it is, what's in it, and the one thing to do next.
import { ArrowRight, Ban, Download, Link2, MoreHorizontal, Trash2 } from "lucide-preact"
import { useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { patchData, refresh, useData } from "../../api/data.ts"
import type { Hub, PoDetail, PoPatch, ShareLink } from "../../api/types.ts"
import { signedIn } from "../../me.ts"
import { back, Link } from "../../router.tsx"
import { PdfPages } from "../../outside/PdfPages.tsx"
import { Action, ago, attempt, Button, confirm, Dot, EditText, Empty, Ghost, Menu, toast } from "../../ui/index.tsx"
import { ShareDialog } from "../billing/ShareDialog.tsx"
import { Confirmation } from "./Confirmation.tsx"
import { Cuttings } from "./Cutting.tsx"
import { Lines } from "./Lines.tsx"
import { Damages } from "./Damage.tsx"
import { missing, ReceiveDialog } from "./Receive.tsx"
import { Tracking } from "./Tracking.tsx"
import { poSteps, poStory } from "./story.ts"
import "../../styles/docs.css"
import "../../styles/orders.css"

type Open = "share" | "receive" | null
const message = (d: PoDetail, me: string): string =>
  `Hi,\n\nHere's ${d.po.code}. You can confirm it${d.components.some((c) => c.com) ? ", send a photo of the cutting" : ""} and add tracking on the same page. No sign-in needed.\n\nThank you,\n${me}`

function Next({ d, send, open }: { d: PoDetail; send: () => Promise<void>; open: (o: Open) => void }) {
  const costs = signedIn.value.person.sees_costs
  if (d.po.status === "draft") return costs ? <Action look="primary" size="lg" run={send}>Send to {d.po.vendor_name}<ArrowRight /></Action> : null
  if (d.po.status === "cancelled" || d.po.status === "received") return null
  if (d.po.status === "shipped") return <Button look="primary" size="lg" onClick={() => open("receive")}>It's here</Button>
  return d.link && <Button size="lg" onClick={() => open("share")}><Link2 />Vendor link</Button>
}

function More({ d, open }: { d: PoDetail; open: (o: Open) => void }) {
  const { status, id, code } = d.po, costs = signedIn.value.person.sees_costs
  const cancel = async (): Promise<void> => {
    if (!await confirm(`Cancel ${code}?`, "Its pieces go back to “To order”. Let the vendor know too, Coord doesn't write to them.", "Cancel order")) return
    await attempt(() => api.post(`/pos/${id}/cancel`))
    await refresh()
  }
  const items = [
    costs && status !== "draft" && status !== "cancelled" ? { label: "Download PDF", icon: <Download />, run: () => { window.open(`/api/pos/${id}/pdf`, "_blank", "noopener") } } : null,
    d.link && status === "shipped" ? { label: "Vendor link", icon: <Link2 />, run: () => open("share") } : null,
    status !== "draft" && status !== "shipped" && status !== "received" && status !== "cancelled" ? { label: "It's already here", icon: <ArrowRight />, run: () => open("receive") } : null,
    costs && status === "draft" ? { label: "Delete draft", icon: <Trash2 />, danger: true, run: () => void attempt(() => api.delete(`/pos/${id}`)).then((ok) => { if (ok) { toast("Draft deleted"); back(); void refresh() } }) } : null,
    costs && status !== "draft" && status !== "cancelled" && status !== "received" ? { label: "Cancel order", icon: <Ban />, danger: true, run: () => void cancel() } : null,
  ].filter((i) => i !== null)
  return items.length > 0 ? <Menu label="More" trigger={<MoreHorizontal />} items={items} /> : null
}

/** A cancelled order has let go of its pieces, so what happened to it says what they were. */
function History({ d }: { d: PoDetail }) {
  return <section class="card pad po-details" aria-label="What happened">{d.activity.map((a) => <p key={`${a.at}${a.text}`}><b>{a.who}</b> {a.text} <span class="faint">{ago(a.at)}</span></p>)}</section>
}

function Details({ d }: { d: PoDetail }) {
  const draft = d.po.status === "draft", can = signedIn.value.person.sees_costs && draft
  const save = (p: PoPatch): void => { patchData<PoDetail>(`/pos/${d.po.id}`, (x) => ({ ...x, notes: p.notes ?? x.notes, po: { ...x.po, ship_to: p.ship_to ?? x.po.ship_to } })); void attempt(() => api.patch(`/pos/${d.po.id}`, p)).then(refresh) }
  if (!can && !d.notes && !d.po.ship_to) return null
  return <section class="card pad po-details">
    <div><h3>Ships to</h3>{can ? <EditText multiline aria-label="Ships to" placeholder="Where should they send it?" value={d.po.ship_to} onSave={(ship_to) => save({ ship_to })} /> : <p>{d.po.ship_to}</p>}</div>
    {(can || d.notes) && <div><h3>Note to the vendor</h3>{can ? <EditText multiline aria-label="Note to the vendor" placeholder="Anything they should know" value={d.notes} onSave={(notes) => save({ notes })} /> : <p>{d.notes}</p>}</div>}
  </section>
}

export default function PoPage({ params }: { params: Record<string, string> }) {
  const path = `/pos/${params.id}`
  const { data: d, error } = useData<PoDetail>(path)
  const { data: hub } = useData<Hub>(d ? `/projects/${d.po.project_id}` : null)
  const [open, setOpen] = useState<Open>(null)
  const [link, setLink] = useState<ShareLink | null>(null)
  if (error && !d) return <div class="page"><Empty title="This order isn't here">{error.message}</Empty></div>
  if (!d) return <div class="page"><Ghost height={420} /></div>
  const me = signedIn.value, costs = me.person.sees_costs, draft = d.po.status === "draft", off = d.po.status === "cancelled"
  const send = async (): Promise<void> => { const sent = await api.post<PoDetail>(`${path}/send`); patchData<PoDetail>(path, () => sent); setLink(sent.link); setOpen("share"); await refresh() }
  const share = link ?? d.link
  // A new address when something printed on it changes, so the preview is drawn again.
  const paper = new URLSearchParams({ status: d.po.status, notes: d.notes, to: d.po.ship_to })
  return <div class="page po">
    <header class="doc-head">
      <div class="grow">
        <Link to={`/p/${d.po.project_id}/orders`} class="doc-from">{hub && <><Dot color={hub.project.color} />{hub.project.name}</>}</Link>
        <h1>{d.po.vendor_name}<span class="mono">{d.po.code}</span></h1>
        <p class="doc-story">{poStory(d, me.today)}</p>
      </div>
      <div class="row"><More d={d} open={setOpen} /><Next d={d} send={send} open={setOpen} /></div>
    </header>
    {!off && !draft && <ol class="po-steps" aria-label="Progress">{poSteps(d.po).map((s) => <li key={s.label} class={s.state} aria-current={s.state === "now" ? "step" : undefined}>{s.label}</li>)}</ol>}
    <div class={costs && !off ? "po-grid" : "po-grid alone"}>
      <div class="po-main">
        {hub && <Damages d={d} items={hub.items} />}
        {hub && <Cuttings d={d} items={hub.items} />}
        {off ? <History d={d} /> : <Lines d={d} items={hub?.items ?? []} />}
        {!draft && !off && <Confirmation d={d} />}
        {!draft && !off && <Tracking d={d} />}
        <Details d={d} />
      </div>
      {costs && !off && <aside class="po-paper"><PdfPages url={`/api/pos/${d.po.id}/pdf?${paper}`} label={`${d.po.code}, as the vendor sees it`} /></aside>}
    </div>
    {open === "share" && share && <ShareDialog title={`${d.po.code} is ready for ${d.po.vendor_name}`} url={share.url} subject={`${d.po.code} from ${me.studio.name}`} message={message(d, me.person.name)} onClose={() => { setOpen(null); setLink(null) }} />}
    {open === "receive" && <ReceiveDialog parts={missing(d)} items={hub?.items ?? []} onClose={() => setOpen(null)} />}
  </div>
}
