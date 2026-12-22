// What to say about a piece, to the studio and to the client. Dates and names only, never costs.
import type { Hub, Item } from "../api/types.ts"
import { clientMessage } from "../screens/proposals/message.ts"
import { niceDay } from "../ui/index.tsx"
import { type Stage, stageOf } from "./stage.ts"

/** "Tight-back sofa, 96 in" is a tight-back sofa when you say it aloud. */
export const said = (name: string): string => { const short = name.split(",")[0]!.trim(); return /^[A-Z][a-z]/.test(short) ? short[0]!.toLowerCase() + short.slice(1) : short }
const many = (i: Item): string => (i.qty > 1 && !/s$/.test(said(i.name)) ? `${said(i.name)}s` : said(i.name))
const is = (i: Item): string => (i.qty > 1 || /s$/.test(said(i.name)) ? "are" : "is")
export const list = (names: string[]): string => (names.length < 3 ? names.join(" and ") : `${names.slice(0, -1).join(", ")} and ${names.at(-1)}`)
export const theClient = (name: string): string => name.replace(/^The /, "the ")

/** The last date anything it's made of should arrive. */
export const due = (i: Item): string | null => i.components.flatMap((c) => (c.eta && c.stage !== "received" && c.stage !== "installed" ? [c.eta] : [])).sort().at(-1) ?? null
const holders = (i: Item): string => list([...new Set(i.components.flatMap((c) => (c.vendor_name && c.po_id ? [c.vendor_name] : [])))])

export function whereIs(i: Item, client: string): string {
  const eta = due(i), who = theClient(client), by = eta ? ` Due ${niceDay(eta)}.` : ""
  switch (i.journey) {
    case "specified": return i.client === "declined" ? `They said no${i.client_note ? `: “${i.client_note}”` : "."}` : `Only you can see this. ${who[0]!.toUpperCase()}${who.slice(1)} haven't been asked.`
    case "proposed": return `Waiting for ${who} to say yes.`
    case "approved": return "They said yes. It can be ordered once they've paid."
    case "paid": return "Paid for, and ready to order."
    case "ordered": return `Ordered from ${holders(i)}, not confirmed yet.${by}`
    case "acknowledged": return `${holders(i)} confirmed it.${by}`
    case "making": return `Being made by ${holders(i)}.${by}`
    case "shipped": return `On a truck from ${holders(i)}.${by}`
    case "received": return "It's here, waiting for install day."
    case "installed": return "In place."
  }
}

const forClient = (i: Item): string => {
  const eta = due(i), day = eta ? `, expected ${niceDay(eta)}` : ""
  const s = stageOf(i)
  if (s === "coming") return i.journey === "shipped" ? `on the way${day}` : `ordered and being made${day}`
  return ({ idea: "still being chosen", asked: "ready for you to look at", yes: "about to be ordered", here: "safely in our warehouse", in: "in place" } satisfies Record<Exclude<Stage, "coming">, string>)[s]
}
/** "Where's my sofa?" answered before the phone is put down. */
export const answerFor = (i: Item, h: Hub, me: string): string => clientMessage(h, me, `Your ${many(i)} ${is(i)} ${forClient(i)}.${h.project.install_date ? ` We're still planning to install on ${niceDay(h.project.install_date)}.` : ""}`)

/** The Friday note. One designer said hers "completely quelled the massive amount of emails". */
export function weeklyNote(h: Hub, me: string, link: string): string {
  const at = (s: Stage): Item[] => h.items.filter((i) => stageOf(i) === s)
  const names = (items: Item[]): string => list([...items.slice(0, 5).map(many), ...(items.length > 5 ? [`${items.length - 5} more`] : [])])
  const coming = at("coming").filter((i) => due(i)).sort((a, b) => due(a)!.localeCompare(due(b)!))
  const lines = [
    at("here").length > 0 && `Already here: ${names(at("here"))}.`,
    coming.length > 0 && `Arriving next: ${coming.slice(0, 4).map((i) => `${many(i)} (${niceDay(due(i)!)})`).join(", ")}.`,
    at("coming").length > coming.length && `Being made: ${names(at("coming").filter((i) => !due(i)))}.`,
    at("yes").length > 0 && `Being ordered now: ${names(at("yes"))}.`,
    at("asked").length > 0 && `We need a yes from you on: ${names(at("asked"))}. You can answer here: ${link}`,
    at("asked").length === 0 && `You can see everything here any time: ${link}`,
    h.project.install_date && `Install day is ${niceDay(h.project.install_date)}.`,
  ].filter(Boolean)
  return clientMessage(h, me, `Here's where ${h.project.name} stands this week.\n\n${lines.join("\n")}`)
}
