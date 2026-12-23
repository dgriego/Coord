import { ImagePlus, Layers2, Plus, X } from "lucide-preact"
import type { TargetedKeyboardEvent } from "preact"
import { useRef, useState } from "preact/hooks"
import { api, fileUrl } from "../../api/client.ts"
import { patchData, refresh } from "../../api/data.ts"
import type { Hub, Schedule, ScheduleRow, ScheduleRowIn } from "../../api/types.ts"
import { attempt, Button, cx, EditText, FileDrop, plural, toast } from "../../ui/index.tsx"
import { PickItems } from "../proposals/PickItems.tsx"
import { cell, kindName, patchOf } from "./kinds.ts"

/** Enter and the arrows move between rows, the way a spreadsheet does. */
function onKeys(e: TargetedKeyboardEvent<HTMLElement>): void {
  const td = (e.target as HTMLElement).closest<HTMLElement>("td"), row = td?.parentElement
  if (!td || !row || !["Enter", "ArrowDown", "ArrowUp"].includes(e.key)) return
  const to = (e.key === "ArrowUp" || (e.key === "Enter" && e.shiftKey) ? row.previousElementSibling : row.nextElementSibling) as HTMLElement | null
  const input = to?.querySelector<HTMLTextAreaElement>(`td[data-key="${td.dataset.key}"] textarea`)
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

  const save = async (r: ScheduleRow, key: string, text: string): Promise<void> => {
    const patch = patchOf(key, text)
    if (!patch) { toast("Quantity is a whole number", { bad: true }); setAgain(again + 1); return }
    patchData<Schedule>(path, (d) => ({ ...d, rows: d.rows.map((x) => (x.id === r.id ? { ...x, ...patch, details: { ...x.details, ...patch.details } } as ScheduleRow : x)) }))
    // What was refused comes back the way it was.
    if (!await attempt(() => api.patch(`/schedule-rows/${r.id}`, patch))) setAgain((n) => n + 1)
    await refresh()
  }
  const add = async (row: ScheduleRowIn): Promise<void> => {
    if (!await attempt(() => api.post(`${path}/rows`, row))) return
    await refresh()
    if (!row.item_id) body.current?.querySelector<HTMLTextAreaElement>("tr:last-child td[data-key=location] textarea")?.focus()
  }
  const remove = async (r: ScheduleRow): Promise<void> => {
    patchData<Schedule>(path, (d) => ({ ...d, rows: d.rows.filter((x) => x.id !== r.id) }))
    const { id: _id, image, item_id, ...rest } = r
    if (await attempt(() => api.delete(`/schedule-rows/${r.id}`))) toast(`Took out ${r.tag}`, { undo: () => void add({ ...rest, ...(item_id ? { item_id } : image && { image }) }) })
    await refresh()
  }
  const photo = async (r: ScheduleRow, f: File): Promise<void> => { const { id } = await api.upload(f); await api.patch(`/schedule-rows/${r.id}`, { image: id }); await refresh() }
  const used = new Set(s.rows.map((r) => r.item_id)), fits = (hub?.items ?? []).filter((i) => s.kind === "other" || i.schedule === s.kind), left = fits.filter((i) => !used.has(i.id))
  const word = s.kind === "other" ? "" : `${kindName(s.kind)} `
  return <section class="grid-card card">
    <div class="grid-scroll"><table class="grid-table" style={{ minWidth: `${s.columns.length * 76 + 140}px` }} onKeyDown={onKeys}>
      <thead><tr><th data-key="photo">Photo</th>{s.columns.map((c) => <th key={c.key} data-key={c.key}>{c.label}</th>)}<th><span class="sr">Remove</span></th></tr></thead>
      <tbody ref={body}>{s.rows.map((r) => { const c = changes.get(r.id); return <tr key={r.id} class={cx(c && "changed")}>
        <td data-key="photo"><FileDrop accept="image/*" onFile={(f) => photo(r, f)}>{r.image ? <img src={fileUrl(r.image)} alt="" loading="lazy" /> : <ImagePlus aria-hidden />}<span class="sr">{r.image ? "Change the photo" : "Add a photo"}, {r.tag}</span></FileDrop></td>
        {s.columns.map(({ key: k, label }) => <td key={k} data-key={k}><EditText wraps key={again} aria-label={`${label}, ${r.tag}`} value={cell(r, k)} onSave={(v) => void save(r, k, v)} />{k === "name" && c && <span class="grid-change">{c.what}</span>}</td>)}
        <td class="grid-x"><Button look="ghost" size="sm" icon tabIndex={-1} aria-label={`Take out ${r.tag}`} onClick={() => void remove(r)}><X /></Button></td>
      </tr> })}</tbody>
    </table></div>
    <footer class="grid-add"><AddLine add={add} /><Button look={s.rows.length === 0 && left.length > 0 ? "primary" : "plain"} onClick={() => setPicking(true)} disabled={!hub}><Layers2 />{left.length > 0 ? `Add ${word}from the rooms, ${plural(left.length, "piece")}` : "Add from the rooms"}</Button></footer>
    {picking && hub && <PickItems hub={hub} title={`Which pieces go on ${s.name}?`} prices={false} items={left} start={left.map((i) => i.id)} empty={fits.length > 0 ? "Every one is already here." : word ? `Nothing in the rooms is marked as ${word.trim()} yet.` : "There are no pieces in the rooms yet."}
      note={word && `Only ${word.trim()} can go on this schedule. Is one missing? Open the piece and set its schedule.`} done={(ids) => (ids.length ? `Add ${ids.length}` : "Add")} onClose={() => setPicking(false)} onDone={async (ids) => { for (const item_id of ids) await api.post(`${path}/rows`, { item_id }); await refresh(); setPicking(false) }} />}
  </section>
}

/** Type a name and press Enter. The tag fills itself in. */
function AddLine({ add }: { add: (r: ScheduleRowIn) => Promise<void> }) {
  const [name, setName] = useState("")
  const save = (): void => { if (name.trim()) { void add({ name: name.trim() }); setName("") } }
  return <div class="grid-new"><Plus /><input class="input quiet" value={name} placeholder="Add a line" aria-label="Add a line" onInput={(e) => setName(e.currentTarget.value)} onBlur={save} onKeyDown={(e) => { if (e.key === "Enter") save() }} /></div>
}
