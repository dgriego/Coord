import { Camera, Check } from "lucide-preact"
import { useState } from "preact/hooks"
import type { VendorPoLine } from "../../api/types.ts"
import { Field, FileDrop, Input, toast } from "../../ui/index.tsx"
import type { Save } from "./index.tsx"

export function CuttingAsk({ line, save, photo }: { line: VendorPoLine; save: Save; photo: (id: string) => string }) {
  const [lot, setLot] = useState("")
  if (line.cfa === "approved" || line.cfa === "review") return <section class="work-card work-done">{line.cutting_file ? <img src={photo(line.cutting_file)} alt="" /> : <Check />}
    <p><b>{line.cfa === "approved" ? "Cutting approved. Go ahead." : "Cutting sent"}</b><span>{line.cfa === "approved" ? line.name : `${line.name}. Please hold until it's approved.`}</span></p></section>
  return <section class="work-card work-now"><h2>{line.cfa === "rejected" ? "Could you send another cutting?" : "Send a cutting first"}</h2>
    {line.cfa === "rejected" && line.cfa_note && <blockquote>{line.cfa_note}</blockquote>}
    <p class="work-help">{line.name}. A photo in daylight, from the lot you'll ship. Please hold the order until it's approved.</p>
    <Field label="Lot number"><Input value={lot} onValue={setLot} maxLength={40} /></Field>
    <FileDrop accept="image/*" onFile={async (f) => { await save(`cutting/${line.id}?name=${encodeURIComponent(f.name)}&lot=${encodeURIComponent(lot)}`, f); toast("Sent. They'll look at it soon.") }}><Camera /><b class="small">Take a photo</b><span class="xs">or choose one</span></FileDrop>
  </section>
}
