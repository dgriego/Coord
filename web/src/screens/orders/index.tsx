// Every order across the studio, wherever it is.
import { AlertCircle, LayoutGrid, List as ListIcon, Search, X } from "lucide-preact"
import { useEffect, useRef, useState } from "preact/hooks"
import { useData } from "../../api/data.ts"
import type { Board as BoardData, ProjectCard, Vendor } from "../../api/types.ts"
import { query } from "../../router.tsx"
import { Button, cx, Input, Segmented, Select } from "../../ui/index.tsx"
import { Board } from "./Board.tsx"
import { boardPath, clearFilters, filtering, filters, listPath, setFilters } from "./data.ts"
import { List } from "./List.tsx"
import "../../styles/orders.css"

function SearchBox() {
  const [text, setText] = useState(filters.value.q)
  useEffect(() => setText(filters.value.q), [filters.value.q])
  useEffect(() => {
    if (text === filters.value.q) return
    const soon = setTimeout(() => setFilters({ q: text }), 140)
    return () => clearTimeout(soon)
  }, [text])
  return <div class="find"><Search /><Input type="search" value={text} onValue={setText} placeholder="Find an order" aria-label="Find an order, vendor or PO" onKeyDown={(e) => { if (e.key === "Escape") setText("") }} /></div>
}

function Toolbar({ flagged }: { flagged: number }) {
  const { data: projects } = useData<ProjectCard[]>("/projects")
  const { data: vendors } = useData<Vendor[]>("/vendors")
  const f = filters.value
  return <div class="orders-bar">
    <SearchBox />
    <Select aria-label="Project" value={f.project} onPick={(project) => setFilters({ project })} options={[{ value: "", label: "Project" }, ...(projects ?? []).filter((p) => p.status === "active").map((p) => ({ value: p.id, label: p.name }))]} />
    <Select aria-label="Vendor" value={f.vendor} onPick={(vendor) => setFilters({ vendor })} options={[{ value: "", label: "Vendor" }, ...(vendors ?? []).map((v) => ({ value: v.id, label: v.name }))]} />
    <Button class={cx("flag-toggle", f.flagged && "on")} aria-pressed={f.flagged} onClick={() => setFilters({ flagged: !f.flagged })}><AlertCircle />Needs a look<span class="num">{flagged}</span></Button>
    {filtering.value && <Button look="ghost" onClick={clearFilters}><X />Clear</Button>}
    <span class="grow" />
    <Segmented label="View" value={f.view} onPick={(view) => setFilters({ view })} options={[{ value: "board", label: <><LayoutGrid /><span>Board</span></> }, { value: "list", label: <><ListIcon /><span>List</span></> }]} />
  </div>
}

export default function Orders(_: { params: Record<string, string> }) {
  const project = query.value.get("project")
  useEffect(() => { if (project) setFilters({ project }) }, [project])
  const list = filters.value.view === "list"
  const { data, error } = useData<BoardData>(list ? listPath.value : boardPath.value)
  // Typing a search keeps the last answer on screen until the next one lands.
  const last = useRef<BoardData | undefined>(undefined)
  if (data && (!last.current || data !== last.current)) last.current = data
  const board = data ?? last.current
  return <div class={cx("page orders", list && "as-list")}>
    <h1 class="sr">Orders</h1>
    <Toolbar flagged={board?.flagged ?? 0} />
    {board ? (list ? <List board={board} /> : <Board board={board} />) : error ? <p class="muted">{error.message}</p> : null}
  </div>
}
