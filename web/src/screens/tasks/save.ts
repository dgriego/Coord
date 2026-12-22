// Changes to tasks. They show at once wherever the task is, then save.
import { api } from "../../api/client.ts"
import { patchData, refresh } from "../../api/data.ts"
import type { Daybook, Hub, Task, TaskIn, TaskPatch } from "../../api/types.ts"
import { attempt, toast } from "../../ui/index.tsx"

/** A project's tasks live on its hub. The rest are the studio's. */
function show(project: string | null, change: (tasks: Task[]) => Task[]): void {
  if (project) patchData<Hub>(`/projects/${project}`, (h) => ({ ...h, tasks: change(h.tasks) }))
  else patchData<Task[]>("/tasks", change)
}
async function save(run: () => Promise<unknown>): Promise<boolean> {
  const ok = await attempt(run)
  await refresh()
  return ok
}

export async function addTask(input: TaskIn): Promise<void> {
  const shown: Task = { id: `new-${Date.now()}`, project_id: input.project_id ?? null, name: input.name, due: input.due ?? null, priority: input.priority ?? "normal", assignee: input.assignee ?? null, link_kind: input.link_kind ?? null, link_id: input.link_id ?? null, link_label: null, done: null }
  show(shown.project_id, (all) => [...all, shown])
  await save(() => api.post<Task>("/tasks", input))
}
export async function editTask(t: Task, change: TaskPatch): Promise<void> {
  show(t.project_id, (all) => all.map((x) => (x.id === t.id ? { ...x, ...change, done: x.done } : x)))
  await save(() => api.patch<Task>(`/tasks/${t.id}`, change))
}
export async function finishTask(t: Task, done: boolean): Promise<void> {
  show(t.project_id, (all) => all.map((x) => (x.id === t.id ? { ...x, done: done ? Date.now() / 1000 : null } : x)))
  patchData<Daybook>("/daybook", (d) => ({ ...d, cards: d.cards.filter((c) => !done || c.key !== `task:${t.id}`) }))
  const ok = await save(() => api.patch<Task>(`/tasks/${t.id}`, { done }))
  if (ok && done) toast(`Done: ${t.name}`, { undo: () => void finishTask(t, false) })
}
export async function removeTask(t: Task): Promise<void> {
  show(t.project_id, (all) => all.filter((x) => x.id !== t.id))
  const ok = await save(() => api.delete(`/tasks/${t.id}`))
  if (ok) toast("Task deleted", { undo: () => void addTask(asInput(t)) })
}
const asInput = (t: Task): TaskIn => ({
  name: t.name, priority: t.priority,
  ...(t.project_id && { project_id: t.project_id }), ...(t.due && { due: t.due }), ...(t.assignee && { assignee: t.assignee }),
  ...(t.link_kind && t.link_id && { link_kind: t.link_kind, link_id: t.link_id }),
})
