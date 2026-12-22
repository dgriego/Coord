import { Layers2, Plus, X } from "lucide-preact"
import type { TargetedKeyboardEvent } from "preact"
import { useRef, useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { patchData, refresh } from "../../api/data.ts"
import type { Hub, Schedule, ScheduleRow, ScheduleRowIn, ScheduleRowPatch } from "../../api/types.ts"
import { attempt, Button, cx, EditText, toast } from "../../ui/index.tsx"
import { PickItems } from "../proposals/PickItems.tsx"

const COLUMNS = [["tag", "Tag"], ["name", "What it is"], ["location", "Where"], ["qty", "Qty"], ["finish", "Finish"], ["spec", "Spec"], ["notes", "Notes"]] as const
type Key = (typeof COLUMNS)[number][0]

function patchOf(key: Key, text: string): ScheduleRowPatch | null {
  if (key !== "qty") return { [key]: text }
  return /^\d{1,5}$/.test(text) ? { qty: Number(text) } : null
}

/** Enter and the arrows move between rows, the way a spreadsheet does. */
function onKeys(e: TargetedKeyboardEvent<HTMLElement>): void {
  const cell = (e.target as HTMLElement).closest<HTMLElement>("td"), row = cell?.parentElement
  if (!cell || !row || !["Enter", "ArrowDown", "ArrowUp"].includes(e.key)) return
  const to = (e.key === "ArrowUp" || (e.key === "Enter" && e.shiftKey) ? row.previousElementSibling : row.nextElementSibling) as HTMLElement | null
  const input = to?.querySelector<HTMLInputElement>(`td[data-key="${cell.dataset.key}"] input`)
  if (!input) return
  e.preventDefault()
  input.focus()
  input.select()
}

export function Grid({ s, hub }: { s: Schedule; hub: Hub | undefined }) {
  const [picking, setPicking] = useState(false)
  const [again, setAgain] = useState(0)
  const body = useRef<HTMLTableSectionElement>(null)
  const path = `/schedules/${s.id}`, changes = new Map(s.changes.map((c) => [c.row_id, c]))

  const save = async (r: ScheduleRow, key: Key, text: string): Promise<void> => {
    const patch = patchOf(key, text)
    if (!patch) { toast("Quantity is a whole number", { bad: true }); setAgain(again + 1); return }
    patchData<Schedule>(path, (d) => ({ ...d, rows: d.rows.map((x) => (x.id === r.id ? { ...x, ...patch } as ScheduleRow : x)) }))
    await attempt(() => api.patch(`/schedule-rows/${r.id}`, patch))
    await refresh()
  }
  const add = async (row: ScheduleRowIn): Promise<void> => {
    if (!await attempt(() => api.post(`${path}/rows`, row))) return
    await refresh()
    if (!row.item_id) body.current?.querySelector<HTMLInputElement>("tr:last-child td[data-key=location] input")?.focus()
  }
  const remove = async (r: ScheduleRow): Promise<void> => {
    patchData<Schedule>(path, (d) => ({ ...d, rows: d.rows.filter((x) => x.id !== r.id) }))
    const { id: _id, image: _image, item_id, ...rest } = r
    if (await attempt(() => api.delete(`/schedule-rows/${r.id}`))) toast(`Took out ${r.tag}`, { undo: () => void add({ ...rest, ...(item_id && { item_id }) }) })
    await refresh()
  }
  const used = new Set(s.rows.map((r) => r.item_id))
  return <section class="grid-card card">
    <div class="grid-scroll"><table class="grid-table" onKeyDown={onKeys}>
      <thead><tr>{COLUMNS.map(([k, l]) => <th key={k} data-key={k}>{l}</th>)}<th><span class="sr">Remove</span></th></tr></thead>
      <tbody ref={body}>{s.rows.map((r) => { const c = changes.get(r.id); return <tr key={r.id} class={cx(c && "changed")}>
        {COLUMNS.map(([k]) => <td key={k} data-key={k}><EditText key={again} class="bare" aria-label={`${COLUMNS.find((x) => x[0] === k)![1]}, ${r.tag}`} value={String(r[k])} onSave={(v) => void save(r, k, v)} />{k === "name" && c && <span class="grid-change">{c.what}</span>}</td>)}
        <td class="grid-x"><Button look="ghost" size="sm" icon tabIndex={-1} aria-label={`Take out ${r.tag}`} onClick={() => void remove(r)}><X /></Button></td>
      </tr> })}</tbody>
    </table></div>
    <footer class="grid-add"><AddLine add={add} /><Button onClick={() => setPicking(true)} disabled={!hub || hub.items.length === 0}><Layers2 />Add from the rooms</Button></footer>
    {picking && hub && <PickItems hub={hub} title="Which pieces?" prices={false} items={hub.items.filter((i) => !used.has(i.id))} start={[]} done={(ids) => (ids.length ? `Add ${ids.length}` : "Add")} onClose={() => setPicking(false)} onDone={async (ids) => { for (const item_id of ids) await api.post(`${path}/rows`, { item_id }); await refresh(); setPicking(false) }} />}
  </section>
}

/** Type a name and press Enter. The tag fills itself in. */
function AddLine({ add }: { add: (r: ScheduleRowIn) => Promise<void> }) {
  const [name, setName] = useState("")
  const save = (): void => { if (name.trim()) { void add({ name: name.trim() }); setName("") } }
  return <div class="grid-new"><Plus /><input class="input bare" value={name} placeholder="Add a line" aria-label="Add a line" onInput={(e) => setName(e.currentTarget.value)} onBlur={save} onKeyDown={(e) => { if (e.key === "Enter") save() }} /></div>
}
