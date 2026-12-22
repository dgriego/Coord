import { FileText, Upload } from "lucide-preact"
import { useState } from "preact/hooks"
import { api, fileUrl } from "../../api/client.ts"
import { refresh } from "../../api/data.ts"
import type { AckIn, PoDetail } from "../../api/types.ts"
import { attempt, Button, EditText, Field, FileDrop, Input, toast } from "../../ui/index.tsx"

/** The vendor's side of the order: their number, their date, their paperwork. */
export function Confirmation({ d }: { d: PoDetail }) {
  const waiting = d.po.status === "sent"
  const [open, setOpen] = useState(!waiting)
  const save = async (a: AckIn, said?: string): Promise<void> => {
    if (await attempt(() => api.post(`/pos/${d.po.id}/ack`, a)) && said) toast(said)
    await refresh()
  }
  const drop = <FileDrop onFile={async (f) => { const { id } = await api.upload(f, true); await save({ file: id }, "Saved with the order"); setOpen(true) }}><Upload /><b class="small">{waiting ? "Drop what they sent back" : "Add their paperwork"}</b><span class="xs">PDF or photo</span></FileDrop>
  if (!open && waiting) return <section class="card pad po-ack"><div class="section-head"><h3>Did they confirm it?</h3><Button size="sm" onClick={() => setOpen(true)}>Fill it in</Button></div>{drop}</section>
  return <section class="card pad po-ack"><h3>Their confirmation</h3>
    <div class="grid-2">
      <Field label="Their order number"><EditText aria-label="Their order number" value={d.po.vendor_ref} onSave={(vendor_ref) => void save({ vendor_ref })} /></Field>
      <Field label="Expected"><Input type="date" value={d.po.eta ?? ""} onValue={(eta) => { if (eta) void save({ eta }) }} /></Field>
    </div>
    {d.ack_file ? <a class="file-chip" href={fileUrl(d.ack_file.id)} target="_blank" rel="noopener"><FileText /><span class="truncate">{d.ack_file.name}</span></a> : drop}
  </section>
}
