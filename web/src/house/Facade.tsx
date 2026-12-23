// A project from the neighborhood: a small house with somebody home. A lit window is something that needs you.
import type { ComponentChildren } from "preact"
import type { ProjectCard } from "../api/types.ts"

type Pane = [x: number, y: number, w: number, h: number]
interface Plan { w: number; wall: string; roof: string; chimney: [x: number, y: number]; door: number; panes: Pane[]; /** A small round one, up under the roof. */ attic?: [x: number, y: number]; dormer?: string }
/** Every house stands on y = 120. The first pane is the first to light up. */
const HOUSES = {
  cottage: { w: 140, wall: "M22 60H118V120H22Z", roof: "M13 66L70 18L127 66Z", chimney: [94, 16], door: 60, panes: [[90, 80, 18, 18], [32, 80, 18, 18]], attic: [70, 47] },
  bungalow: { w: 164, wall: "M16 66H148V120H16Z", roof: "M8 70L32 34H132L156 70Z", chimney: [118, 16], door: 34, panes: [[74, 81, 20, 18], [110, 81, 20, 18], [73, 47, 16, 14]], dormer: "M65 45L81 31L97 45" },
  townhouse: { w: 112, wall: "M20 50H92V120H20Z", roof: "M12 54L56 12L100 54Z", chimney: [76, 10], door: 29, panes: [[61, 88, 18, 17], [32, 61, 16, 17], [64, 61, 16, 17]] },
  barn: { w: 144, wall: "M24 62H120V120H24Z", roof: "M15 66L28 38L72 16L116 38L129 66Z", chimney: [100, 12], door: 62, panes: [[34, 81, 18, 18], [92, 81, 18, 18], [64, 40, 16, 15]] },
} satisfies Record<string, Plan>
export type Kind = keyof typeof HOUSES
const DETACHED = ["cottage", "bungalow", "barn"] as const

export function kindOf(p: Pick<ProjectCard, "name">): Kind {
  if (/condo|loft|apartment|penthouse|flat|office|library|hotel|restaurant|shop|studio/i.test(p.name)) return "townhouse"
  return DETACHED[[...p.name].reduce((n, c) => n + c.charCodeAt(0), 0) % DETACHED.length]!
}
export const frontage = (kind: Kind): number => HOUSES[kind].w

const Window = ({ at: [x, y, w, h], on, box }: { at: Pane; on: boolean; box: boolean }) => <g class={on ? "f-window on" : "f-window"}>
  <rect x={x} y={y} width={w} height={h} rx="3" /><path d={`M${x + w / 2} ${y}V${y + h}M${x} ${y + h / 2}H${x + w}`} />
  {box && <g class="f-box"><circle cx={x + 3} cy={y + h + 2} r="2.7" /><circle class="other" cx={x + w / 2} cy={y + h + 1.4} r="2.7" /><circle cx={x + w - 3} cy={y + h + 2} r="2.7" /><rect x={x - 2} y={y + h + 3} width={w + 4} height="4.5" rx="1.6" /></g>}
</g>
const Smoke = ({ x, y }: { x: number; y: number }) => <g class="f-smoke"><circle cx={x} cy={y - 5} r="3" /><circle cx={x + 4} cy={y - 12} r="4" /><circle cx={x + 1} cy={y - 21} r="5" /></g>
const Drawing = ({ w, class: c, color, children }: { w: number; class: string; color?: string; children: ComponentChildren }) => <svg class={`facade ${c}`} viewBox={`0 -14 ${w} 136`} {...(color && { style: { "--house": color } })} aria-hidden>{children}</svg>

/** `sketch` until the contract is signed: a house you can see through. */
export function Facade({ kind, color, lights, sketch }: { kind: Kind; color: string; lights: number; sketch: boolean }) {
  const h: Plan = HOUSES[kind], [cx, cy] = h.chimney
  return <Drawing w={h.w} class={sketch ? "sketch" : ""} color={color}>
    <path class="f-chimney" d={`M${cx} 60V${cy}H${cx + 12}V60Z`} />{!sketch && <Smoke x={cx + 6} y={cy} />}
    <path class="f-wall" d={h.wall} /><path class="f-roof" d={h.roof} />
    {h.dormer && <><path class="f-wall" d="M68 45L81 33L94 45V64H68Z" /><path class="f-roof line" d={h.dormer} /></>}
    {h.attic && <circle class="f-round" cx={h.attic[0]} cy={h.attic[1]} r="7" />}
    {h.panes.map((p, i) => <Window key={p.join()} at={p} on={i < lights} box={p[1] > 78 && !sketch} />)}
    <path class="f-door" d={`M${h.door} 120V94A10 10 0 0 1 ${h.door + 20} 94V120Z`} /><circle class="f-knob" cx={h.door + 15.5} cy="105" r="1.7" />
    {!sketch && <g class="f-bush"><circle cx="13" cy="113" r="8" /><circle cx="22" cy="115" r="6" /><circle cx={h.w - 12} cy="114" r="7" /></g>}
  </Drawing>
}

/** Your own place. */
export function Shop({ name, lights }: { name: string; lights: number }) {
  return <Drawing w={150} class="shop">
    <path class="f-wall" d="M14 38H136V120H14Z" /><path class="f-roof" d="M12 36H138V41H12Z" />
    <text x="75" y="58" text-anchor="middle" {...(name.length > 14 && { textLength: 112, lengthAdjust: "spacingAndGlyphs" as const })}>{name}</text>
    <Window at={[24, 84, 58, 26]} on={lights > 0} box={false} />
    <path class="f-door" d="M100 120V92A11 11 0 0 1 122 92V120Z" /><circle class="f-knob" cx="117" cy="105" r="1.7" />
    <path class="f-awning" d="M14 65H92V74A6.5 6.5 0 0 1 79 74A6.5 6.5 0 0 1 66 74A6.5 6.5 0 0 1 53 74A6.5 6.5 0 0 1 40 74A6.5 6.5 0 0 1 27 74A6.5 6.5 0 0 1 14 74Z" />
    <g class="f-bush"><circle cx="8" cy="114" r="7" /><circle cx="140" cy="113" r="8" /></g>
  </Drawing>
}

export const Lot = () => <Drawing w={110} class="lot"><path d="M55 118V74M27 38H83V74H27Z" /><path d="M55 47V65M46 56H64" /></Drawing>
