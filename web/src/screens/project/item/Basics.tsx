import { useState } from "preact/hooks"
import { useData } from "../../../api/data.ts"
import type { Item, ItemType, Room } from "../../../api/types.ts"
import { quantity } from "../../../money/index.ts"
import { EditText, Field, type Option, Select } from "../../../ui/index.tsx"
import { saveItem, saveParts } from "../save.ts"
import { NewType } from "./NewType.tsx"

const NEW = "new"
/** Types, each followed by its own subtypes. */
function options(types: ItemType[]): Option[] {
  const tops = types.filter((t) => !t.parent_id)
  return [{ value: "", label: "No type" }, ...tops.flatMap((t) => {
    const under = types.filter((s) => s.parent_id === t.id)
    const group = under.length ? { group: t.name } : {}
    return [{ value: t.id, label: t.name, ...group }, ...under.map((s) => ({ value: s.id, label: s.name, ...group }))]
  }), { value: NEW, label: "New type…" }]
}
/** A subtype asks its parent's questions first. */
function questions(types: ItemType[], id: string | null): string[] {
  const type = types.find((t) => t.id === id), parent = types.find((t) => t.id === type?.parent_id)
  return [...new Set([...(parent?.fields ?? []), ...(type?.fields ?? [])])]
}

export function Basics({ item: i, rooms }: { item: Item; rooms: Room[] }) {
  const types = useData<ItemType[]>("/types").data ?? []
  const [making, setMaking] = useState(false)
  // Answers stay when the type changes, in case it changes back. Only filled-in ones still show.
  const asked = questions(types, i.type_id), extra = Object.keys(i.specs).filter((k) => i.specs[k] && !asked.includes(k))
  return <section class="item-section" aria-label="Details">
    <div class="item-basics">
      <Field label="Room"><Select value={i.room_id} options={rooms.map((r) => ({ value: r.id, label: r.name }))} onPick={(room_id) => void saveItem(i, { room_id })} /></Field>
      <Field label="How many"><HowMany item={i} /></Field>
      <Field label="Type"><Select value={i.type_id ?? ""} options={options(types)} onPick={(v) => { if (v === NEW) setMaking(true); else void saveItem(i, { type_id: v }) }} /></Field>
    </div>
    {making && <NewType tops={types.filter((t) => !t.parent_id)} onClose={() => setMaking(false)} onMade={(type_id) => { setMaking(false); void saveItem(i, { type_id }) }} />}
    {asked.length + extra.length > 0 && <div class="grid-2">{[...asked, ...extra].map((f) => <Field key={f} label={f}><EditText wraps value={i.specs[f] ?? ""} aria-label={f} onSave={(v) => void saveItem(i, { specs: { ...i.specs, [f]: v } })} /></Field>)}</div>}
  </section>
}

function HowMany({ item: i }: { item: Item }) {
  const save = (text: string): void => {
    const qty = Number(text)
    if (!Number.isInteger(qty) || qty < 1 || qty === i.qty) return
    // Two lamps means ordering two lamps, unless you've already said otherwise.
    const [part, more] = i.components
    const follows = part && !more && !part.locked && part.unit === "ea" && part.qty === i.qty * 1000
    void (follows ? saveParts(i, [{ ...part, qty: quantity(qty * 1000) }], { qty }) : saveItem(i, { qty }))
  }
  return <input class="input num" type="number" min="1" step="1" inputMode="numeric" key={i.qty} defaultValue={String(i.qty)} onBlur={(e) => save(e.currentTarget.value)} onKeyDown={(e) => { if (e.key === "Enter") e.currentTarget.blur() }} />
}
