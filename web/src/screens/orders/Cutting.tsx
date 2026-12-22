// The cutting for approval: the studio's memo sample against what the mill will actually ship.
import { Camera, Check } from "lucide-preact"
import { useState } from "preact/hooks"
import { api, fileUrl } from "../../api/client.ts"
import { patchData, refresh } from "../../api/data.ts"
import type { Component, Item, PoDetail } from "../../api/types.ts"
import { Action, Button, cx, Dialog, Field, FileDrop, Input, toast } from "../../ui/index.tsx"
import { itemOf } from "./Lines.tsx"

function Photo({ file, label, empty }: { file: string | null; label: string; empty: preact.ComponentChildren }) {
  const [big, setBig] = useState(false)
  return <figure>
    {file ? <button type="button" class="cut-photo" aria-label={`${label}, see it larger`} onClick={() => setBig(true)}><img src={fileUrl(file)} alt={label} /></button> : empty}
    <figcaption>{label}</figcaption>
    {big && file && <Dialog wide title={label} onClose={() => setBig(false)}><img class="cut-big" src={fileUrl(file)} alt={label} /></Dialog>}
  </figure>
}

function AskAgain({ part, save, onClose }: { part: Component; save: (approve: boolean, note: string) => Promise<void>; onClose: () => void }) {
  const [note, setNote] = useState("")
  return <Dialog title="Ask for a new cutting" onClose={onClose}>
    <div style={{ marginTop: 14 }}><Field label="What's off about it?"><textarea class="textarea" autofocus value={note} placeholder="Greener than the memo. Can you pull from another lot?" onInput={(e) => setNote(e.currentTarget.value)} /></Field></div>
    <p class="hint muted small" style={{ marginTop: 8 }}>The vendor reads this on their page. {part.name} doesn't ship until you approve one.</p>
    <div class="dialog-foot"><Button onClick={onClose}>Cancel</Button><Action look="primary" run={async () => { await save(false, note); onClose() }}>Ask for a new one</Action></div>
  </Dialog>
}

function ByMail({ part, onClose }: { part: Component; onClose: () => void }) {
  const [lot, setLot] = useState("")
  return <Dialog title="A cutting arrived" onClose={onClose}>
    <div class="stack gap-16" style={{ marginTop: 14 }}>
      <Field label="Lot, if it says"><Input value={lot} onValue={setLot} placeholder="24-118" /></Field>
      <FileDrop accept="image/*" onFile={async (f) => { const { id } = await api.upload(f); await api.post(`/components/${part.id}/cutting`, { file_id: id, lot }); await refresh(); onClose() }}><Camera /><b class="small">Take a photo of it</b><span class="xs">or choose one</span></FileDrop>
    </div>
  </Dialog>
}

function Cutting({ part, item, po }: { part: Component; item: Item; po: string }) {
  const [open, setOpen] = useState<"ask" | "mail" | null>(null)
  const review = part.cfa === "review"
  const decide = async (approve: boolean, note = ""): Promise<void> => {
    patchData<PoDetail>(po, (d) => ({ ...d, components: d.components.map((c) => (c.id === part.id ? { ...c, cfa: approve ? "approved" : "rejected" } : c)) }))
    try { await api.post(`/components/${part.id}/cfa`, { approve, note }); toast(approve ? "Approved. They can ship it." : "Asked for a new cutting") } finally { await refresh() }
  }
  if (!review) return <section class={cx("card pad cut-small", part.cfa === "approved" && "fine")}>
    {part.cutting_file && part.cfa === "approved" && <img src={fileUrl(part.cutting_file)} alt="" />}
    <span class="grow">{part.cfa === "approved" ? <><b>Cutting approved</b><span class="muted small">{part.name}{part.cfa_lot && `, lot ${part.cfa_lot}`}</span></> : <><b>{part.cfa === "rejected" ? "New cutting on its way" : "Waiting for a cutting"}</b><span class="muted small">{part.name}. They can send a photo from their link.</span></>}</span>
    {part.cfa === "approved" ? <span class="cut-ok"><Check /></span> : <Button onClick={() => setOpen("mail")}>It came by mail</Button>}
    {open === "mail" && <ByMail part={part} onClose={() => setOpen(null)} />}
  </section>
  return <section class="card cut" aria-label={`Cutting for ${part.name}`}>
    <header><h2>Does it match?</h2><p class="muted">{part.name} for the {item.name}</p></header>
    <div class="cut-pair">
      <Photo file={part.memo_file} label="Your memo sample" empty={<FileDrop accept="image/*" onFile={async (f) => { const { id } = await api.upload(f); await api.put(`/items/${item.id}/memo/${part.id}`, { file_id: id }); await refresh() }}><Camera /><b class="small">Add your memo</b><span class="xs">to see them side by side</span></FileDrop>} />
      <Photo file={part.cutting_file} label={part.cfa_lot ? `Their cutting, lot ${part.cfa_lot}` : "Their cutting"} empty={<div class="cut-photo" />} />
    </div>
    <footer><Button size="lg" onClick={() => setOpen("ask")}>Ask for a new one</Button><Action look="primary" size="lg" run={() => decide(true)}>Approve cutting</Action></footer>
    {open === "ask" && <AskAgain part={part} save={decide} onClose={() => setOpen(null)} />}
  </section>
}

export function Cuttings({ d, items }: { d: PoDetail; items: Item[] }) {
  const parts = d.po.status === "draft" || d.po.status === "cancelled" ? [] : d.components.filter((c) => c.cfa !== "off")
  return <>{parts.map((part) => { const item = itemOf(items, part.id); return item && <Cutting key={part.id} part={part} item={item} po={`/pos/${d.po.id}`} /> })}</>
}
