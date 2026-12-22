// What the board is showing, and moving things on it before the server answers.
import { computed, signal } from "@preact/signals"
import { api, Refused } from "../../api/client.ts"
import { patchData, refresh } from "../../api/data.ts"
import type { Board, BoardColumn, OrderLine } from "../../api/types.ts"
import { toast } from "../../ui/index.tsx"

export interface Filters { q: string; project: string; vendor: string; flagged: boolean; view: "board" | "list"; page: number }
const none: Filters = { q: "", project: "", vendor: "", flagged: false, view: "board", page: 1 }
/** Kept while you're elsewhere, so the board is as you left it. */
export const filters = signal<Filters>(none)
export const setFilters = (f: Partial<Filters>): void => { filters.value = { ...filters.value, page: 1, ...f } }
export const clearFilters = (): void => { filters.value = { ...none, view: filters.value.view } }
export const filtering = computed(() => { const f = filters.value; return Boolean(f.q || f.project || f.vendor || f.flagged) })

function search(extra: Record<string, string>): string {
  const f = filters.value, p = new URLSearchParams()
  if (f.q) p.set("q", f.q)
  if (f.project) p.set("project", f.project)
  if (f.vendor) p.set("vendor", f.vendor)
  if (f.flagged) p.set("flagged", "1")
  for (const [k, v] of Object.entries(extra)) p.set(k, v)
  return `/board?${p}`
}
export const boardPath = computed(() => search({ view: "board" }))
export const listPath = computed(() => search({ view: "list", page: String(filters.value.page) }))
export const columnPath = (column: string, page: number): string => search({ view: "board", column, page: String(page) })
export const PER_COLUMN = 30
export const PER_PAGE = 50

/** The last line moved, so its card can land with a little weight. */
export const landed = signal<string | null>(null)

/** Every line drawn so far, so a drop can find the one it carries. */
export const known = new Map<string, OrderLine>()

export async function moveLine(line: OrderLine, to: BoardColumn, morePaths: string[]): Promise<void> {
  const from = line.column_id
  if (from === to.id) return
  const count = (c: BoardColumn): BoardColumn => (c.id === from ? { ...c, count: c.count - 1 } : c.id === to.id ? { ...c, count: c.count + 1 } : c)
  for (const path of morePaths) patchData<Board>(path, (b) => ({ ...b, lines: b.lines.filter((l) => l.id !== line.id) }))
  patchData<Board>(boardPath.value, (b) => ({ ...b, columns: b.columns.map(count), lines: [{ ...line, column_id: to.id, stage: to.stage }, ...b.lines.filter((l) => l.id !== line.id)] }))
  landed.value = line.id
  try {
    await api.post(`/components/${line.id}/move`, { column_id: to.id })
    toast(`Moved to ${to.name}`, { undo: () => void undo(line) })
  } catch (e) {
    if (!(e instanceof Refused)) throw e
    toast(e.message, { bad: true })
  }
  await refresh()
}
async function undo(line: OrderLine): Promise<void> {
  try { await api.post(`/components/${line.id}/move`, { column_id: line.column_id }) } catch (e) {
    if (!(e instanceof Refused)) throw e
    toast(e.message, { bad: true })
  }
  landed.value = line.id
  await refresh()
}
export const openLine = (l: OrderLine): string => (l.po_id ? `/po/${l.po_id}` : `/item/${l.item_id}`)
