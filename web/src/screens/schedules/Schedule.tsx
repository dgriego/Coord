// One schedule. As quick as a spreadsheet, and it remembers what changed.
import { Download, Link2, MoreHorizontal, Trash2 } from "lucide-preact"
import { useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { refresh, useData } from "../../api/data.ts"
import type { Hub, Schedule, ShareLink } from "../../api/types.ts"
import { signedIn } from "../../me.ts"
import { back, Link } from "../../router.tsx"
import { attempt, Button, confirm, Dot, EditText, Empty, Ghost, Menu } from "../../ui/index.tsx"
import { ShareDialog } from "../billing/ShareDialog.tsx"
import { scheduleSays } from "../proposals/words.ts"
import { Grid } from "./Grid.tsx"
import { History } from "./History.tsx"
import { IssueDialog } from "./Issue.tsx"
import { tradeMessage } from "./ProjectTab.tsx"
import "../../styles/docs.css"
import "../../styles/schedules.css"

export default function SchedulePage({ params }: { params: Record<string, string> }) {
  const path = `/schedules/${params.id}`
  const { data: s, error } = useData<Schedule>(path)
  const { data: hub } = useData<Hub>(s ? `/projects/${s.project_id}` : null)
  const [issuing, setIssuing] = useState(false)
  const [link, setLink] = useState<ShareLink | null>(null)
  if (error && !s) return <div class="page"><Empty title="This schedule isn't here">{error.message}</Empty></div>
  if (!s) return <div class="page"><Ghost height={420} /></div>
  const next = (s.revisions[0]?.number ?? 0) + 1, fresh = s.revisions.length === 0, ready = s.rows.length > 0 && (fresh || s.changes.length > 0)
  const share = async (): Promise<void> => setLink(await api.post<ShareLink>(`/links/trade/${s.project_id}`))
  const remove = async (): Promise<void> => {
    if (!await confirm(`Delete the ${s.name.toLowerCase()} schedule?`, "Its lines and past revisions go with it, and the contractor stops seeing it.", "Delete schedule")) return
    if (await attempt(() => api.delete(path))) { back(); await refresh() }
  }
  return <div class="page">
    <header class="doc-head">
      <div class="grow">
        <Link to={`/p/${s.project_id}/schedules`} class="doc-from">{hub && <><Dot color={hub.project.color} />{hub.project.name}</>}</Link>
        <EditText class="quiet title-edit" aria-label="Schedule name" value={s.name} onSave={(name) => { if (name) void attempt(() => api.patch(path, { name })).then(refresh) }} />
        <p class="doc-story">{scheduleSays(s, signedIn.value.today).text}</p>
      </div>
      <div class="row">
        <Menu label="More" trigger={<MoreHorizontal />} items={[{ label: "Download PDF", icon: <Download />, run: () => { window.open(`/api${path}/pdf`, "_blank", "noopener") } }, ...(fresh || !ready ? [] : [{ label: "Contractor link", icon: <Link2 />, run: () => void attempt(share) }]), { label: "Delete schedule", icon: <Trash2 />, danger: true, run: () => void remove() }]} />
        {ready || fresh ? <Button look="primary" size="lg" disabled={!ready} onClick={() => setIssuing(true)}>Issue revision {next}</Button> : <Button size="lg" onClick={() => void attempt(share)}><Link2 />Contractor link</Button>}
      </div>
    </header>
    <Grid s={s} hub={hub} />
    <History s={s} />
    {issuing && <IssueDialog s={s} number={next} onClose={() => setIssuing(false)} onDone={async () => { setIssuing(false); await share() }} />}
    {link && <ShareDialog title={`${s.name} is ready for the contractor`} url={link.url} subject={`${hub?.project.name ?? "Project"} schedules`} message={tradeMessage(hub?.project.name ?? "the project", signedIn.value.person.name)} onClose={() => setLink(null)} />}
  </div>
}
