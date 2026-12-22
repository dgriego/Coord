import { Plus, X } from "lucide-preact"
import { useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import type { Activity, Hub, Note } from "../../api/types.ts"
import { personById } from "../../me.ts"
import { goTo } from "../../router.tsx"
import { ago, Avatar, Button, toast } from "../../ui/index.tsx"
import { QuickAdd } from "../tasks/QuickAdd.tsx"
import { TaskRow } from "../tasks/TaskRow.tsx"
import { patchHub, save } from "./save.ts"

export function Rail({ hub }: { hub: Hub }) {
  const id = hub.project.id
  return <aside class="rail">
    <section aria-label="To do"><h2>To do</h2><QuickAdd about={{ project_id: id }} placeholder="Add a to-do" /><div class="rail-tasks">{hub.tasks.map((t) => <TaskRow key={t.id} task={t} />)}</div></section>
    <Notes project={id} notes={hub.notes} />
    {hub.activity.length > 0 && <Happened rows={hub.activity} />}
  </aside>
}

function Notes({ project, notes }: { project: string; notes: Note[] }) {
  const [text, setText] = useState<string | null>(null)
  const post = (t: string): Promise<boolean> => save(() => api.post(`/projects/${project}/notes`, { text: t }))
  const pin = (): void => { if (text?.trim()) void post(text.trim()); setText(null) }
  const unpin = async (n: Note): Promise<void> => {
    patchHub(project, (h) => ({ ...h, notes: h.notes.filter((x) => x.id !== n.id) }))
    if (await save(() => api.delete(`/notes/${n.id}`))) toast("Note taken down", { undo: () => void post(n.text) })
  }
  return <section aria-label="Notes">
    <div class="rail-head"><h2>Worth remembering</h2><Button look="ghost" size="sm" icon aria-label="Pin a note" onClick={() => setText("")}><Plus /></Button></div>
    {text !== null && <textarea class="note writing" ref={(el) => el?.focus()} value={text} placeholder="The dog escapes. Keep the side gate shut." aria-label="New note" maxLength={5000} onInput={(e) => setText(e.currentTarget.value)} onBlur={pin} onKeyDown={(e) => { if (e.key === "Enter" && !e.shiftKey) { e.preventDefault(); pin() } if (e.key === "Escape") setText(null) }} />}
    {notes.length === 0 && text === null && <button type="button" class="note empty-note" onClick={() => setText("")}>Gate codes, allergies, the dog's name. Pin it here for everyone.</button>}
    {notes.map((n) => <div key={n.id} class="note"><p>{n.text}</p><span class="xs">{personById(n.by)?.name.split(" ")[0]}, {ago(n.at)}</span><button type="button" class="unpin" aria-label="Take this note down" onClick={() => void unpin(n)}><X /></button></div>)}
  </section>
}

const FIRST = 5
function Happened({ rows }: { rows: Activity[] }) {
  const [all, setAll] = useState(false)
  return <section aria-label="Lately"><h2>Lately</h2>
    <ul class="lately">{(all ? rows : rows.slice(0, FIRST)).map((a) => {
      const words = <span><b>{a.who}</b> {a.text}<span class="faint"> {ago(a.at)}</span></span>
      return <li key={`${a.at}${a.text}`}>{a.person ? <Avatar person={personById(a.person)} /> : <span class="avatar outsider">{a.who.replace(/^The /, "").slice(0, 1)}</span>}{a.target ? <button type="button" onClick={() => goTo(a.target!)}>{words}</button> : words}</li>
    })}</ul>
    {rows.length > FIRST && <Button look="ghost" size="sm" onClick={() => setAll(!all)}>{all ? "Show less" : "Show more"}</Button>}
  </section>
}
