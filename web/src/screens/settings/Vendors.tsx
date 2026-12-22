import { Plus, Search } from "lucide-preact"
import { useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { patchData, refresh, useData } from "../../api/data.ts"
import type { Vendor, VendorPatch } from "../../api/types.ts"
import { go, query } from "../../router.tsx"
import { Action, attempt, Button, confirm, Dialog, EditText, Empty, Field, Ghost, Input, plural } from "../../ui/index.tsx"

const pace = (v: Vendor): string => [v.open_orders > 0 && `${plural(v.open_orders, "open order")}`, v.ack_days !== null && `confirms in about ${plural(v.ack_days, "day")}`].filter(Boolean).join(", ").replace(/^./, (c) => c.toUpperCase())

function VendorDialog({ v, onClose }: { v: Vendor; onClose: () => void }) {
  const save = (p: VendorPatch): void => { patchData<Vendor[]>("/vendors", (l) => l.map((x) => (x.id === v.id ? { ...x, ...p } : x))); void attempt(() => api.patch(`/vendors/${v.id}`, p)).then(refresh) }
  const text = (key: "email" | "phone" | "website" | "account", label: string, hint = "") => <Field label={label}><EditText aria-label={label} placeholder={hint} value={v[key]} onSave={(x) => save({ [key]: x })} /></Field>
  const remove = async (): Promise<void> => { if (await confirm(`Delete ${v.name}?`, "This can't be undone.", "Delete vendor") && await attempt(() => api.delete(`/vendors/${v.id}`))) { onClose(); await refresh() } }
  return <Dialog title={v.name} onClose={onClose}><div class="set-form" style={{ marginTop: 14 }}>
    {pace(v) && <p class="muted">{pace(v)}.</p>}
    <Field label="Name"><EditText aria-label="Name" value={v.name} onSave={(name) => { if (name) save({ name }) }} /></Field>
    <div class="grid-2">{text("email", "Email")}{text("phone", "Phone")}{text("website", "Website")}{text("account", "Your account number")}</div>
    <Field label="Notes"><EditText multiline aria-label="Notes" placeholder="Ask for Dana. Closed in August." value={v.notes} onSave={(notes) => save({ notes })} /></Field></div>
    <div class="dialog-foot"><Button look="ghost" onClick={() => void remove()}>Delete vendor</Button><span class="grow" /><Button look="primary" onClick={onClose}>Done</Button></div></Dialog>
}

function NewVendor({ onClose, onMade }: { onClose: () => void; onMade: (id: string) => void }) {
  const [name, setName] = useState("")
  const [email, setEmail] = useState("")
  return <Dialog title="New vendor" onClose={onClose}><div class="grid-2" style={{ marginTop: 16 }}><Field label="Name"><Input autofocus value={name} onValue={setName} /></Field><Field label="Email, for orders"><Input type="email" value={email} onValue={setEmail} /></Field></div>
    <div class="dialog-foot"><Button onClick={onClose}>Cancel</Button><Action look="primary" disabled={!name.trim()} run={async () => { const v = await api.post<Vendor>("/vendors", { name: name.trim(), email: email.trim() }); await refresh(); onMade(v.id) }}>Add vendor</Action></div></Dialog>
}

export function Vendors() {
  const { data } = useData<Vendor[]>("/vendors")
  const [q, setQ] = useState("")
  const [adding, setAdding] = useState(false)
  const at = query.value.get("open"), open = data?.find((v) => v.id === at)
  if (!data) return <Ghost height={320} />
  const show = (id: string | null): void => go(id ? `/settings/vendors?open=${id}` : "/settings/vendors", true)
  const list = data.filter((v) => v.name.toLowerCase().includes(q.trim().toLowerCase()))
  return <>
    <header class="set-head"><h2>Vendors</h2><div class="row">{data.length > 8 && <div class="find-small"><Search /><Input small type="search" value={q} onValue={setQ} placeholder="Find" aria-label="Find a vendor" /></div>}<Button look="primary" onClick={() => setAdding(true)}><Plus />New vendor</Button></div></header>
    {data.length === 0 ? <Empty title="No vendors yet"><p>They also get added as you clip pieces from their sites.</p></Empty> : <div class="card doc-list">{list.map((v) => <button key={v.id} type="button" class="doc-row" onClick={() => show(v.id)}><span class="grow"><b>{v.name}</b></span><span class="muted small">{pace(v)}</span></button>)}{list.length === 0 && <p class="muted" style={{ padding: 20 }}>No vendor by that name.</p>}</div>}
    {open && <VendorDialog v={open} onClose={() => show(null)} />}
    {adding && <NewVendor onClose={() => setAdding(false)} onMade={(id) => { setAdding(false); show(id) }} />}
  </>
}
