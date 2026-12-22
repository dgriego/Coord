// Finds the blanks in a contract's own text: ____, or [CLIENT NAME].
import type { ContractField, FieldKind } from "../../../api/types.ts"
import type { PDFDocumentProxy } from "../../../outside/pdf.ts"

/** A run of text on a page. Positions are fractions of the page, from the top left. */
export interface Run { text: string; x: number; y: number; w: number; h: number }
export type Blank = Omit<ContractField, "id">
type Guess = { kind: FieldKind; fills: string; label: string }

// A dollar sign belongs to its blank, because an amount is filled in with its own.
const BLANK = /(?:\$ ?)?_{4,}|\[[A-Z][A-Z0-9 '’/&-]{1,40}\]|\{\{?[\w .-]{2,40}\}?\}/g
const text = (fills: string, label: string): Guess => ({ kind: "text", fills, label })
const RULES: [RegExp, Guess][] = [
  [/initial/, { kind: "initials", fills: "", label: "Client initials" }],
  [/signature|signed by|sign here/, { kind: "signature", fills: "", label: "Client signature" }],
  [/(residing|located|living) at|address/, text("client.address", "Client address")],
  [/project name|project title|name of project/, text("project.name", "Project name")],
  [/(payment|retainer|deposit) (name|type)/, text("upfront.name", "Payment name")],
  [/amount|\$$|sum of/, text("upfront.amount", "First payment")],
  [/start date|begin(s|ning)? on|commenc/, text("", "Start date")],
  [/client('s)? name|name of client|^client:?$|between$/, text("client.name", "Client name")],
  [/date|made on|dated/, text("today", "Date sent")],
]
const tidy = (s: string): string => { const t = s.replace(/[[\]{}_$]/g, " ").trim().toLowerCase(); return t.charAt(0).toUpperCase() + t.slice(1) }

function guess(blank: string, before: string, line: string): Guess {
  const inside = tidy(blank).toLowerCase(), near = (before.split(BLANK).at(-1)! + (blank.startsWith("$") ? "$" : "")).toLowerCase().trimEnd().slice(-34)
  for (const [rule, g] of RULES) {
    if (!(inside ? rule.test(inside) : rule.test(near))) continue
    // A date on the signing line is the day they sign, not the day it's sent.
    return g.fills === "today" && /signature/i.test(line) ? { kind: "signed_date", fills: "", label: "Date signed" } : g
  }
  return text("", tidy(blank) || tidy(/([\w' ]{3,24}):$/.exec(near)?.[1] ?? "") || "Fill in")
}

export function findBlanks(page: number, runs: Run[]): Blank[] {
  const found: Blank[] = []
  for (const [i, run] of runs.entries()) for (const m of run.text.matchAll(BLANK)) {
    const each = run.w / run.text.length, line = runs.filter((r) => Math.abs(r.y - run.y) < run.h * 0.6).map((r) => r.text).join(" ")
    const before = `${runs[i - 1]?.text ?? ""} ${run.text.slice(0, m.index)}`
    const g = guess(m[0], before, line), tall = g.kind === "signature" ? 1.9 : 0.98, edge = run.h * 0.1
    found.push({ page, x: run.x + each * m.index - edge, y: run.y + run.h - run.h * tall, w: each * m[0].length + edge * 2, h: run.h * (tall + 0.3), ...g })
  }
  return found
}

let ruler: CanvasRenderingContext2D | null = null
/** Reads a page's text, one run at a time, measured closely enough to land a box on a word. */
export async function readRuns(doc: PDFDocumentProxy, page: number): Promise<Run[]> {
  const p = await doc.getPage(page), view = p.getViewport({ scale: 1 }), { items, styles } = await p.getTextContent()
  ruler ??= document.createElement("canvas").getContext("2d")
  return items.flatMap((it) => {
    if (!("str" in it) || !it.str.trim() || !ruler) return []
    const [, , , size, x, y] = it.transform as [number, number, number, number, number, number]
    const [left, base] = view.convertToViewportPoint(x, y) as [number, number]
    ruler.font = `100px ${styles[it.fontName]?.fontFamily ?? "serif"}`
    const total = ruler.measureText(it.str).width || 1
    // Split where the blanks are, so a wide letter before one can't push its box sideways.
    const cuts = [0, ...[...it.str.matchAll(BLANK)].flatMap((m) => [m.index, m.index + m[0].length]), it.str.length]
    return cuts.slice(1).flatMap((end, i) => {
      const start = cuts[i]!, str = it.str.slice(start, end)
      if (!str) return []
      const at = ruler!.measureText(it.str.slice(0, start)).width / total, wide = ruler!.measureText(str).width / total
      return [{ text: str, x: (left + it.width * at) / view.width, y: (base - size) / view.height, w: (it.width * wide) / view.width, h: size / view.height }]
    })
  })
}
export async function readBlanks(doc: PDFDocumentProxy): Promise<Blank[]> {
  const pages = await Promise.all(Array.from({ length: doc.numPages }, async (_, i) => findBlanks(i + 1, await readRuns(doc, i + 1))))
  return pages.flat()
}
/** Already covered by a box someone placed. */
export const covered = (b: Blank, fields: ContractField[]): boolean => fields.some((f) => f.page === b.page && f.x < b.x + b.w && b.x < f.x + f.w && f.y < b.y + b.h && b.y < f.y + f.h)
