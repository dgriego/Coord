// "Call the electrician friday high @jo" is a whole task. Only the words at the end count, so
// "File the Friday report" keeps its name.
import type { Day, Person, Priority } from "../../api/types.ts"

export interface Typed { name: string; due: Day | null; priority: Priority; assignee: Person | null }

const WEEK = ["sunday", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday"]
const MONTHS = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"]
const noon = (d: Day): Date => new Date(`${d}T12:00:00Z`)
export const addDays = (d: Day, n: number): Day => new Date(noon(d).getTime() + n * 86_400_000).toISOString().slice(0, 10)

/** The next time this month and day come round. Null when there is no such day. */
function nextDate(month: number, day: number, today: Day): Day | null {
  for (const year of [0, 1].map((n) => Number(today.slice(0, 4)) + n)) {
    const d = `${year}-${String(month).padStart(2, "0")}-${String(day).padStart(2, "0")}`
    if (d >= today && !Number.isNaN(noon(d).getTime()) && noon(d).getUTCDate() === day) return d
  }
  return null
}

function readDay(words: string, today: Day): Day | null {
  if (words === "today" || words === "tonight") return today
  if (words === "tomorrow" || words === "tmrw") return addDays(today, 1)
  if (words === "next week") return addDays(today, 8 - (noon(today).getUTCDay() || 7))
  const days = /^in (\d{1,2}) (day|week)s?$/.exec(words)
  if (days) return addDays(today, Number(days[1]) * (days[2] === "week" ? 7 : 1))
  const slash = /^(\d{1,2})\/(\d{1,2})$/.exec(words)
  if (slash) return nextDate(Number(slash[1]), Number(slash[2]), today)
  const named = /^([a-z]{3})[a-z]* (\d{1,2})$/.exec(words)
  if (named && MONTHS.includes(named[1]!)) return nextDate(MONTHS.indexOf(named[1]!) + 1, Number(named[2]), today)
  const weekday = words.length < 3 ? -1 : WEEK.findIndex((w) => w === words || w.slice(0, 3) === words || (words.length > 3 && w.startsWith(words)))
  return weekday < 0 ? null : addDays(today, (weekday - noon(today).getUTCDay() + 7) % 7 || 7)
}

const URGENCY: Record<string, Priority> = { high: "high", urgent: "high", "!": "high", "!!": "high", low: "low" }

export function parseTask(text: string, today: Day, people: Person[]): Typed {
  const words = text.trim().split(/\s+/)
  const out: Typed = { name: "", due: null, priority: "normal", assignee: null }
  // A task needs at least one word of its own.
  const take = (n: number): string | null => (words.length > n ? words.slice(-n).join(" ").toLowerCase().replace(/[,.]$/, "") : null)
  for (let found = true; found; ) {
    found = false
    const last = take(1), urgency = last ? URGENCY[last] : undefined
    const person = last?.startsWith("@") ? people.find((p) => p.name.toLowerCase().startsWith(last.slice(1)) && last.length > 1) : undefined
    if (urgency && out.priority === "normal") { out.priority = urgency; words.pop(); found = true; continue }
    if (person && !out.assignee) { out.assignee = person; words.pop(); found = true; continue }
    if (out.due) continue
    for (const n of [3, 2, 1]) {
      const said = take(n), day = said && readDay(said, today)
      if (!day) continue
      out.due = day
      words.splice(-n)
      if (words.length > 1 && /^(by|on|due|next|this)$/i.test(words.at(-1)!)) words.pop()
      found = true
      break
    }
  }
  out.name = words.join(" ")
  return out
}
