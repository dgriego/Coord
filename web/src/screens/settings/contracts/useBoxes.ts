// Drawing, moving and resizing boxes on a page, with a mouse, a pen or a finger.
import type { ContractField } from "../../../api/types.ts"

type Box = Pick<ContractField, "x" | "y" | "w" | "h">
const clamp = (v: number, lo: number, hi: number): number => Math.max(lo, Math.min(hi, v))
const SMALLEST = { w: 0.02, h: 0.012 }

function track(e: PointerEvent, page: Element, move: (dx: number, dy: number, x: number, y: number) => void, end: (moved: boolean) => void): void {
  const box = page.getBoundingClientRect(), from = { x: e.clientX, y: e.clientY }
  let moved = false
  const go = (m: PointerEvent): void => {
    if (Math.hypot(m.clientX - from.x, m.clientY - from.y) > 3) moved = true
    if (moved) move((m.clientX - from.x) / box.width, (m.clientY - from.y) / box.height, clamp((m.clientX - box.left) / box.width, 0, 1), clamp((m.clientY - box.top) / box.height, 0, 1))
  }
  const stop = (): void => { removeEventListener("pointermove", go); removeEventListener("pointerup", stop); removeEventListener("pointercancel", stop); end(moved) }
  addEventListener("pointermove", go)
  addEventListener("pointerup", stop)
  addEventListener("pointercancel", stop)
}

export function draw(e: PointerEvent, page: Element, show: (b: Box | null) => void, done: (b: Box) => void): void {
  const r = page.getBoundingClientRect(), x0 = (e.clientX - r.left) / r.width, y0 = (e.clientY - r.top) / r.height
  let box: Box | null = null
  track(e, page, (_dx, _dy, x, y) => { box = { x: Math.min(x, x0), y: Math.min(y, y0), w: Math.abs(x - x0), h: Math.abs(y - y0) }; show(box) }, () => {
    show(null)
    if (box && box.w >= SMALLEST.w && box.h >= SMALLEST.h / 2) done({ ...box, h: Math.max(box.h, SMALLEST.h) })
  })
}

export function drag(e: PointerEvent, page: Element, f: ContractField, resize: boolean, change: (b: Box) => void, done: (moved: boolean) => void): void {
  track(e, page, (dx, dy) => change(resize
    ? { x: f.x, y: f.y, w: clamp(f.w + dx, SMALLEST.w, 1 - f.x), h: clamp(f.h + dy, SMALLEST.h, 1 - f.y) }
    : { x: clamp(f.x + dx, 0, 1 - f.w), y: clamp(f.y + dy, 0, 1 - f.h), w: f.w, h: f.h }), done)
}
