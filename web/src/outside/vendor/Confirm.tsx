import { Check, Upload } from "lucide-preact"
import { useState } from "preact/hooks"
import type { VendorPo } from "../../api/types.ts"
import { Action, Button, Field, FileDrop, Input, toast } from "../../ui/index.tsx"
import { shortDay } from "../../screens/proposals/words.ts"
import type { Save } from "./index.tsx"

export function Confirm({ po, save }: { po: VendorPo; save: Save }) {
  const first = po.status === "sent"
  const [open, setOpen] = useState(first)
  const [ref, setRef] = useState(po.vendor_ref)
  const [eta, setEta] = useState(po.eta ?? "")
  const [sent, setSent] = useState("")
  if (!open) return <section class="work-card work-done"><Check /><p><b>Confirmed{po.vendor_ref && `, your order ${po.vendor_ref}`}</b>{po.eta && <span>Ready around {shortDay(po.eta)}</span>}</p><Button onClick={() => setOpen(true)}>Change</Button></section>
  return <section class="work-card work-now"><h2>{first ? "Confirm this order" : "Your confirmation"}</h2>
    <div class="work-fields">
      <Field label="Your order number"><Input value={ref} onValue={setRef} maxLength={60} /></Field>
      <Field label="When it's ready"><Input type="date" value={eta} onValue={setEta} /></Field>
    </div>
    {sent ? <p class="work-file"><Check />{sent}</p> : <FileDrop onFile={async (f) => { await save(`file?name=${encodeURIComponent(f.name)}`, f); setSent(f.name) }}><Upload /><b class="small">Add your acknowledgment</b><span class="xs">PDF or photo, if you have one</span></FileDrop>}
    <Action look="primary" size="lg" disabled={!ref.trim() && !eta} run={async () => { await save("ack", { vendor_ref: ref.trim(), ...(eta && { eta }) }); setOpen(false); toast("Confirmed. Thank you.") }}>{first ? "Confirm order" : "Save"}</Action>
    {!ref.trim() && !eta && <p class="small muted">Add an order number or a date first.</p>}
  </section>
}
