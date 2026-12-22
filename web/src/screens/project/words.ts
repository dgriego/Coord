// Small sentences about a project, said the way a designer would.
import type { Cents, Day, Room, Secs, TimeSummary } from "../../api/types.ts"
import { cents, formatDuration, formatMoney, seconds } from "../../money/index.ts"

export const daysUntil = (d: Day, today: Day): number => Math.round((Date.parse(`${d}T12:00:00Z`) - Date.parse(`${today}T12:00:00Z`)) / 86_400_000)

/** "30" for whole hours, "22:15" otherwise. Never rounded. */
export const hours = (s: Secs): string => (s % 3600 === 0 ? String(s / 3600) : formatDuration(s))

export function prepaidWords({ covered, used }: TimeSummary): string | null {
  if (covered === null || used === null || covered === 0) return null
  if (used < covered) {
    const left = seconds(covered - used)
    return `${hours(used)} of ${hours(covered)} prepaid hours used. Billing starts after ${hours(left)} more.`
  }
  if (used === covered) return `${hours(used)} of ${hours(covered)} prepaid hours used. The next one is billed.`
  return `${hours(seconds(used - covered))} past the ${hours(covered)} prepaid hours. They go on the next invoice you make.`
}

export function roomWords(r: Pick<Room, "budget" | "money">): { text: string; over: Cents } {
  const { planned } = r.money, over = cents(Math.max(0, planned - r.budget))
  if (r.budget === 0) return { text: planned > 0 ? `${formatMoney(planned)} planned` : "Set a budget", over: cents(0) }
  if (over > 0) return { text: `${formatMoney(over)} over the ${formatMoney(r.budget)} budget`, over }
  return { text: `${formatMoney(planned)} of ${formatMoney(r.budget)}, ${formatMoney(cents(r.budget - planned))} left`, over }
}

/** "HILL" for "The Hillside House", the way the server does it. */
export function codeFrom(name: string, taken: string[]): string {
  const stem = name.toUpperCase().replace(/^THE /, "").replace(/[^A-Z0-9]/g, "").slice(0, 4)
  if (!stem || !taken.includes(stem)) return stem
  let n = 2
  while (taken.includes(`${stem}${n}`)) n++
  return `${stem}${n}`
}
