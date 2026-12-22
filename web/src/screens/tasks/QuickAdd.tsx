import { CornerDownLeft, Plus } from "lucide-preact"
import { useState } from "preact/hooks"
import type { TaskIn } from "../../api/types.ts"
import { signedIn, team } from "../../me.ts"
import { Avatar, relativeDay } from "../../ui/index.tsx"
import { parseTask } from "./parse.ts"
import { addTask } from "./save.ts"

/** One line makes a task. What it understood shows as you type. */
export function QuickAdd({ about = {}, placeholder = "Add a task. Try “call the electrician friday”" }: { about?: Pick<TaskIn, "project_id" | "link_kind" | "link_id">; placeholder?: string }) {
  const [text, setText] = useState("")
  const { today } = signedIn.value
  const { name, due, priority, assignee } = parseTask(text, today, team.value)
  const add = (e: Event): void => {
    e.preventDefault()
    if (!name) return
    setText("")
    void addTask({ ...about, name, priority, ...(due && { due }), ...(assignee && { assignee: assignee.id }) })
  }
  return <form class="quick-add" onSubmit={add}>
    <Plus />
    <input value={text} onInput={(e) => setText(e.currentTarget.value)} placeholder={placeholder} aria-label="Add a task" maxLength={300} enterKeyHint="done" />
    {due && <span class="pill accent">{relativeDay(due, today)}</span>}
    {priority !== "normal" && <span class="pill">{priority === "high" ? "Important" : "Someday"}</span>}
    <Avatar person={assignee ?? undefined} />
    {text && <button type="submit" class="btn primary sm icon" aria-label="Add it"><CornerDownLeft /></button>}
  </form>
}
