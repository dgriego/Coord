// How real a piece is. The drawing, the words and the next step all follow from this one thing.
import type { Hub, Item, PortalItem, PortalStep } from "../api/types.ts"

export type Stage = "idea" | "asked" | "yes" | "coming" | "here" | "in"
export const STAGES: { id: Stage; word: string; one: string }[] = [
  { id: "idea", word: "Ideas", one: "Just an idea" },
  { id: "asked", word: "Asked", one: "Waiting for a yes" },
  { id: "yes", word: "Yes", one: "They said yes" },
  { id: "coming", word: "On the way", one: "On the way" },
  { id: "here", word: "Here", one: "It's here" },
  { id: "in", word: "In place", one: "In place" },
]
export const wordFor = (s: Stage): string => STAGES.find((x) => x.id === s)!.one

export function stageOf(i: Item): Stage {
  if (i.journey === "specified") return "idea"
  if (i.journey === "proposed") return "asked"
  if (i.journey === "approved" || i.journey === "paid") return "yes"
  if (i.journey === "received") return "here"
  return i.journey === "installed" ? "in" : "coming"
}
const STEPS: Record<PortalStep, Stage> = { choosing: "asked", approved: "yes", ordered: "coming", making: "coming", on_its_way: "coming", arrived: "here", installed: "in" }
export const stageOfStep = (i: PortalItem): Stage => STEPS[i.step]

/** What the drawing needs to know, and nothing about money. */
export interface Piece { id: string; room: string; name: string; qty: number; color: string; image: string | null; stage: Stage; lit: boolean }
export interface PlanRoom { id: string; name: string; lit: boolean; pieces: Piece[] }

/** A room is lit when something in it needs you. */
export function roomsOf(h: Hub, picture: (id: string) => string): PlanRoom[] {
  const needy = new Set(h.cards.flatMap((c) => (c.item_id ? [c.item_id] : [])))
  return h.rooms.map((r) => {
    const pieces = h.items.filter((i) => i.room_id === r.id).map((i) => ({ id: i.id, room: r.id, name: i.name, qty: i.qty, color: i.color, image: i.image && picture(i.image), stage: stageOf(i), lit: needy.has(i.id) }))
    return { id: r.id, name: r.name, lit: pieces.some((p) => p.lit), pieces }
  })
}

export const itemPath = (i: Pick<Item, "id" | "project_id" | "room_id">): string => `/h/${i.project_id}/${i.room_id}/${i.id}`
