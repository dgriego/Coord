import { Download } from "lucide-preact"
import type { Schedule } from "../../api/types.ts"
import { personById } from "../../me.ts"
import { dayOf } from "../../ui/index.tsx"
import { shortDay } from "../proposals/words.ts"

export function History({ s }: { s: Schedule }) {
  if (s.revisions.length === 0) return null
  return <section class="revisions"><h2>Revisions</h2><ol>{s.revisions.map((r) => <li key={r.number}>
    <header><b>Revision {r.number}</b><span class="muted">{shortDay(dayOf(r.issued))}{personById(r.by) && `, ${personById(r.by)!.name.split(" ")[0]}`}</span><a class="btn ghost sm" href={`/api/schedules/${s.id}/pdf?rev=${r.number}`} target="_blank" rel="noopener"><Download />PDF</a></header>
    {r.note && <p>{r.note}</p>}
    {r.changes.length > 0 && <ul>{r.changes.map((c) => <li key={c.row_id}><span class="mono">{c.tag}</span><span>{c.what}{c.reason && <span class="muted"> · {c.reason}</span>}</span></li>)}</ul>}
  </li>)}</ol></section>
}
