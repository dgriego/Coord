import { ChevronLeft, ChevronRight, MoreHorizontal, Palette, Plus, Trash2 } from "lucide-preact"
import { useEffect, useRef, useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { refresh, useData } from "../../api/data.ts"
import type { Board as BoardData, BoardColumn, OrderLine } from "../../api/types.ts"
import { attempt, Button, confirm, cx, Dot, Empty, Menu, plural } from "../../ui/index.tsx"
import { Card } from "./Card.tsx"
import { ColumnDialog, MoveDialog } from "./dialogs.tsx"
import { columnPath, clearFilters, filtering, filters, known, moveLine, PER_COLUMN } from "./data.ts"
import { useDrag, useFit, useSeen, useWheel } from "./useBoard.ts"

function MoreCards({ column, page, onMove }: { column: string; page: number; onMove: (l: OrderLine) => void }) {
  const { data } = useData<BoardData>(columnPath(column, page))
  return <>{data?.lines.map((l) => <Card key={l.id} line={l} onMove={onMove} />)}</>
}

type ColumnProps = { column: BoardColumn; base: string; lines: OrderLine[]; pages: number; onMore: () => void; onMove: (l: OrderLine) => void; onEdit: () => void }
function Column({ column: c, base, lines, pages, onMore, onMove, onEdit }: ColumnProps) {
  const left = c.count - pages * PER_COLUMN
  const remove = async (): Promise<void> => {
    if (!await confirm(`Delete “${c.name}”?`, c.count ? `Its ${plural(c.count, "card")} ${c.count === 1 ? "goes" : "go"} back to “${base}”.` : "It's empty, so nothing moves.", "Delete column")) return
    await attempt(() => api.delete(`/columns/${c.id}`))
    await refresh()
  }
  return <section class="col" data-col={c.id} style={{ "--cc": c.color }} aria-label={`${c.name}, ${plural(c.count, "order")}`}>
    <header class="col-head"><Dot color={c.color} /><h2 class="truncate">{c.name}</h2><span class="num">{c.count}</span><span class="grow" />
      <Menu label={`${c.name} column`} trigger={<MoreHorizontal />} items={[{ label: "Rename or recolor", icon: <Palette />, run: onEdit }, ...(c.builtin ? [] : [{ label: "Delete column", icon: <Trash2 />, danger: true, run: () => void remove() }])]} /></header>
    <div class="col-body">
      {lines.map((l) => <Card key={l.id} line={l} onMove={onMove} />)}
      {Array.from({ length: pages - 1 }, (_, i) => <MoreCards key={i} column={c.id} page={i + 2} onMove={onMove} />)}
      {left > 0 && <Button look="ghost" size="sm" class="col-more" onClick={onMore}>Show {Math.min(PER_COLUMN, left)} more</Button>}
      {c.count === 0 && <p class="col-empty">Nothing here</p>}
    </div>
  </section>
}

function Rail({ columns, seen, onJump, onStep }: { columns: BoardColumn[]; seen: Set<string>; onJump: (id: string) => void; onStep: (by: number) => void }) {
  const chips = useRef<HTMLDivElement>(null)
  const first = columns.findIndex((c) => seen.has(c.id)), last = columns.findLastIndex((c) => seen.has(c.id))
  useEffect(() => {
    const el = chips.current, chip = el?.children[first] as HTMLElement | undefined
    if (el && chip) el.scrollTo({ left: chip.offsetLeft - el.offsetLeft - 40, behavior: "smooth" })
  }, [first])
  return <nav class="col-rail" aria-label="Columns">
    <Button size="sm" icon class="rail-step" aria-label="Scroll left" disabled={first <= 0} onClick={() => onStep(-1)}><ChevronLeft /></Button>
    <div class="rail-chips" ref={chips}>{columns.map((c) => <button key={c.id} type="button" class={cx("rail-chip", seen.has(c.id) && "seen")} onClick={() => onJump(c.id)}><Dot color={c.color} />{c.name}<span class="num">{c.count}</span></button>)}</div>
    <Button size="sm" icon class="rail-step" aria-label="Scroll right" disabled={last === columns.length - 1} onClick={() => onStep(1)}><ChevronRight /></Button>
  </nav>
}

export function Board({ board }: { board: BoardData }) {
  const ref = useRef<HTMLDivElement>(null)
  const [pages, setPages] = useState<Record<string, number>>({})
  const [moving, setMoving] = useState<OrderLine | null>(null)
  const [editing, setEditing] = useState<BoardColumn | "new" | null>(null)
  const { q, project, vendor, flagged } = filters.value
  useEffect(() => setPages({}), [q, project, vendor, flagged])
  const pagesOf = (id: string): number => pages[id] ?? 1

  const move = (line: OrderLine, to: string): void => {
    const column = board.columns.find((c) => c.id === to)
    const more = Array.from({ length: pagesOf(line.column_id) - 1 }, (_, i) => columnPath(line.column_id, i + 2))
    if (column) void moveLine(line, column, more)
  }
  const drop = useRef<(line: string, column: string) => void>(() => undefined)
  drop.current = (id, to) => { const l = known.get(id); if (l) move(l, to) }

  useFit(ref)
  useWheel(ref)
  useDrag(ref, drop)
  const seen = useSeen(ref, board.columns.map((c) => c.id).join())
  const jump = (id: string): void => {
    const el = ref.current, col = el?.querySelector<HTMLElement>(`[data-col="${id}"]`)
    if (!el || !col) return
    el.scrollTo({ left: col.offsetLeft - Number.parseFloat(getComputedStyle(el).paddingLeft), behavior: "smooth" })
    col.animate([{ filter: "brightness(1)" }, { filter: "brightness(0.94)" }, { filter: "brightness(1)" }], { duration: 700, delay: 200 })
  }
  if (board.total === 0) return <Empty title={filtering.value ? "Nothing matches" : "No orders yet"}>
    {filtering.value ? <Button onClick={clearFilters}>Show everything</Button> : <p>Pieces land here as soon as a client has paid for them.</p>}</Empty>
  return <>
    <Rail columns={board.columns} seen={seen} onJump={jump} onStep={(by) => ref.current?.scrollBy({ left: by * 584, behavior: "smooth" })} />
    <div class="board" ref={ref} tabIndex={-1}>
      {board.columns.map((c) => <Column key={c.id} column={c} base={board.columns.find((b) => b.builtin && b.stage === c.stage)?.name ?? ""} lines={board.lines.filter((l) => l.column_id === c.id)} pages={pagesOf(c.id)} onMore={() => setPages({ ...pages, [c.id]: pagesOf(c.id) + 1 })} onMove={setMoving} onEdit={() => setEditing(c)} />)}
      <button type="button" class="add-col" onClick={() => setEditing("new")}><Plus />Add a column</button>
    </div>
    {moving && <MoveDialog line={moving} columns={board.columns} onPick={(to) => { move(moving, to); setMoving(null) }} onClose={() => setMoving(null)} />}
    {editing && <ColumnDialog column={editing === "new" ? null : editing} columns={board.columns} onClose={() => setEditing(null)} />}
  </>
}
