import type { ScheduleKind, ScheduleRow, ScheduleRowPatch } from "../../api/types.ts"

/** What a schedule can be for, what a studio usually calls it, and what its tags start with. */
export const KINDS: readonly { kind: ScheduleKind; name: string; prefix: string }[] = [
  { kind: "lighting", name: "Lighting", prefix: "L" }, { kind: "plumbing", name: "Plumbing", prefix: "P" }, { kind: "finishes", name: "Finishes", prefix: "F" }, { kind: "hardware", name: "Hardware", prefix: "H" },
  { kind: "windows", name: "Window treatments", prefix: "W" }, { kind: "appliances", name: "Appliances", prefix: "A" }, { kind: "furniture", name: "Furniture", prefix: "FN" },
]
/** "Lighting" in the middle of a sentence. */
export const kindName = (kind: ScheduleKind): string => KINDS.find((k) => k.kind === kind)?.name.toLowerCase() ?? "other"

// These are fields of the line itself. Every other column is one of its details.
const OWN = ["tag", "name", "location", "qty", "finish", "spec", "notes"] as const
type Own = (typeof OWN)[number]
const isOwn = (key: string): key is Own => (OWN as readonly string[]).includes(key)

export const cell = (r: ScheduleRow, key: string): string => (isOwn(key) ? String(r[key]) : r.details[key] ?? "")
/** The change that puts this text in a cell, or null when it can't go there. */
export function patchOf(key: string, text: string): ScheduleRowPatch | null {
  if (!isOwn(key)) return { details: { [key]: text } }
  if (key !== "qty") return { [key]: text }
  return /^\d{1,5}$/.test(text) ? { qty: Number(text) } : null
}
