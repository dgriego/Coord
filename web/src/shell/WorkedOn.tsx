// Asked once the time is already saved, so nothing is lost by closing it.
import { useState } from "preact/hooks"
import { useData } from "../api/data.ts"
import type { ProjectCard, TimeEntry } from "../api/types.ts"
import { editTime, type ProjectTime, timePath } from "../screens/project/time.ts"
import { Button, Dialog, Field, Input, toast } from "../ui/index.tsx"
import { finished, minutes } from "./state.ts"

export const WorkedOn = () => (finished.value ? <Ask key={finished.value.id} entry={finished.value} /> : null)

function Ask({ entry: e }: { entry: TimeEntry }) {
  const [text, setText] = useState("")
  const project = useData<ProjectCard[]>("/projects").data?.find((p) => p.id === e.project_id)
  // Most days are more of the same, so the last few answers are one click away.
  const before = [...new Set(useData<ProjectTime>(timePath(e.project_id)).data?.entries.map((x) => x.task).filter(Boolean))].slice(0, 4)
  const close = (): void => { finished.value = null }
  const save = async (task: string): Promise<void> => { close(); if (!task || (await editTime(e, { task }))) toast(`Saved ${minutes(e.time)}`) }
  return <Dialog title="What did you work on?" onClose={close}>
    <form onSubmit={(ev) => { ev.preventDefault(); void save(text.trim()) }}>
      <p class="muted">{minutes(e.time)}{project && ` on ${project.name}`} is saved.</p>
      <div class="stack gap-12" style={{ marginTop: 14 }}>
        <Field label="A few words"><Input autofocus value={text} onValue={setText} placeholder="Drapery drawings" maxLength={200} /></Field>
        {before.length > 0 && <div class="row wrap gap-6" role="group" aria-label="The same as before">{before.map((t) => <Button key={t} size="sm" onClick={() => void save(t)}>{t}</Button>)}</div>}
      </div>
      <div class="dialog-foot"><Button onClick={() => void save("")}>Skip</Button><Button look="primary" type="submit" disabled={!text.trim()}>Done</Button></div>
    </form>
  </Dialog>
}
