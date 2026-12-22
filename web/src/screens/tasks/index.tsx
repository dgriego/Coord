import "../../styles/daybook.css"
import { useState } from "preact/hooks"
import { useData } from "../../api/data.ts"
import type { Task } from "../../api/types.ts"
import { signedIn } from "../../me.ts"
import { Button, Empty, Ghost } from "../../ui/index.tsx"
import { addDays } from "./parse.ts"
import { QuickAdd } from "./QuickAdd.tsx"
import { TaskRow } from "./TaskRow.tsx"

/** Soonest first, in the words you'd use. */
function byWhen(tasks: Task[], today: string): { label: string; tasks: Task[] }[] {
  const week = addDays(today, 7), when = (t: Task) => t.due ?? "9999"
  const groups: { label: string; has: (d: string) => boolean }[] = [
    { label: "Late", has: (d) => d < today }, { label: "Today", has: (d) => d === today },
    { label: "In the next week", has: (d) => d > today && d <= week }, { label: "Later", has: (d) => d > week && d < "9999" }, { label: "Whenever", has: (d) => d === "9999" },
  ]
  const sorted = tasks.toSorted((a, b) => when(a).localeCompare(when(b)))
  return groups.map((g) => ({ label: g.label, tasks: sorted.filter((t) => g.has(when(t))) })).filter((g) => g.tasks.length > 0)
}

export default function StudioTasks(_: { params: Record<string, string> }) {
  const { data } = useData<Task[]>("/tasks")
  const [showDone, setShowDone] = useState(false)
  const open = data?.filter((t) => t.done === null) ?? [], done = data?.filter((t) => t.done !== null) ?? []
  return <div class="page narrow">
    <h1>Studio tasks</h1>
    <p class="muted page-sub">The work that keeps the studio running. Project to-dos live with their project.</p>
    <QuickAdd />
    {!data && <Ghost height={200} />}
    {data && open.length === 0 && <Empty title="Nothing on the list"><p>Taxes, the website, that trade account you keep meaning to open.<br />Write it above and stop carrying it around.</p></Empty>}
    {byWhen(open, signedIn.value.today).map((g) => <section key={g.label} class="task-group"><h2 class="group-title">{g.label}</h2>{g.tasks.map((t) => <TaskRow key={t.id} task={t} />)}</section>)}
    {done.length > 0 && <Button look="ghost" size="sm" class="show-done" aria-expanded={showDone} onClick={() => setShowDone(!showDone)}>{showDone ? "Hide what's done" : "Show what's done"}</Button>}
    {showDone && <section class="task-group">{done.map((t) => <TaskRow key={t.id} task={t} />)}</section>}
  </div>
}
