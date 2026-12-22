import { Plus, Trash2, X } from "lucide-preact"
import { useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { patchData, refresh, useData } from "../../api/data.ts"
import type { ItemType } from "../../api/types.ts"
import { attempt, Button, confirm, cx, EditText, Empty, Ghost, plural } from "../../ui/index.tsx"

/** Somewhere to start. Each comes with the details vendors usually ask for. */
const STARTERS: Record<string, string[]> = { "Upholstery": ["Size", "Fabric", "Fill", "Leg finish"], "Lighting": ["Finish", "Bulb", "Hang height"], "Case goods": ["Size", "Wood", "Finish"], "Rug": ["Size", "Material", "Pad"], "Window covering": ["Width", "Drop", "Fabric", "Lining", "Mount"] }

function Adder({ label, onAdd, open = false }: { label: string; onAdd: (name: string) => void; open?: boolean }) {
  const [on, setOn] = useState(open)
  const [text, setText] = useState("")
  const save = (): void => { if (text.trim()) onAdd(text.trim()); setText("") }
  if (!on) return <Button look="ghost" size="sm" onClick={() => setOn(true)}><Plus />{label}</Button>
  return <input class="input sm adder" autofocus={!open} value={text} placeholder={label} aria-label={label} maxLength={60} onInput={(e) => setText(e.currentTarget.value)} onBlur={() => { save(); if (!open) setOn(false) }} onKeyDown={(e) => { if (e.key === "Enter") save(); if (e.key === "Escape") { e.stopPropagation(); setText(""); setOn(open) } }} />
}

export function Types() {
  const { data } = useData<ItemType[]>("/types")
  const [picked, setPicked] = useState<string | null>(null)
  if (!data) return <Ghost height={320} />
  const save = async (run: () => Promise<unknown>): Promise<void> => { await attempt(run); await refresh() }
  const add = async (name: string, parent?: string, fields: string[] = []): Promise<void> => {
    const next = await attempt(async () => { const all = await api.post<ItemType[]>("/types", { name, fields, ...(parent && { parent_id: parent }) }); setPicked(all.find((t) => t.name === name && t.parent_id === (parent ?? null))?.id ?? null) })
    if (next) await refresh()
  }
  const tops = data.filter((t) => t.parent_id === null), t = data.find((x) => x.id === picked) ?? tops[0], above = data.find((x) => x.id === t?.parent_id)
  const change = (x: ItemType, p: Partial<Pick<ItemType, "name" | "fields">>): void => {
    patchData<ItemType[]>("/types", (l) => l.map((y) => (y.id === x.id ? { ...y, ...p } : y)))
    void save(() => api.patch(`/types/${x.id}`, { name: x.name, fields: x.fields, ...(x.parent_id && { parent_id: x.parent_id }), ...p }))
  }
  const remove = async (x: ItemType): Promise<void> => {
    const below = data.filter((y) => y.parent_id === x.id).length
    if (!await confirm(`Delete ${x.name}?`, `${below ? `Its ${plural(below, "subtype")} go too. ` : ""}${x.used ? `${plural(x.used, "piece")} ${x.used === 1 ? "uses" : "use"} it. They stay, without its details.` : "Nothing uses it."}`, "Delete type")) return
    setPicked(null)
    await save(() => api.delete(`/types/${x.id}`))
  }
  // On a phone what it asks for sits under the list, so bring it up.
  const show = (id: string): void => { setPicked(id); requestAnimationFrame(() => document.querySelector(".types > section")?.scrollIntoView({ block: "nearest", behavior: "smooth" })) }
  const node = (x: ItemType) => <button key={x.id} type="button" class={cx(x.parent_id && "sub")} aria-current={x.id === t?.id} onClick={() => show(x.id)}>{x.name}{x.used > 0 && <span class="num">{x.used}</span>}</button>
  return <>
    <header class="set-head"><h2>Item types</h2><p>What you write down for each kind of piece, so a sofa asks about fabric and a lamp asks about bulbs.</p></header>
    {t ? <div class="types">
      <nav aria-label="Types">{tops.map((x) => <div key={x.id}>{node(x)}{data.filter((y) => y.parent_id === x.id).map(node)}</div>)}<Adder label="New type" onAdd={(n) => void add(n)} /></nav>
      <section class="card pad" key={t.id}>
        <div class="row"><EditText class="quiet type-name" aria-label="Type name" value={t.name} onSave={(name) => { if (name) change(t, { name }) }} /><Button look="ghost" icon aria-label={`Delete ${t.name}`} onClick={() => void remove(t)}><Trash2 /></Button></div>
        <h3>It asks for</h3>
        <div class="row wrap">{above?.fields.map((f) => <span key={f} class="field-chip from">{f}</span>)}{t.fields.map((f) => <span key={f} class="field-chip">{f}<button type="button" aria-label={`Remove ${f}`} onClick={() => change(t, { fields: t.fields.filter((x) => x !== f) })}><X /></button></span>)}
          <Adder open label="Add a detail" onAdd={(f) => { if (!t.fields.includes(f) && !above?.fields.includes(f)) change(t, { fields: [...t.fields, f] }) }} /></div>
        {above && above.fields.length > 0 && <p class="muted small">The grey ones come from {above.name}.</p>}
        {!above && <div class="type-more"><Adder label={`Add a kind of ${t.name.toLowerCase()}`} onAdd={(n) => void add(n, t.id)} /></div>}
      </section>
    </div> : <Empty title="What do you buy most?"><p>Tap one to start. You can change what it asks for.</p><div class="row wrap">{Object.entries(STARTERS).map(([name, fields]) => <Button key={name} onClick={() => void add(name, undefined, fields)}><Plus />{name}</Button>)}<Adder label="Something else" onAdd={(n) => void add(n)} /></div></Empty>}
  </>
}
