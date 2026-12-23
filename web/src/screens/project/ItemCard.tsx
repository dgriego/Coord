import { signal } from "@preact/signals"
import { Check } from "lucide-preact"
import type { ComponentChildren } from "preact"
import type { Item } from "../../api/types.ts"
import { Link } from "../../router.tsx"
import { cx, money, Pill, stepLabel, Swatch, Track } from "../../ui/index.tsx"
import { arrived, type Reading } from "./add.ts"
import { isDragged, lift, putDown } from "./drag.ts"

/** The items chosen for a proposal, or null when nobody is choosing. */
export const picked = signal<Set<string> | null>(null)
/** Once a client has paid for something there's nothing left to propose. */
export const canPropose = (i: Item): boolean => i.price > 0 && (["specified", "proposed", "approved"] as Item["journey"][]).includes(i.journey)
export function togglePick(ids: string[], on: boolean): void {
  const now = new Set(picked.value)
  for (const id of ids) if (on) now.add(id); else now.delete(id)
  picked.value = now
}

/** Where a card opens, and what goes where the photo does. */
export interface CardLook { to: (i: Item) => string; picture: (i: Item) => ComponentChildren }
export function ItemCard({ item: i, marker, lit, look }: { item: Item; marker: boolean; /** Something about it needs you. */ lit?: boolean; look?: CardLook | undefined }) {
  const choosing = picked.value !== null, on = picked.value?.has(i.id) ?? false
  const inside = <>
    {look ? look.picture(i) : <Swatch color={i.color} image={i.image} weave />}
    {i.flag && !choosing && <span class="thing-flag"><Pill tone="warn">{i.flag}</Pill></span>}
    {choosing && canPropose(i) && <span class={cx("thing-pick", on && "on")}><Check /></span>}
    <div class="thing-body">
      <span class="thing-name">{i.name}{i.qty > 1 && <span class="muted"> × {i.qty}</span>}</span>
      <span class="thing-line"><span>{stepLabel(i.journey)}</span><span class="num">{i.price > 0 && money(i.price)}</span></span>
      <Track at={i.journey} stuck={i.flag === "Damaged"} />
    </div>
  </>
  const name = cx("thing", marker && "marker", isDragged(i.id) && "lifted", arrived.value === i.id && "arrived", on && "on", lit && "lit")
  if (choosing) return <button type="button" class={name} data-item={i.id} disabled={!canPropose(i)} role="checkbox" aria-checked={on} onClick={() => togglePick([i.id], !on)}>{inside}</button>
  return <div class={name} data-item={i.id} draggable onDragStart={(e) => lift(e, i)} onDragEnd={putDown}><Link to={look?.to(i) ?? `/item/${i.id}`}>{inside}</Link></div>
}

export const ReadingCard = ({ reading: r }: { reading: Reading }) => <div class="thing reading" role="status">
  <div class="swatch" /><div class="thing-body"><span class="thing-name">Reading {r.host}…</span><i /><i /></div>
</div>
