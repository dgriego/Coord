import { ArrowUpRight, Plus, Truck, X } from "lucide-preact"
import { useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { refresh } from "../../api/data.ts"
import type { PoDetail, Shipment } from "../../api/types.ts"
import { Action, attempt, Button, copy, Field, Input, Select, toast } from "../../ui/index.tsx"
import { shortDay } from "../proposals/words.ts"

export const CARRIERS = ["UPS", "FedEx", "FedEx Freight", "USPS", "DHL", "Estes", "XPO", "Old Dominion", "Other"]

function Row({ s }: { s: Shipment }) {
  const remove = async (): Promise<void> => { if (await attempt(() => api.delete(`/shipments/${s.id}`))) toast("Shipment removed"); await refresh() }
  return <li><Truck /><span class="grow"><b>{s.carrier}</b><span class="muted small">{[s.note, s.eta && `due ${shortDay(s.eta)}`].filter(Boolean).join(", ")}</span></span>
    {s.track_url ? <a class="btn sm" href={s.track_url} target="_blank" rel="noopener noreferrer"><span class="mono truncate">{s.number}</span><ArrowUpRight /></a> : <Button size="sm" onClick={() => copy(s.number, "Number copied")}><span class="mono truncate">{s.number}</span></Button>}
    <Button look="ghost" size="sm" icon aria-label={`Remove ${s.carrier} ${s.number}`} onClick={remove}><X /></Button></li>
}

/** An order can come in several shipments. */
export function Tracking({ d }: { d: PoDetail }) {
  const [adding, setAdding] = useState(false)
  const [carrier, setCarrier] = useState(CARRIERS[0]!)
  const [number, setNumber] = useState("")
  const [eta, setEta] = useState("")
  const [note, setNote] = useState("")
  const add = async (): Promise<void> => {
    await api.post(`/pos/${d.po.id}/shipments`, { carrier, number: number.trim(), note, ...(eta && { eta }) })
    setNumber(""); setNote(""); setEta(""); setAdding(false)
    await refresh()
  }
  return <section class="card pad po-freight">
    <div class="section-head"><h3>Tracking</h3>{!adding && <Button size="sm" onClick={() => setAdding(true)}><Plus />{d.shipments.length ? "Another shipment" : "Add tracking"}</Button>}</div>
    {d.shipments.length > 0 && <ul>{d.shipments.map((s) => <Row key={s.id} s={s} />)}</ul>}
    {d.shipments.length === 0 && !adding && <p class="muted small">Nothing has shipped yet.</p>}
    {adding && <div class="po-ship">
      <Field label="Carrier"><Select value={carrier} onPick={setCarrier} options={CARRIERS.map((c) => ({ value: c, label: c }))} /></Field>
      <Field label="Tracking number"><Input autofocus value={number} onValue={setNumber} /></Field>
      <Field label="Due, if you know"><Input type="date" value={eta} onValue={setEta} /></Field>
      <Field label="What's in it"><Input value={note} onValue={setNote} placeholder="Second chair" /></Field>
      <div class="row"><Button onClick={() => setAdding(false)}>Cancel</Button><Action look="primary" disabled={!number.trim()} run={add}>Add</Action></div>
    </div>}
  </section>
}
