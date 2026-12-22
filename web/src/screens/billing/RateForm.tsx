import { useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { refresh } from "../../api/data.ts"
import type { Cents, Project, Secs } from "../../api/types.ts"
import { signedIn } from "../../me.ts"
import { Action, MoneyField, TimeField } from "../../ui/index.tsx"

/** Asked once, when a client comes on board. */
export function RateFields({ project, onDone, done }: { project: Project; onDone?: () => void; done: string }) {
  const [rate, setRate] = useState<Cents | null>(project.rate ?? signedIn.value.studio.rate)
  const [budget, setBudget] = useState<Secs | null>(project.budget)
  const save = async (): Promise<void> => { await api.patch(`/projects/${project.id}`, { ...(rate !== null && { rate }), ...(budget !== null && { budget }) }); onDone?.(); await refresh() }
  return <><div class="grid-2"><MoneyField label="Hourly rate" value={rate} onValue={setRate} /><TimeField label="Budgeted hours" value={budget} onValue={setBudget} optional placeholder="60" /></div>
    <Action look="primary" size="lg" disabled={rate === null} run={save}>{done}</Action></>
}
export function RateForm({ project }: { project: Project }) {
  return <section class="card rate-card"><h2>What's the rate for {project.name}?</h2><p class="muted">Set it once. Every hour on this project uses it.</p><RateFields project={project} done="Set the rate" /></section>
}
