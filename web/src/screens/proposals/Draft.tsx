import { Plus, X } from "lucide-preact"
import { useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { patchData, refresh } from "../../api/data.ts"
import type { Hub, Proposal, ProposalPatch } from "../../api/types.ts"
import { Link } from "../../router.tsx"
import { attempt, Button, EditText, money, Swatch, toast } from "../../ui/index.tsx"
import { open, PickItems } from "./PickItems.tsx"

export function byRoom<L extends { room: string }>(lines: L[]): [string, L[]][] {
  const rooms = new Map<string, L[]>()
  for (const l of lines) rooms.set(l.room, [...(rooms.get(l.room) ?? []), l])
  return [...rooms]
}

export function Draft({ p, hub }: { p: Proposal; hub: Hub | undefined }) {
  const [picking, setPicking] = useState(false)
  const path = `/proposals/${p.id}`, ids = p.lines.flatMap((l) => l.item_id ?? [])
  const save = async (b: ProposalPatch): Promise<void> => { await attempt(() => api.patch(path, b)); await refresh() }
  const drop = (id: string, name: string): void => {
    patchData<Proposal>(path, (d) => ({ ...d, lines: d.lines.filter((l) => l.item_id !== id) }))
    void save({ item_ids: ids.filter((i) => i !== id) })
    toast(`Took out ${name}`, { undo: () => void save({ item_ids: ids }) })
  }
  return <>
    <section class="prop-note"><h3>A note to go with it</h3><EditText multiline aria-label="A note to go with it" placeholder="Why these pieces, and what to decide first" value={p.note} onSave={(note) => { patchData<Proposal>(path, (d) => ({ ...d, note })); void save({ note }) }} /></section>
    {byRoom(p.lines).map(([room, lines]) => <section key={room}>
      <h3 class="prop-room">{room}</h3>
      <div class="card">{lines.map((l) => <div key={l.id} class="prop-line">
        <Swatch color={l.color} image={l.image} />
        <span class="grow"><Link to={`/item/${l.item_id}`}><b>{l.name}</b></Link><span class="muted small">{[l.qty > 1 && `${l.qty} of them`, l.detail].filter(Boolean).join(" · ")}</span></span>
        <span class="num prop-price">{money(l.price)}{l.freight > 0 && <span class="muted small">+ {money(l.freight)} freight</span>}</span>
        <Button look="ghost" size="sm" icon aria-label={`Take out ${l.name}`} onClick={() => drop(l.item_id!, l.name)}><X /></Button>
      </div>)}</div>
    </section>)}
    <Button class="prop-add" onClick={() => setPicking(true)} disabled={!hub}><Plus />Add or remove pieces</Button>
    {picking && hub && <PickItems hub={hub} title="What's in it?" items={hub.items.filter((i) => open(i) || ids.includes(i.id))} start={ids} done={() => "Done"} onClose={() => setPicking(false)} onDone={async (item_ids) => { await save({ item_ids }); setPicking(false) }} />}
  </>
}
