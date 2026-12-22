import { api } from "../../api/client.ts"
import { patchData } from "../../api/data.ts"
import type { Id, TimeEntry, TimeIn, TimePatch, TimeSummary } from "../../api/types.ts"
import { signedIn } from "../../me.ts"
import { toast } from "../../ui/index.tsx"
import { save } from "./save.ts"

export interface ProjectTime { summary: TimeSummary; entries: TimeEntry[] }
export const timePath = (project: Id): string => `/projects/${project}/time`
const show = (project: Id, change: (all: TimeEntry[]) => TimeEntry[]): void => patchData<ProjectTime>(timePath(project), (t) => ({ ...t, entries: change(t.entries) }))

export function addTime(project: Id, input: TimeIn): Promise<boolean> {
  const shown: TimeEntry = { id: `new-${Date.now()}`, project_id: project, person: signedIn.value.person.id, invoice_id: null, billed: input.time, ...input }
  show(project, (all) => [shown, ...all].toSorted((a, b) => b.day.localeCompare(a.day)))
  return save(() => api.post<TimeEntry>(timePath(project), input))
}
export function editTime(e: TimeEntry, change: TimePatch): Promise<boolean> {
  show(e.project_id, (all) => all.map((x) => (x.id === e.id ? { ...x, ...change } : x)))
  return save(() => api.patch<TimeEntry>(`/time/${e.id}`, change))
}
export async function removeTime(e: TimeEntry): Promise<void> {
  show(e.project_id, (all) => all.filter((x) => x.id !== e.id))
  if (await save(() => api.delete(`/time/${e.id}`))) toast("Time deleted", { undo: () => void addTime(e.project_id, { task: e.task, day: e.day, time: e.time, billable: e.billable, person: e.person }) })
}
