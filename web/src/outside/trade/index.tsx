// A contractor's page: the latest schedules, readable on a phone in full sun.
import { FileText, Search } from "lucide-preact"
import { useState } from "preact/hooks"
import { useData } from "../../api/data.ts"
import type { RowChange, ScheduleRow, TradeHome, TradeSchedule } from "../../api/types.ts"
import { cx, dayOf, Input, plural } from "../../ui/index.tsx"
import { longDay } from "../client/words.ts"
import { Off } from "../Off.tsx"

function Row({ r, change, photo }: { r: ScheduleRow; change: RowChange | undefined; photo: (id: string) => string }) {
  return <li class={cx("tag-row", change && "changed")}>
    <span class="tag">{r.tag}</span>
    <div>
      {change && <p class="tag-change">{change.what}{change.reason && <span>{change.reason}</span>}</p>}
      <h3>{r.name}</h3>
      <p class="tag-where"><b class="num">Qty {r.qty}</b>{r.location}</p>
      {(r.finish || r.spec) && <dl class="tag-facts">{r.finish && <div><dt>Finish</dt><dd>{r.finish}</dd></div>}{r.spec && <div><dt>Spec</dt><dd>{r.spec}</dd></div>}</dl>}
      {r.notes && <p class="tag-note">{r.notes}</p>}
    </div>
    {r.image && <img src={photo(r.image)} alt={r.name} loading="lazy" />}
  </li>
}

function Schedule({ s, base }: { s: TradeSchedule; base: string }) {
  const [q, setQ] = useState("")
  const changes = new Map(s.revision.changes.map((c) => [c.row_id, c])), gone = s.revision.changes.filter((c) => !s.rows.some((r) => r.id === c.row_id))
  const rows = s.rows.filter((r) => `${r.tag} ${r.name} ${r.location}`.toLowerCase().includes(q.trim().toLowerCase()))
  return <section aria-label={s.name}>
    <div class="rev"><p><b>{s.name}</b><span><span>Revision {s.revision.number}</span>, {longDay(dayOf(s.revision.issued))}</span></p><a class="btn lg" href={`/api${base}/pdf/${s.id}`} target="_blank" rel="noopener"><FileText />PDF</a></div>
    {s.revision.changes.length > 0 && <p class="rev-new"><b>{plural(s.revision.changes.length, "change")}</b> since the last one, marked below.{s.revision.note && ` ${s.revision.note}`}</p>}
    {s.rows.length > 6 && <div class="trade-find"><Search /><Input type="search" value={q} onValue={setQ} placeholder="Find a tag or room" aria-label="Find a tag or room" /></div>}
    <ul class="tag-rows">{gone.map((c) => <li key={c.row_id} class="tag-row changed gone"><span class="tag">{c.tag}</span><div><p class="tag-change">Removed{c.reason && <span>{c.reason}</span>}</p><h3>{c.name}</h3></div></li>)}
      {rows.map((r) => <Row key={r.id} r={r} change={changes.get(r.id)} photo={(id) => `/api${base}/files/${id}`} />)}</ul>
    {rows.length === 0 && <p class="trade-none">Nothing matches “{q}”.</p>}
  </section>
}

export default function TradePage({ link }: { link: string }) {
  const base = `/public/${link}`
  const { data, error } = useData<TradeHome>(`${base}/schedules`)
  const [at, setAt] = useState(0)
  if (!data) return error ? <Off /> : <main class="work trade" aria-busy="true" />
  const s = data.schedules[at]
  return <main class="work trade">
    <header class="work-head"><p>{data.studio}</p><h1>{data.project_name}</h1>{!s && <p class="work-lead">Nothing has been issued yet. It shows up here when it is.</p>}</header>
    {data.schedules.length > 1 && <nav class="trade-tabs" aria-label="Schedules">{data.schedules.map((x, i) => <button key={x.id} type="button" aria-pressed={i === at} onClick={() => setAt(i)}>{x.name}</button>)}</nav>}
    {s && <Schedule key={s.id} s={s} base={base} />}
  </main>
}
