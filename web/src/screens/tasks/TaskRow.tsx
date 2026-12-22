import { Ellipsis, Flag, Trash2 } from "lucide-preact"
import { useState } from "preact/hooks"
import type { Task } from "../../api/types.ts"
import { personById, signedIn, team } from "../../me.ts"
import { goTo } from "../../router.tsx"
import { Avatar, CheckMark, cx, Popover, relativeDay, Segmented, Select } from "../../ui/index.tsx"
import { editTask, finishTask, removeTask } from "./save.ts"

export function TaskRow({ task: t, hideLink }: { task: Task; hideLink?: boolean }) {
  const { today } = signedIn.value
  const late = t.due !== null && !t.done && t.due < today, soon = t.due === today
  return <div class={cx("task", t.done !== null && "done")}>
    <CheckMark on={t.done !== null} onToggle={() => void finishTask(t, t.done === null)} aria-label={`${t.name}, done`} />
    <div class="grow">
      <Name task={t} />
      <div class="task-meta">
        {t.due && <span class={cx(late && "late", soon && "soon")}>{late ? `Was due ${relativeDay(t.due, today).toLowerCase()}` : relativeDay(t.due, today)}</span>}
        {t.priority === "high" && <span class="late row gap-4"><Flag />Important</span>}
        {t.link_label && !hideLink && <button type="button" class="task-link truncate" onClick={() => goTo(`${t.link_kind}:${t.link_id}`)}>{t.link_label}</button>}
      </div>
    </div>
    <Popover class="task-more" label={`Change ${t.name}`} trigger={t.assignee ? <Avatar person={personById(t.assignee)} /> : <Ellipsis />}>{() => <TaskDetails task={t} />}</Popover>
  </div>
}

/** Reads as a sentence, however long. Click it to change it. */
function Name({ task: t }: { task: Task }) {
  const [editing, setEditing] = useState(false)
  if (!editing) return <button type="button" class="task-name" disabled={t.done !== null} onClick={() => setEditing(true)}>{t.name}</button>
  const save = (text: string): void => { setEditing(false); if (text.trim() && text.trim() !== t.name) void editTask(t, { name: text.trim() }) }
  return <textarea class="task-name" ref={(el) => el?.focus()} rows={1} defaultValue={t.name} aria-label="Task name" maxLength={200} onBlur={(e) => save(e.currentTarget.value)}
    onKeyDown={(e) => { if (e.key === "Enter") { e.preventDefault(); e.currentTarget.blur() } if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); setEditing(false) } }} />
}

function TaskDetails({ task: t }: { task: Task }) {
  return <div class="stack gap-12">
    <label class="field"><span>When</span><input type="date" class="input sm" value={t.due ?? ""} onChange={(e) => { if (e.currentTarget.value) void editTask(t, { due: e.currentTarget.value }) }} /></label>
    <label class="field"><span>Who</span><Select small value={t.assignee ?? ""} onPick={(assignee) => void editTask(t, { assignee })} options={[{ value: "", label: "Anyone" }, ...team.value.map((p) => ({ value: p.id, label: p.name }))]} /></label>
    <Segmented label="How important" value={t.priority} onPick={(priority) => void editTask(t, { priority })} options={[{ value: "low", label: "Someday" }, { value: "normal", label: "Normal" }, { value: "high", label: "Important" }]} />
    <button type="button" class="btn ghost sm danger-text" onClick={() => void removeTask(t)}><Trash2 />Delete</button>
  </div>
}
