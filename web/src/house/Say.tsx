// The one line. Type anything a designer would say out loud, see what Coord heard, press Enter.
import { useEffect, useRef, useState } from "preact/hooks"
import { api } from "../api/client.ts"
import { refresh, useData } from "../api/data.ts"
import type { Hub, Id, JumpHit, PoDetail, ProjectCard, Vendor } from "../api/types.ts"
import { formatDuration } from "../money/index.ts"
import { signedIn, team } from "../me.ts"
import { go } from "../router.tsx"
import { addFromLink, addNamed, isLink } from "../screens/project/add.ts"
import { parseTask } from "../screens/tasks/parse.ts"
import { attempt, cx, money, plural, relativeDay, toast } from "../ui/index.tsx"
import { readList, readTime, roomNamed } from "./say.ts"
import type { Item } from "../api/types.ts"

interface Heard { key: string; does: string; about: string; run: () => Promise<unknown> | void }

export async function openTarget(target: string): Promise<void> {
  const [kind, id] = target.split(":") as [string, string]
  if (kind === "project") return go(`/h/${id}`)
  if (kind === "item") { const i = await api.get<Item>(`/items/${id}`); return go(`/h/${i.project_id}/${i.room_id}/${i.id}`) }
  if (kind === "po") {
    const d = await api.get<PoDetail>(`/pos/${id}`), item = d.item_ids[0] && await api.get<Item>(`/items/${d.item_ids[0]}`)
    return go(item ? `/h/${item.project_id}/${item.room_id}/${item.id}` : `/h/${d.po.project_id}`)
  }
  go(`/studio?vendor=${id}`)
}

export function Say({ hub, room }: { hub?: Hub | undefined; room?: Id | undefined }) {
  const [text, setText] = useState(""), [open, setOpen] = useState(false), [at, setAt] = useState(0)
  const box = useRef<HTMLTextAreaElement>(null)
  const { data: projects = [] } = useData<ProjectCard[]>("/projects"), { data: vendors = [] } = useData<Vendor[]>("/vendors")
  const q = text.trim(), short = q.length > 1 && !q.includes("\n") && !isLink(q)
  const { data: hits = [] } = useData<JumpHit[]>(short ? `/jump?q=${encodeURIComponent(q)}` : null)
  useEffect(() => {
    const key = (e: KeyboardEvent): void => {
      const typing = (e.target as Element).closest?.("input, textarea, select, dialog")
      if (((e.metaKey || e.ctrlKey) && e.key === "k") || (e.key === "/" && !typing)) { e.preventDefault(); box.current?.focus() }
    }
    addEventListener("keydown", key)
    return () => removeEventListener("keydown", key)
  }, [])

  const heard = q ? hear({ q, hub, room, projects, vendors, hits }) : []
  const pick = async (h: Heard | undefined): Promise<void> => {
    if (!h) return
    setText(""); setAt(0)
    await attempt(async () => { await h.run() })
    await refresh()
  }
  const roomName = hub?.rooms.find((r) => r.id === room)?.name
  const hint = roomName ? `Add to the ${roomName.toLowerCase()}: a name, a link, or a whole pasted list` : hub ? "Add a piece, log time, note a task, or ask where something is" : "Find anything, log time, or note a task"
  return <div class={cx("say", open && q && "open")} onFocusOut={(e) => { if (!e.currentTarget.contains(e.relatedTarget as Node)) setOpen(false) }}>
    <label class="say-line"><span class="sr">Say it</span>
      <textarea ref={box} rows={1} value={text} placeholder={hint} aria-controls="heard" aria-autocomplete="list" {...(heard[at] ? { "aria-activedescendant": `heard-${at}` } : {})}
        onFocus={() => setOpen(true)} onInput={(e) => { setText(e.currentTarget.value); setAt(0); setOpen(true) }}
        onKeyDown={(e) => {
          if (e.key === "Enter" && !e.shiftKey) { e.preventDefault(); void pick(heard[at]) }
          else if (e.key === "ArrowDown" || e.key === "ArrowUp") { e.preventDefault(); setAt((n) => Math.max(0, Math.min(heard.length - 1, n + (e.key === "ArrowDown" ? 1 : -1)))) }
          else if (e.key === "Escape") { e.stopPropagation(); if (text) setText(""); else box.current?.blur() }
        }} />
      <kbd>/</kbd></label>
    {open && q && <ul id="heard" role="listbox" aria-label="What Coord heard">{heard.map((h, i) => <li key={h.key} id={`heard-${i}`} role="option" aria-selected={i === at} onMouseDown={(e) => e.preventDefault()} onMouseEnter={() => setAt(i)} onClick={() => void pick(h)}><b>{h.does}</b><span>{h.about}</span>{i === at && <kbd>Enter</kbd>}</li>)}</ul>}
  </div>
}

