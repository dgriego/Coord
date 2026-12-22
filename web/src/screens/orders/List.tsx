import { useRef } from "preact/hooks"
import type { Board, OrderLine } from "../../api/types.ts"
import { go, Link } from "../../router.tsx"
import { Button, Dot, Empty, Pill } from "../../ui/index.tsx"
import { flagTone } from "./Card.tsx"
import { shortDay } from "../proposals/words.ts"
import { clearFilters, filtering, filters, openLine, PER_PAGE, setFilters } from "./data.ts"

export function List({ board }: { board: Board }) {
  const top = useRef<HTMLDivElement>(null)
  const { page } = filters.value, pages = Math.max(1, Math.ceil(board.total / PER_PAGE))
  const column = new Map(board.columns.map((c) => [c.id, c]))
  const turn = (to: number): void => { setFilters({ page: to }); top.current?.scrollIntoView({ block: "nearest" }) }
  if (board.total === 0) return <Empty title={filtering.value ? "Nothing matches" : "No orders yet"}>{filtering.value && <Button onClick={clearFilters}>Show everything</Button>}</Empty>
  const row = (l: OrderLine) => {
    const c = column.get(l.column_id)
    return <tr key={l.id} class="click" onClick={() => go(openLine(l))}>
      <td class="ol-name"><Link to={openLine(l)}><b>{l.name}</b></Link>{l.flag && <Pill tone={flagTone(l.flag)}>{l.flag}</Pill>}</td>
      <td class="ol-vendor">{l.vendor_name ?? <span class="faint">No vendor yet</span>}</td>
      <td class="ol-where"><span class="row"><Dot color={c?.color ?? l.color} />{c?.name}</span></td>
      <td class="ol-eta num">{l.eta ? shortDay(l.eta) : ""}</td>
      <td class="ol-project"><span class="row"><Dot color={l.project_color} />{l.project_code}</span></td>
      <td class="ol-po mono">{l.po_code}</td>
    </tr>
  }
  return <div class="orders-list" ref={top}>
    <div class="table-card"><table class="table">
      <thead><tr><th>Piece</th><th>Vendor</th><th>Where it is</th><th>Expected</th><th>Project</th><th>PO</th></tr></thead>
      <tbody>{board.lines.map(row)}</tbody>
    </table></div>
    <div class="pager"><span class="num muted">{(page - 1) * PER_PAGE + 1}–{Math.min(board.total, page * PER_PAGE)} of {board.total}</span>
      <span class="row"><Button size="sm" disabled={page <= 1} onClick={() => turn(page - 1)}>Previous</Button><Button size="sm" disabled={page >= pages} onClick={() => turn(page + 1)}>Next</Button></span></div>
  </div>
}
