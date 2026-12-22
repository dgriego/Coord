// Where everything stands. A house is drawn in inches, with the ground at y = 0 and up being negative.
import type { Piece, PlanRoom } from "./stage.ts"
import { type Shape, shapeFor } from "./shapes.tsx"

export interface Box { x: number; y: number; w: number; h: number }
export interface Placed extends Box { piece: Piece; shape: Shape; copies: number; front: boolean }
export interface Drawn extends Box { room: PlanRoom; placed: Placed[] }
export interface HousePlan { rooms: Drawn[]; w: number; h: number; peak: number }

export const CEILING = 104, FLOOR = 15, WALL = 6, SLAB = 7
const TALL = CEILING + FLOOR, GAP = 9, SMALLEST = 156

/** Places a room's pieces in a room at least `least` wide. y = 0 is the back of its floor. */
function furnish(room: PlanRoom, least: number): { w: number; placed: Placed[] } {
  const roomy = room.pieces.length <= 9
  const all = room.pieces.map((piece): Placed => {
    const shape = shapeFor(piece.name), copies = roomy && shape.place !== "rug" ? Math.min(piece.qty, 3) : 1
    return { piece, shape, copies, x: 0, y: 0, w: shape.w * copies + (copies - 1) * 5, h: shape.h, front: shape.place === "front" }
  })
  const of = (place: Shape["place"]): Placed[] => all.filter((p) => p.shape.place === place)
  const wide = (list: Placed[]): number => list.reduce((n, p) => n + p.w + GAP, 0)
  const tall = of("tall"), left = tall.filter((_, i) => i % 2 === 0), right = tall.filter((_, i) => i % 2 === 1)
  const middle = Math.max(wide(of("floor")), wide(of("front")), wide(of("wall")), wide(of("ceiling")))
  const w = Math.max(least, SMALLEST, wide(left) + middle + wide(right) + GAP * 2)
  const line = (list: Placed[], from: number, to: number, y: (p: Placed) => number): void => {
    // Evenly spaced, the way you'd set them down.
    const gap = (to - from - list.reduce((n, p) => n + p.w, 0)) / (list.length + 1)
    let x = from + gap
    for (const p of list) { p.x = x; p.y = y(p); x += p.w + gap }
  }
  const a = GAP + wide(left), b = w - GAP - wide(right)
  line(left, GAP, a, (p) => -p.h)
  line(right, b, w - GAP, (p) => -p.h)
  line(of("floor"), a, b, (p) => -p.h)
  line(of("front"), a, b, (p) => 9 - p.h)
  line(of("wall"), a, b, (p) => -64 - p.h / 2)
  line(of("ceiling"), a, b, () => -CEILING)
  line(of("rug"), Math.min(a, w * 0.1), Math.max(b, w * 0.9), () => 3)
  for (const p of of("rug")) p.w = Math.min(p.w, w - GAP)
  return { w, placed: [...of("rug"), ...of("wall"), ...of("ceiling"), ...tall, ...of("floor"), ...of("front")] }
}

const UPSTAIRS = /bed|bath|loft|nursery|closet|attic|guest|office|study|dressing/i
const DOWNSTAIRS = /living|kitchen|entry|hall|dining|pantry|powder|porch|garage|mud|laundry|great|lobby|foyer/i

/** As many floors as show it best in this space. A house likes to have an upstairs. */
export function best(rooms: PlanRoom[], shape: number): HousePlan {
  let pick = draw(rooms, 1), most = 0
  for (let per = 1; per <= Math.max(1, rooms.length); per++) {
    const p = draw(rooms, per), floors = p.h / (TALL + SLAB), size = Math.min(shape / (p.w + 48), 1 / (p.h + p.peak + 10)) * (floors > 1 ? 1.45 : 1)
    if (size > most) { most = size; pick = p }
  }
  return pick
}

export function draw(rooms: PlanRoom[], perFloor: number): HousePlan {
  const up = (r: PlanRoom): number => (DOWNSTAIRS.test(r.name) ? 0 : UPSTAIRS.test(r.name) ? 2 : 1)
  const order = rooms.map((r, i) => ({ r, i })).sort((a, b) => up(a.r) - up(b.r) || a.i - b.i).map((x) => x.r)
  const floors: PlanRoom[][] = []
  const each = Math.max(1, Math.ceil(order.length / Math.ceil(order.length / perFloor)))
  for (let i = 0; i < order.length; i += each) floors.push(order.slice(i, i + each))
  const natural = floors.map((f) => f.map((r) => furnish(r, 0).w))
  const across = (ws: number[]): number => ws.reduce((n, w) => n + w, 0) + (ws.length + 1) * WALL
  const w = Math.max(SMALLEST * 1.4, ...natural.map(across))
  const out: Drawn[] = []
  floors.forEach((f, level) => {
    const ws = natural[level]!, spare = (w - across(ws)) / f.length, y = -(level + 1) * (TALL + SLAB) 
    let x = WALL
    f.forEach((room, i) => {
      const { w: wide, placed } = furnish(room, ws[i]! + spare)
      const floor = y + CEILING
      out.push({ room, x, y, w: wide, h: TALL, placed: placed.map((p) => ({ ...p, x: x + p.x, y: floor + p.y })) })
      x += wide + WALL
    })
  })
  const h = Math.max(1, floors.length) * (TALL + SLAB)
  return { rooms: out, w, h, peak: Math.min(74, w * 0.16) }
}
