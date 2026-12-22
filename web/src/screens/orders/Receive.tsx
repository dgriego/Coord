import { Camera, Check } from "lucide-preact"
import { useState } from "preact/hooks"
import { api, fileUrl } from "../../api/client.ts"
import { refresh } from "../../api/data.ts"
import type { Item, PoDetail } from "../../api/types.ts"
import { formatQuantity } from "../../money/index.ts"
import { Action, Button, CheckMark, Dialog, Field, FileDrop, Segmented, Swatch, toast } from "../../ui/index.tsx"
import { itemOf } from "./Lines.tsx"

export function ReceiveDialog({ d, items, onClose }: { d: PoDetail; items: Item[]; onClose: () => void }) {
  const left = d.components.filter((c) => c.stage !== "received" && c.stage !== "installed")
  const [here, setHere] = useState(() => new Set(left.map((c) => c.id)))
  const [state, setState] = useState<"good" | "damaged">("good")
  const [note, setNote] = useState("")
  const [photo, setPhoto] = useState<string | null>(null)
  const damaged = state === "damaged"
  const toggle = (id: string): void => { const n = new Set(here); if (!n.delete(id)) n.add(id); setHere(n) }
  const save = async (): Promise<void> => {
    await api.post("/receive", { component_ids: [...here], damaged, note, ...(photo && { photo }) })
    toast(damaged ? "Noted. It stays flagged until it's put right." : here.size === left.length ? "Everything is here" : "Marked as here")
    await refresh()
    onClose()
  }
  return <Dialog title={left.length > 1 ? "What arrived?" : "It's here"} onClose={onClose}>
    <div class="receive">
      {left.map((c) => { const item = itemOf(items, c.id); return <label key={c.id} class="receive-line"><CheckMark square on={here.has(c.id)} onToggle={() => toggle(c.id)} aria-label={c.name} /><Swatch color={item?.color ?? "#c2b7a4"} image={item?.image ?? null} weave={c.com} /><span class="grow"><b>{c.name}</b><span class="muted small">{item?.name}</span></span><span class="num muted">{formatQuantity(c.qty)} {c.unit}</span></label> })}
      <Segmented label="Condition" value={state} onPick={setState} options={[{ value: "good", label: <><Check />All good</> }, { value: "damaged", label: "Something's damaged" }]} />
      {damaged && <>
        <Field label="What's wrong?"><textarea class="textarea" autofocus value={note} placeholder="Split along the back left leg" onInput={(e) => setNote(e.currentTarget.value)} /></Field>
        {photo ? <img class="receive-photo" src={fileUrl(photo)} alt="The damage" /> : <FileDrop accept="image/*" onFile={async (f) => setPhoto((await api.upload(f)).id)}><Camera /><b class="small">Add a photo</b><span class="xs">You'll want it for the claim</span></FileDrop>}
      </>}
    </div>
    <div class="dialog-foot"><Button onClick={onClose}>Cancel</Button><Action look="primary" disabled={here.size === 0 || (damaged && !note.trim())} run={save}>{damaged ? "Flag it" : "Mark as here"}</Action></div>
  </Dialog>
}
