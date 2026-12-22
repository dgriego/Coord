import { Plus, Truck } from "lucide-preact"
import { useState } from "preact/hooks"
import type { VendorPo } from "../../api/types.ts"
import { CARRIERS } from "../../screens/orders/carriers.ts"
import { shortDay } from "../../screens/proposals/words.ts"
import { Action, Button, Field, Input, Select, toast } from "../../ui/index.tsx"
import type { Save } from "./index.tsx"

export function Shipping({ po, save }: { po: VendorPo; save: Save }) {
  const [open, setOpen] = useState(false)
  const [carrier, setCarrier] = useState(CARRIERS[0]!)
  const [number, setNumber] = useState("")
  const [eta, setEta] = useState("")
  const add = async (): Promise<void> => { await save("shipments", { carrier, number: number.trim(), ...(eta && { eta }) }); setNumber(""); setEta(""); setOpen(false); toast("Tracking added. Thank you.") }
  return <section class="work-card"><h2>Shipping</h2>
    {po.shipments.length > 0 && <ul class="work-lines">{po.shipments.map((s) => <li key={s.id}><Truck /><span><b>{s.carrier}</b><span class="mono">{s.number}</span></span>{s.eta && <span>Due {shortDay(s.eta)}</span>}</li>)}</ul>}
    {open ? <>
      <div class="work-fields"><Field label="Carrier"><Select value={carrier} onPick={setCarrier} options={CARRIERS.map((c) => ({ value: c, label: c }))} /></Field><Field label="Tracking number"><Input autofocus value={number} onValue={setNumber} maxLength={60} /></Field><Field label="When it's due, if you know"><Input type="date" value={eta} onValue={setEta} /></Field></div>
      <Action look="primary" size="lg" disabled={!number.trim()} run={add}>Add tracking</Action>
    </> : <Button size="lg" onClick={() => setOpen(true)}><Plus />{po.shipments.length ? "Add another shipment" : "Add tracking"}</Button>}
  </section>
}
