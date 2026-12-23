// A contractor's page: the latest schedules. A full sheet at a desk, and cards on a phone in full sun.
import { FileText, Search } from "lucide-preact"
import { useEffect, useState } from "preact/hooks"
import { useData } from "../../api/data.ts"
import type { RowChange, ScheduleColumn, ScheduleRow, TradeHome, TradeSchedule } from "../../api/types.ts"
import { cell } from "../../screens/schedules/kinds.ts"
import { cx, dayOf, Input, plural } from "../../ui/index.tsx"
import { longDay } from "../client/words.ts"
import { Off } from "../Off.tsx"

interface RowProps { r: ScheduleRow; columns: ScheduleColumn[]; change: RowChange | undefined; photo: (id: string) => string }
const Changed = ({ change: c }: { change: RowChange }) => <p class="tag-change">{c.what}{c.reason && <span>{c.reason}</span>}</p>
/** Already said at the top of a card. */
const UP_TOP = ["tag", "name", "location", "qty", "notes"]

function CardRow({ r, columns, change, photo }: RowProps) {
  const facts = columns.filter((c) => !UP_TOP.includes(c.key) && cell(r, c.key))
  return <li class={cx("tag-row", change && "changed")}>
    <span class="tag">{r.tag}</span>
    <div>
      {change && <Changed change={change} />}
      <h3>{r.name}</h3>
      <p class="tag-where">{columns.some((c) => c.key === "qty") && <b class="num">Qty {r.qty}</b>}{r.location}</p>
      {facts.length > 0 && <dl class="tag-facts">{facts.map((c) => <div key={c.key}><dt>{c.label}</dt><dd>{cell(r, c.key)}</dd></div>)}</dl>}
      {r.notes && <p class="tag-note">{r.notes}</p>}
    </div>
    {r.image && <img src={photo(r.image)} alt={r.name} loading="lazy" />}
  </li>
}

function SheetRow({ r, columns, change, photo }: RowProps) {
  return <tr class={cx(change && "changed")}>
    <td class="sheet-photo">{r.image && <a href={photo(r.image)} target="_blank" rel="noopener" aria-label={`Photo of ${r.name}`}><img src={photo(r.image)} alt="" loading="lazy" /></a>}</td>
    {columns.map((c) => (c.key === "tag" ? <th key={c.key} scope="row">{r.tag}</th> : <td key={c.key} data-key={c.key}>{cell(r, c.key)}{c.key === "name" && change && <Changed change={change} />}</td>))}
  </tr>
}

const desk = matchMedia("(min-width: 900px)")
function useDesk(): boolean {
  const [wide, setWide] = useState(desk.matches)
  useEffect(() => { const say = (): void => setWide(desk.matches); desk.addEventListener("change", say); return () => desk.removeEventListener("change", say) }, [])
  return wide
}

function Schedule({ s, base }: { s: TradeSchedule; base: string }) {
  const [q, setQ] = useState(""), wide = useDesk()
  const changes = new Map(s.revision.changes.map((c) => [c.row_id, c])), gone = s.revision.changes.filter((c) => !s.rows.some((r) => r.id === c.row_id))
  const rows = s.rows.filter((r) => `${r.tag} ${r.name} ${r.location}`.toLowerCase().includes(q.trim().toLowerCase()))
  // A column nobody filled in only takes up room.
  const columns = s.columns.filter((c) => c.key === "tag" || c.key === "name" || s.rows.some((r) => cell(r, c.key)))
  const of = (r: ScheduleRow): RowProps => ({ r, columns, change: changes.get(r.id), photo: (id) => `/api${base}/files/${id}` })
  return <section aria-label={s.name}>
    <div class="rev"><p><b>{s.name}</b><span><span>Revision {s.revision.number}</span>, {longDay(dayOf(s.revision.issued))}</span></p><a class="btn lg" href={`/api${base}/pdf/${s.id}`} target="_blank" rel="noopener"><FileText />PDF</a></div>
    {s.revision.changes.length > 0 && <p class="rev-new"><b>{plural(s.revision.changes.length, "change")}</b> since the last one, marked below.{s.revision.note && ` ${s.revision.note}`}</p>}
    {s.rows.length > 6 && <div class="trade-find"><Search /><Input type="search" value={q} onValue={setQ} placeholder="Find a tag or room" aria-label="Find a tag or room" /></div>}
    {wide && s.rows.length > 0 && <div class="sheet-scroll"><table class="sheet-table"><thead><tr><th>Photo</th>{columns.map((c) => <th key={c.key}>{c.label}</th>)}</tr></thead><tbody>{rows.map((r) => <SheetRow key={r.id} {...of(r)} />)}</tbody></table></div>}
    <ul class="tag-rows">{gone.map((c) => <li key={c.row_id} class="tag-row changed gone"><span class="tag">{c.tag}</span><div><p class="tag-change">Removed{c.reason && <span>{c.reason}</span>}</p><h3>{c.name}</h3></div></li>)}
      {!wide && rows.map((r) => <CardRow key={r.id} {...of(r)} />)}</ul>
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
