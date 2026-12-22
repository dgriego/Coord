// The studio's contract, with a box over every blank and a word on what fills it.
import { ArrowLeft, Sparkles, Trash2 } from "lucide-preact"
import { useRef, useState } from "preact/hooks"
import { api, fileUrl } from "../../../api/client.ts"
import { refresh } from "../../../api/data.ts"
import type { ContractField, ContractTemplate } from "../../../api/types.ts"
import type { PDFDocumentProxy } from "../../../outside/pdf.ts"
import { PdfPages } from "../../../outside/PdfPages.tsx"
import { go } from "../../../router.tsx"
import { attempt, Button, confirm, cx, EditText, plural, toast } from "../../../ui/index.tsx"
import { type Blank, covered, readBlanks } from "./blanks.ts"
import { FillPanel, saysWhat } from "./FillPanel.tsx"
import { drag, draw } from "./useBoxes.ts"

const at = (b: Pick<ContractField, "x" | "y" | "w" | "h">) => ({ left: `${b.x * 100}%`, top: `${b.y * 100}%`, width: `${b.w * 100}%`, height: `${b.h * 100}%` })
const NEW = { kind: "text", fills: "", label: "" } as const

export function Editor({ t }: { t: ContractTemplate }) {
  const [fields, setFields] = useState(t.fields)
  const [picked, setPicked] = useState<string | null>(null)
  const [blanks, setBlanks] = useState<Blank[]>([])
  const [drawing, setDrawing] = useState<{ page: number; x: number; y: number; w: number; h: number } | null>(null)
  const now = useRef(fields)
  const show = (next: ContractField[]): void => { now.current = next; setFields(next) }
  const save = async (next = now.current): Promise<void> => { show(next); await attempt(() => api.patch(`/contracts/${t.id}`, { fields: next.map((f) => ({ ...f, label: f.label || "Fill in" })) })) }
  const change = (id: string, p: Partial<ContractField>): ContractField[] => now.current.map((f) => (f.id === id ? { ...f, ...p } : f))
  const place = (b: Blank): void => { const id = crypto.randomUUID(); void save([...now.current, { ...b, id }]); setPicked(id) }
  const remove = (id: string): void => { const before = now.current; void save(before.filter((f) => f.id !== id)); setPicked(null); toast("Box removed", { undo: () => void save(before) }) }
  const leave = async (): Promise<void> => { await refresh(); go("/settings/contracts") }
  const removeAll = async (): Promise<void> => {
    if (!await confirm(`Delete ${t.name}?`, "Contracts already sent or signed keep their own copy.", "Delete contract")) return
    if (await attempt(() => api.delete(`/contracts/${t.id}`))) await leave()
  }
  const offered = blanks.filter((b) => !covered(b, fields)), field = fields.find((f) => f.id === picked)
  const signs = fields.some((f) => f.kind === "signature")

  const onPage = (page: number) => <div class="boxes" onPointerDown={(e) => {
    if (e.button !== 0 || e.target !== e.currentTarget) return
    setPicked(null)
    if (e.pointerType !== "touch") draw(e, e.currentTarget, (b) => setDrawing(b && { ...b, page }), (b) => place({ ...b, page, ...NEW }))
  }}>
    {offered.filter((b) => b.page === page).map((b) => <button key={`${b.x}${b.y}`} type="button" class="box offer" style={at(b)} aria-label={`Mark this blank: ${b.label}`} onClick={() => place(b)} />)}
    {fields.filter((f) => f.page === page).map((f) => <div key={f.id} role="button" tabIndex={0} class={cx("box", f.kind !== "text" && "theirs", f.id === picked && "picked")} style={at(f)} aria-label={saysWhat(f)}
      onFocus={() => setPicked(f.id)} onKeyDown={(e) => { if (e.key === "Delete" || e.key === "Backspace") { e.preventDefault(); remove(f.id) } }}
      onPointerDown={(e) => { if (e.button === 0) drag(e, e.currentTarget.parentElement!, f, (e.target as Element).classList.contains("grip"), (b) => show(change(f.id, b)), (moved) => { if (moved) void save() }) }}><span>{saysWhat(f)}</span><i class="grip" /></div>)}
    {drawing?.page === page && <div class="box drawing" style={at(drawing)} />}
  </div>

  return <div class="editor">
    <header><Button look="ghost" icon aria-label="All contracts" onClick={() => void leave()}><ArrowLeft /></Button><EditText class="quiet editor-name" aria-label="Contract name" value={t.name} onSave={(name) => { if (name) void attempt(() => api.patch(`/contracts/${t.id}`, { name })).then(refresh) }} /><Button look="ghost" icon aria-label="Delete contract" onClick={() => void removeAll()}><Trash2 /></Button><Button look="primary" onClick={() => void leave()}>Done</Button></header>
    <div class="editor-grid">
      <PdfPages url={fileUrl(t.file)} label={t.name} over={onPage} onReady={(d: PDFDocumentProxy) => void readBlanks(d).then(setBlanks)} />
      <aside>
        {offered.length > 0 && <section class="card pad found"><Sparkles /><div><b>Found {plural(offered.length, "blank")}</b><p class="muted small">Coord read the page and guessed what goes in each.</p></div><Button look="primary" onClick={() => { void save([...now.current, ...offered.map((b) => ({ ...b, id: crypto.randomUUID() }))]) }}>Mark {offered.length === 1 ? "it" : "them all"}</Button></section>}
        {field ? <FillPanel key={field.id} f={field} set={(p) => void save(change(field.id, p))} remove={() => remove(field.id)} />
          : <section class="card pad editor-help"><h3>{fields.length ? "Pick a box to change it" : "Drag over a blank to mark it"}</h3><p class="muted small">{fields.length ? "Or drag on the page to add another." : "Then say what goes there."}</p>
            {fields.length > 0 && !signs && <p class="needs-sign">There's nowhere for the client to sign yet.</p>}</section>}
      </aside>
    </div>
  </div>
}