interface Ears { q: string; hub: Hub | undefined; room: Id | undefined; projects: ProjectCard[]; vendors: Vendor[]; hits: JumpHit[] }
function hear({ q, hub, room, projects, vendors, hits }: Ears): Heard[] {
  const { today, person } = signedIn.value, out: Heard[] = []
  const rooms = hub ? hub.rooms.filter((r) => (room ? r.id === room : true)) : []
  const said = hub && roomNamed(hub, q), into = said ? hub.rooms.filter((r) => r.id === said) : rooms
  if (hub && isLink(q)) return rooms.map((r) => ({ key: r.id, does: `Put it in the ${r.name}`, about: "Coord reads the page for its name, picture and price", run: () => addFromLink(hub.project.id, r.id, q) }))
  const lines = q.includes("\n") ? readList(q, vendors) : []
  if (hub && lines.length > 1) {
    const cost = lines.reduce((n, l) => n + (l.cost ?? 0) * l.qty, 0)
    return rooms.map((r) => ({
      key: r.id, does: `Put ${plural(lines.length, "piece")} in the ${r.name}`, about: `${lines.slice(0, 3).map((l) => l.name).join(", ")}${lines.length > 3 ? "…" : ""}${cost && person.sees_costs ? `. They cost you ${money(cost)}` : ""}`,
      run: async () => {
        // One at a time, so they stay in the order of the list.
        for (const l of lines) await api.post(`/projects/${hub.project.id}/items`, { room_id: r.id, name: l.name, qty: l.qty, components: l.cost !== null || l.vendor ? [{ name: l.name, qty: l.qty * 1000, unit: "ea", com: false, ship_to: "", ...(l.vendor && { vendor_id: l.vendor }), ...(l.cost !== null && person.sees_costs && { unit_cost: l.cost }) }] : [] })
        toast(`${plural(lines.length, "piece")} in the ${r.name}`)
      },
    }))
  }
  const time = readTime(q, projects, hub?.project.id ?? null)
  if (time?.project) {
    const p = time.project
    out.push({ key: "time", does: `Log ${formatDuration(time.time)} on ${p.name}`, about: time.task || "Design time", run: async () => { await api.post(`/projects/${p.id}/time`, { task: time.task || "Design time", day: today, time: time.time, billable: true }); toast(`${formatDuration(time.time)} on ${p.name}`) } })
  }
  const found = hits.slice(0, 5).map((h): Heard => ({ key: h.target, does: h.label, about: h.detail, run: () => openTarget(h.target) }))
  const strong = found.filter((h) => h.does.toLowerCase().startsWith(q.toLowerCase()))
  const t = parseTask(q, today, team.value)
  const task: Heard = { key: "task", does: `To do: ${t.name}`, about: [hub ? hub.project.name : "For the studio", t.due && relativeDay(t.due, today), t.assignee?.name].filter(Boolean).join(", "), run: async () => {
    await api.post("/tasks", { name: t.name, priority: t.priority, ...(hub && { project_id: hub.project.id }), ...(t.due && { due: t.due }), ...(t.assignee && { assignee: t.assignee.id }) }); toast("Noted") } }
  const place = hub ? into.map((r): Heard => { const name = said ? q.replace(new RegExp(`\\s*(?:in|for|to)?\\s*(?:the\\s)?${r.name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}\\s*`, "i"), " ").trim() || q : q; return { key: r.id, does: `Put “${name}” in the ${r.name}`, about: "A new idea", run: () => addNamed(hub.project.id, r.id, name) } }) : []
  // In a room you're usually adding. Anywhere else you're usually looking. A date means a task.
  if (t.due) return [...out, task, ...found, ...place]
  return room || said ? [...out, ...place, ...found, task] : [...out, ...strong, ...found.filter((h) => !strong.includes(h)), ...place, task]
}
