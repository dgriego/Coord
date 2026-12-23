import { useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { refresh } from "../../api/data.ts"
import type { Hub, Item, Proposal } from "../../api/types.ts"
import { go } from "../../router.tsx"
import { Action, Button, CheckMark, Dialog, Empty, money, plural, Swatch } from "../../ui/index.tsx"

type PickProps = { hub: Hub; title: string; items: Item[]; start: string[]; done: (ids: string[]) => string; onDone: (ids: string[]) => Promise<unknown>; onClose: () => void; prices?: boolean; /** Said when there's nothing to pick. */ empty?: string; note?: string }
/** Tick pieces, room by room. Used by proposals and schedules. */
export function PickItems({ hub, title, items, start, done, onDone, onClose, prices = true, empty = "Every piece is already with the client or ordered.", note }: PickProps) {
  const [on, setOn] = useState(() => new Set(start))
  const flip = (ids: string[], to: boolean): void => { const n = new Set(on); for (const id of ids) if (to) n.add(id); else n.delete(id); setOn(n) }
  const rooms = hub.rooms.map((r) => ({ room: r, inside: items.filter((i) => i.room_id === r.id) })).filter((r) => r.inside.length > 0)
  const ids = items.filter((i) => on.has(i.id)).map((i) => i.id)
  return <Dialog title={title} onClose={onClose}>
    {rooms.length === 0 ? <Empty title="Nothing left to pick"><p>{empty}</p></Empty> : <div class="pick">
      {rooms.map(({ room, inside }) => { const all = inside.every((i) => on.has(i.id)); return <section key={room.id}>
        <header><h3>{room.name}</h3><Button look="ghost" size="sm" onClick={() => flip(inside.map((i) => i.id), !all)}>{all ? "None" : "All"}</Button></header>
        {inside.map((i) => <label key={i.id} class="pick-line"><CheckMark square on={on.has(i.id)} onToggle={() => flip([i.id], !on.has(i.id))} aria-label={i.name} /><Swatch color={i.color} image={i.image} />
          <span class="grow truncate">{i.name}{i.client === "declined" && <span class="muted small"> · said no before</span>}</span>{prices && <span class="num muted">{money(i.price)}</span>}</label>)}
      </section> })}
    </div>}
    {note && <p class="muted small" style={{ marginTop: 14 }}>{note}</p>}
    <div class="dialog-foot"><Button onClick={onClose}>Cancel</Button><Action look="primary" disabled={ids.length === 0} run={() => onDone(ids)}>{done(ids)}</Action></div>
  </Dialog>
}

/** Pieces a client could still say yes to. */
export const open = (i: Item): boolean => (i.client === "none" || i.client === "declined" || i.client === "proposed") && i.components.every((c) => c.column_id === null)

export function NewProposal({ hub, onClose }: { hub: Hub; onClose: () => void }) {
  const items = hub.items.filter(open)
  return <PickItems hub={hub} title="What's in it?" items={items} start={items.filter((i) => i.client === "none").map((i) => i.id)} done={(ids) => (ids.length ? `Start with ${plural(ids.length, "piece")}` : "Start")} onClose={onClose}
    onDone={async (item_ids) => { const p = await api.post<Proposal>(`/projects/${hub.project.id}/proposals`, { item_ids }); go(`/proposal/${p.id}`); await refresh() }} />
}
