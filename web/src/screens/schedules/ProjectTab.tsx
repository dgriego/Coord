// What the contractor builds from: lighting, plumbing, finishes.
import { Link2, Plus } from "lucide-preact"
import { useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { refresh, useData } from "../../api/data.ts"
import type { Hub, Schedule, ShareLink } from "../../api/types.ts"
import { signedIn } from "../../me.ts"
import { go, Link } from "../../router.tsx"
import { Action, Button, Dialog, Empty, Field, Ghost, Input, Pill, plural } from "../../ui/index.tsx"
import { ShareDialog } from "../billing/ShareDialog.tsx"
import { scheduleSays } from "../proposals/words.ts"
import "../../styles/docs.css"
import "../../styles/schedules.css"

const USUAL = [["Lighting", "L"], ["Plumbing", "P"], ["Finishes", "F"], ["Hardware", "H"], ["Window treatments", "W"], ["Appliances", "A"]] as const

function NewSchedule({ project, onClose }: { project: string; onClose: () => void }) {
  const [name, setName] = useState("")
  const [prefix, setPrefix] = useState("")
  const make = async (): Promise<void> => { const s = await api.post<Schedule>(`/projects/${project}/schedules`, { name: name.trim(), prefix: prefix.trim() }); go(`/schedule/${s.id}`); await refresh() }
  return <Dialog title="New schedule" onClose={onClose}>
    <div class="grid-2" style={{ marginTop: 16, gridTemplateColumns: "1fr 110px" }}>
      <Field label="Name"><Input autofocus value={name} onValue={(v) => { setName(v); if (prefix === name.slice(0, 1).toUpperCase()) setPrefix(v.slice(0, 1).toUpperCase()) }} placeholder="Millwork" /></Field>
      <Field label="Tags start with"><Input value={prefix} onValue={setPrefix} maxLength={4} placeholder="M" /></Field>
    </div>
    <div class="dialog-foot"><Button onClick={onClose}>Cancel</Button><Action look="primary" disabled={!name.trim() || !prefix.trim()} run={make}>Start it</Action></div>
  </Dialog>
}

export const tradeMessage = (project: string, me: string): string => `Hi,\n\nThe latest schedules for ${project} are here. This page always shows the newest revision, with anything that changed marked.\n\nThank you,\n${me}`

export default function ProjectTab({ hub }: { hub: Hub }) {
  const project = hub.project
  const { data } = useData<Schedule[]>(`/projects/${project.id}/schedules`)
  const [open, setOpen] = useState(false)
  const [link, setLink] = useState<ShareLink | null>(null)
  if (!data) return <Ghost height={220} />
  const start = async (name: string, prefix: string): Promise<void> => { const s = await api.post<Schedule>(`/projects/${project.id}/schedules`, { name, prefix }); go(`/schedule/${s.id}`); await refresh() }
  const quick = USUAL.filter(([n]) => !data.some((s) => s.name === n))
  const starters = <div class="row wrap">{data.length > 0 && <span class="muted">Start another</span>}{quick.slice(0, data.length ? 3 : 6).map(([n, p]) => <Action key={n} run={() => start(n, p)}><Plus />{n}</Action>)}<Button look="ghost" onClick={() => setOpen(true)}>Something else</Button></div>
  return <div class="doc-stack">
    {data.length === 0 ? <Empty title="What will the contractor build from?"><p>Start a schedule, fill it from your pieces, and send one link that always shows the latest.</p><div style={{ marginTop: 6 }}>{starters}</div></Empty> : <>
      <div class="card doc-list">{data.map((s) => { const says = scheduleSays(s, signedIn.value.today); return <Link key={s.id} to={`/schedule/${s.id}`} class="doc-row"><span class="sched-tag">{s.prefix}</span><span class="grow"><b>{s.name}</b><span class="muted small">{plural(s.rows.length, "line")}</span></span><Pill tone={says.tone}>{says.text}</Pill></Link> })}</div>
      <div class="tab-head">{starters}{data.some((s) => s.revisions.length > 0) && <Action run={async () => setLink(await api.post<ShareLink>(`/links/trade/${project.id}`))}><Link2 />Contractor link</Action>}</div></>}
    {open && <NewSchedule project={project.id} onClose={() => setOpen(false)} />}
    {link && <ShareDialog title="For the contractor" url={link.url} subject={`${project.name} schedules`} message={tradeMessage(project.name, signedIn.value.person.name)} onClose={() => setLink(null)} />}
  </div>
}
