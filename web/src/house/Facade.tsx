// A project from the street. Each window with its light on is something that needs you.
import type { ProjectCard } from "../api/types.ts"

const KINDS = ["gable", "tall", "wide", "salt"] as const
type Kind = (typeof KINDS)[number]
export function kindOf(p: Pick<ProjectCard, "id" | "name">): Kind | "flat" {
  if (/condo|loft|apartment|penthouse|flat|office|library|hotel|restaurant|shop|studio/i.test(p.name)) return "flat"
  return KINDS[[...p.name].reduce((n, c) => n + c.charCodeAt(0), 0) % KINDS.length]!
}
const SIZE: Record<Kind | "flat", { w: number; h: number; cols: number; rows: number; top: number }> = {
  gable: { w: 190, h: 150, cols: 3, rows: 2, top: 62 }, tall: { w: 140, h: 190, cols: 2, rows: 3, top: 58 }, wide: { w: 250, h: 104, cols: 5, rows: 1, top: 50 },
  salt: { w: 200, h: 138, cols: 3, rows: 2, top: 70 }, flat: { w: 160, h: 226, cols: 3, rows: 4, top: 16 },
}
export const frontage = (p: Pick<ProjectCard, "id" | "name">): number => SIZE[kindOf(p)].w + 28
const roof = (k: Kind | "flat", w: number, t: number): string => (k === "flat" ? `M-4 ${t}V${t - 8}H${w + 4}V${t}Z` : k === "salt" ? `M-10 ${t}L${w * 0.34} 6L${w + 10} ${t}Z` : k === "wide" ? `M-12 ${t}L34 8H${w - 34}L${w + 12} ${t}Z` : `M-10 ${t}L${w / 2} 4L${w + 10} ${t}Z`)

/** `sketch` until the contract is signed: a house you can see through. */
export function Facade({ kind, color, lights, sketch }: { kind: Kind | "flat"; color: string; lights: number; sketch: boolean }) {
  const base = SIZE[kind], { w, cols, top } = base
  // Never more lights than windows.
  const rows = Math.max(base.rows, Math.ceil((Math.min(lights, 14) + 1) / cols)), h = (base.h / base.rows) * rows, all = top + h, cell = w / (cols + 0.35), tall = h / rows
  const spots = Array.from({ length: rows * cols }, (_, i) => ({ i, col: i % cols, row: Math.floor(i / cols) })).filter((s) => !(s.row === rows - 1 && s.col === Math.floor(cols / 2)))
  // Lights come on scattered, the way they do.
  const lit = new Set([...spots].sort((a, b) => ((a.i * 7) % 11) - ((b.i * 7) % 11)).slice(0, lights).map((s) => s.i))
  const door = { x: (Math.floor(cols / 2) + 0.5) * cell + cell * 0.175 - 13 }
  return <svg class={`facade${sketch ? " sketch" : ""}`} viewBox={`-14 0 ${w + 28} ${all}`} style={{ "--house": color }} aria-hidden>
    {kind !== "flat" && <path class="f-chimney" d={`M${w * 0.72} ${top}V${top * 0.18}H${w * 0.72 + 17}V${top}Z`} />}
    <rect class="f-wall" x="0" y={top} width={w} height={h} />
    <path class="f-roof" d={roof(kind, w, top)} />
    {spots.map(({ i, col, row }) => {
      const x = col * cell + cell * 0.175 + cell * 0.17, y = top + row * tall + tall * 0.2, ww = cell * 0.66, hh = Math.min(tall * 0.56, 46)
      return <g key={i} class={lit.has(i) ? "f-window on" : "f-window"}><rect x={x} y={y} width={ww} height={hh} /><path d={`M${x + ww / 2} ${y}V${y + hh}M${x} ${y + hh * 0.42}H${x + ww}`} /></g>
    })}
    <path class="f-door" d={`M${door.x} ${all}V${all - 42}H${door.x + 26}V${all}Z`} /><circle class="f-knob" cx={door.x + 21} cy={all - 20} r="1.6" />
  </svg>
}

/** Your own building. */
export function Shop({ name, lights }: { name: string; lights: number }) {
  return <svg class="facade shop" viewBox="-10 0 160 128" aria-hidden>
    <rect class="f-wall" x="0" y="22" width="140" height="106" /><rect class="f-roof" x="-5" y="14" width="150" height="9" />
    <text x="70" y="42" text-anchor="middle" textLength={Math.min(118, name.length * 8)}>{name}</text>
    <path class="f-awning" d="M6 52H134L142 68H-2Z" /><g class={lights ? "f-window on" : "f-window"}><rect x="12" y="74" width="76" height="40" /><path d="M50 74V114" /></g>
    <path class="f-door" d="M100 128V76H126V128Z" /><circle class="f-knob" cx="105" cy="104" r="1.6" />
  </svg>
}
