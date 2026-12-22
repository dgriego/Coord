// One line for everything. It never guesses in secret: it shows what it understood, and you press Enter.
import type { Hub, Id, ProjectCard, Secs, Vendor } from "../api/types.ts"
import { parseDuration, parseMoney } from "../money/index.ts"

const LENGTH = /(?:^|\s)(\d+(?:\.\d+)?\s?h(?:(?:ou)?rs?)?(?:\s?\d+\s?m(?:in)?s?)?|\d+\s?m(?:in(?:ute)?s?)?|\d{1,2}:\d{2})(?=\s|$)/i
export interface SaidTime { time: Secs; project: ProjectCard | null; task: string }

/** "2h Hillside sourcing lamps" */
export function readTime(text: string, projects: ProjectCard[], here: Id | null): SaidTime | null {
  const found = LENGTH.exec(text)
  if (!found) return null
  const time = parseDuration(found[1]!.replace(/\s/g, "").replace(/(hours?|hrs?)/i, "h").replace(/(minutes?|mins?)/i, "m"))
  if (!time.ok || time.value === 0) return null
  let rest = ` ${text.replace(found[0], " ")} `
  let project = projects.find((p) => p.id === here) ?? null
  for (const p of projects) {
    const name = [p.name, p.name.split(" ")[0]!, p.code].find((n) => rest.toLowerCase().includes(` ${n.toLowerCase()} `))
    if (name) { project = p; rest = rest.replace(new RegExp(`\\s(?:on |for |at )?${name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}\\s`, "i"), " "); break }
  }
  return { time: time.value, project, task: rest.trim().replace(/^(on|for|at)\s/i, "").trim() }
}

export interface Line { name: string; qty: number; cost: number | null; vendor: Id | null }
/** A spreadsheet or a list from an email, one piece on each line. */
export function readList(text: string, vendors: Vendor[]): Line[] {
  return text.split(/\r?\n/).map((l) => l.replace(/^\s*(?:[-*•]|\d+[.)])\s+/, "").trim()).filter(Boolean).slice(0, 200).flatMap((line) => {
    const cells = line.split(/\t|\s{3,}|\s\|\s/).map((c) => c.trim()).filter(Boolean)
    const out: Line = { name: "", qty: 1, cost: null, vendor: null }
    for (const cell of cells) {
      const vendor = vendors.find((v) => v.name.toLowerCase() === cell.toLowerCase())
      const count = /^(?:x\s?|×\s?|qty\s?)?(\d{1,4})(?:\s?(?:x|×|ea))?$/i.exec(cell)
      const price = /\$/.test(cell) || /^\d[\d,]*\.\d{2}$/.test(cell) ? parseMoney(cell) : null
      if (vendor) out.vendor = vendor.id
      else if (price?.ok) out.cost = price.value
      else if (count && out.name) out.qty = Math.max(1, Number(count[1]))
      else out.name ||= cell
    }
    // "Counter stool x3 $640"
    const money = /\s*\$\s?([\d,]+(?:\.\d{1,2})?)\s*$/.exec(out.name)
    if (money && out.cost === null) { const m = parseMoney(money[1]!); if (m.ok) { out.cost = m.value; out.name = out.name.slice(0, money.index) } }
    const times = /(?<![\d"'″]|ft|in)\s+(?:x|×)\s?(\d{1,4})$|^(\d{1,3})\s?(?:x|×)\s+/i.exec(out.name)
    if (times) { out.qty = Math.max(1, Number(times[1] ?? times[2])); out.name = out.name.replace(times[0], "") }
    out.name = out.name.trim().slice(0, 200)
    // The heading row of a sheet isn't a piece.
    return out.name && !/^(item|name|description|product|piece)$/i.test(out.name) ? [out] : []
  })
}
export const roomNamed = (h: Hub, text: string): string | null => h.rooms.find((r) => text.toLowerCase().includes(r.name.toLowerCase()))?.id ?? null
