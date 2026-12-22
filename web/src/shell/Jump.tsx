// ⌘K. Type a few letters of anything and press Enter.
import { Box, FileText, Inbox, ListTodo, Moon, Package, Plus, Ruler, Settings, Square, Store, Sun } from "lucide-preact"
import type { ComponentChildren } from "preact"
import { useEffect, useLayoutEffect, useRef, useState } from "preact/hooks"
import { api } from "../api/client.ts"
import { refresh, useData } from "../api/data.ts"
import type { JumpHit, Task } from "../api/types.ts"
import { me } from "../me.ts"
import { go, goTo } from "../router.tsx"
import { attempt, cx, Dot, toast } from "../ui/index.tsx"
import { jumpOpen, setTheme, stopTimer, theme } from "./state.ts"

interface Choice { key: string; label: string; detail?: string; icon: ComponentChildren; run: () => void }

const ICONS: Record<string, ComponentChildren> = { item: <Box />, po: <Package />, proposal: <FileText />, schedule: <Ruler />, vendor: <Store /> }
const fromHit = (h: JumpHit): Choice => ({ key: h.target, label: h.label, detail: h.detail, icon: h.color ? <Dot color={h.color} /> : ICONS[h.target.split(":")[0]!], run: () => goTo(h.target) })

function actions(q: string): Choice[] {
  const timer = me.value?.timer, dark = theme.value === "dark"
  const all: Choice[] = [
    ...(timer ? [{ key: "stop", label: "Stop the timer", icon: <Square />, run: () => void stopTimer(timer.task) }] : []),
    { key: "new", label: "New project", icon: <Plus />, run: () => go("/new") },
    { key: "daybook", label: "Daybook", icon: <Inbox />, run: () => go("/") },
    { key: "tasks", label: "Studio tasks", icon: <ListTodo />, run: () => go("/tasks") },
    { key: "orders", label: "Orders", icon: <Package />, run: () => go("/orders") },
    { key: "settings", label: "Settings", icon: <Settings />, run: () => go("/settings") },
    { key: "theme", label: dark ? "Light mode" : "Dark mode", icon: dark ? <Sun /> : <Moon />, run: () => setTheme(dark ? "light" : "dark") },
  ]
  if (!q) return all.slice(0, timer ? 3 : 2)
  return [...all.filter((a) => a.label.toLowerCase().includes(q.toLowerCase())), { key: "add", label: `Add “${q}” to studio tasks`, icon: <Plus />, run: () => void addTask(q) }]
}
async function addTask(name: string): Promise<void> {
  if (await attempt(() => api.post<Task>("/tasks", { name }))) toast("Added to studio tasks")
  await refresh()
}

/** Waits for a pause in typing, and keeps showing the last results until new ones arrive. */
function useHits(q: string): { hits: JumpHit[]; none: boolean } {
  const [asked, ask] = useState("")
  const last = useRef<JumpHit[]>([])
  useEffect(() => { const id = setTimeout(() => ask(q), 80); return () => clearTimeout(id) }, [q])
  const { data } = useData<JumpHit[]>(`/jump?q=${encodeURIComponent(asked)}`)
  if (data) last.current = data
  return { hits: last.current, none: q !== "" && asked === q && data?.length === 0 }
}

export function Jump() {
  const box = useRef<HTMLDialogElement>(null)
  const [text, setText] = useState(""), [at, setAt] = useState(0)
  const q = text.trim(), { hits: found, none } = useHits(q), hits = found.map(fromHit), more = actions(q), all = [...hits, ...more]
  const close = (): void => { jumpOpen.value = false }
  useLayoutEffect(() => { box.current?.showModal(); return () => box.current?.close() }, [])
  useEffect(() => { document.getElementById(`jump-${at}`)?.scrollIntoView({ block: "nearest" }) }, [at])
  const choose = (c: Choice | undefined): void => { if (c) { close(); c.run() } }
  const onKeyDown = (e: KeyboardEvent): void => {
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.key]
    if (step) { e.preventDefault(); setAt((at + step + all.length) % all.length) }
    if (e.key === "Enter") { e.preventDefault(); choose(all[at]) }
  }
  const row = (c: Choice, i: number) => <div key={c.key} id={`jump-${i}`} role="option" aria-selected={i === at} class={cx("jump-row", i === at && "on")} onMouseMove={() => setAt(i)} onClick={() => choose(c)}>
    <span class="jump-icon">{c.icon}</span><span class="truncate">{c.label}</span>{c.detail && <span class="small muted truncate jump-detail">{c.detail}</span>}
  </div>
  return <dialog ref={box} class="palette" aria-label="Jump to anything" onCancel={(e) => { e.preventDefault(); close() }} onClick={(e) => { if (e.target === box.current) close() }}>
    <input class="jump-input" role="combobox" aria-expanded="true" aria-controls="jump-list" aria-activedescendant={`jump-${at}`} aria-label="Jump to anything" autofocus value={text} placeholder="A project, a sofa, a vendor, a PO" onInput={(e) => { setText(e.currentTarget.value); setAt(0) }} onKeyDown={onKeyDown} />
    <div id="jump-list" role="listbox" class="jump-list">
      {hits.map(row)}
      {hits.length > 0 && <hr aria-hidden />}
      {none && <p class="jump-none" role="presentation">Nothing called “{q}” yet.</p>}
      {more.map((c, i) => row(c, i + hits.length))}
    </div>
  </dialog>
}
