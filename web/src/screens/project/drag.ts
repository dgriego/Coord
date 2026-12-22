// Dragging an item to another spot on the wall, or another room.
import { signal } from "@preact/signals"
import type { Id, Item } from "../../api/types.ts"
import { moveItem } from "./save.ts"

const dragged = signal<Item | null>(null)
/** Where it would land: before the card at `at`, not counting the one being dragged. */
export const spot = signal<{ room: Id; at: number } | null>(null)
export const isDragged = (id: Id): boolean => dragged.value?.id === id

export function lift(e: DragEvent, item: Item): void {
  dragged.value = item
  e.dataTransfer!.effectAllowed = "move"
  e.dataTransfer!.setData("text/plain", item.name)
}
export function putDown(): void { dragged.value = null; spot.value = null }

/** Reads across, then down, like the cards do. */
export function over(e: DragEvent & { currentTarget: HTMLElement }, room: Id): void {
  if (!dragged.value) return
  e.preventDefault()
  const cards = [...e.currentTarget.querySelectorAll<HTMLElement>("[data-item]")].filter((c) => c.dataset.item !== dragged.value!.id)
  const found = cards.findIndex((c) => {
    const r = c.getBoundingClientRect()
    return e.clientY < r.top || (e.clientY < r.bottom && e.clientX < r.left + r.width / 2)
  })
  const at = found < 0 ? cards.length : found
  if (spot.value?.room !== room || spot.value.at !== at) spot.value = { room, at }
}
export function drop(e: DragEvent): void {
  e.preventDefault()
  const item = dragged.value, to = spot.value
  putDown()
  if (item && to) void moveItem(item, to.room, to.at)
}
