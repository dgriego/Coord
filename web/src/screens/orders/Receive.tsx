import { Camera, Check } from "lucide-preact"
import { useState } from "preact/hooks"
import { api, fileUrl } from "../../api/client.ts"
import { refresh } from "../../api/data.ts"
import type { Component, Item, PoDetail } from "../../api/types.ts"
import { formatQuantity } from "../../money/index.ts"
import { Action, Button, CheckMark, Dialog, Field, FileDrop, Segmented, Swatch, toast } from "../../ui/index.tsx"
import { itemOf } from "./Lines.tsx"

/** What hasn't arrived from an order. */
export const missing = (d: PoDetail): Component[] => d.components.filter((c) => c.stage !== "received" && c.stage !== "installed")

export function ReceiveDialog({ parts, items, onClose }: { parts: Component[]; items: Item[]; onClose: () => void }) {
  const [here, setHere] = useState(() => new Set(parts.map((c) => c.id)))
  const [broken, setBroken] = useState(new Set<string>())
  const [state, setState] = useState<"good" | "damaged">("good")
  const [note, setNote] = useState("")
  const [photo, setPhoto] = useState<string | null>(null)
  const arrived = parts.filter((c) => here.has(c.id)), damaged = state === "damaged"
  // With one thing on the truck there's no need to ask which one broke.
  const bad = !damaged ? [] : arrived.length === 1 ? arrived : arrived.filter((c) => broken.has(c.id)), good = arrived.filter((c) => !bad.includes(c))
  const flip = (set: Set<string>, id: string): Set<string> => { const n = new Set(set); if (!n.delete(id)) n.add(id); return n }
  const save = async (): Promise<void> => {
    if (bad.length) await api.post("/receive", { component_ids: bad.map((c) => c.id), damaged: true, note, ...(photo && { photo }) })
    if (good.length) await api.post("/receive", { component_ids: good.map((c) => c.id), damaged: false, note: "" })
    toast(damaged ? "Noted. It stays flagged until it's put right." : here.size === parts.length ? "Everything is here" : "Marked as here")
    await refresh()
    onClose()
  }
  return <Dialog title={parts.length > 1 ? "What arrived?" : "It's here"} onClose={onClose}>
    <div class="receive">
      {parts.map((c) => { const item = itemOf(items, c.id); return <label key={c.id} class="receive-line"><CheckMark square on={here.has(c.id)} onToggle={() => setHere(flip(here, c.id))} aria-label={c.name} /><Swatch color={item?.color ?? "#c2b7a4"} image={item?.image ?? null} weave={c.com} /><span class="grow"><b>{c.name}</b><span class="muted small">{item?.name}</span></span><span class="num muted">{formatQuantity(c.qty)} {c.unit}</span></label> })}
      <Segmented label="Condition" value={state} onPick={setState} options={[{ value: "good", label: <><Check />All good</> }, { value: "damaged", label: "Something's damaged" }]} />
      {damaged && <>
        {arrived.length > 1 && <div class="field" role="group" aria-label="Which one?"><span>Which one?</span><div class="receive-which">{arrived.map((c) => <button key={c.id} type="button" class="btn" aria-pressed={broken.has(c.id)} onClick={() => setBroken(flip(broken, c.id))}>{broken.has(c.id) && <Check />}{c.name}</button>)}</div></div>}
        <Field label="What's wrong?"><textarea class="textarea" autofocus value={note} placeholder="Split along the back left leg" onInput={(e) => setNote(e.currentTarget.value)} /></Field>
        {photo ? <img class="receive-photo" src={fileUrl(photo)} alt="The damage" /> : <FileDrop accept="image/*" onFile={async (f) => setPhoto((await api.upload(f)).id)}><Camera /><b class="small">Add a photo</b><span class="xs">You'll want it for the claim</span></FileDrop>}
      </>}
    </div>
    <div class="dialog-foot"><Button onClick={onClose}>Cancel</Button><Action look="primary" disabled={arrived.length === 0 || (damaged && (!note.trim() || bad.length === 0))} run={save}>{damaged ? "Flag it" : "Mark as here"}</Action></div>
  </Dialog>
}
