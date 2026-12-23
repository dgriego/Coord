// A project from the neighborhood: a small house with somebody home. A lit window is something that needs you.
import type { ComponentChildren } from "preact"
import type { HouseStyle } from "../api/types.ts"
import { fit } from "./fit.ts"

type Look = "cross" | "glass" | "arch" | "shutters"
type Pane = [x: number, y: number, w: number, h: number, look?: Look]
interface Design {
  label: string; w: number
  /** Drawn in this order, from the back. `painted` puts the project's color on the walls instead of the roof. */
  behind?: ComponentChildren; wall: string; painted?: true; roof?: string; front?: ComponentChildren
  chimney?: [x: number, y: number, w?: number]
  /** The first to light up comes first. */
  panes: Pane[]; boxes?: true
  door: { x: number; y?: number; square?: true }
  plant?: "pine" | "palm" | "cypress" | "none"
}
const line = (d: string) => <path class="f-line" d={d} />
const trim = (d: string) => <path class="f-trim" d={d} />
const edge = (d: string) => <path class="f-roof line" d={d} />

/** Every house stands on y = 120. */
export const HOUSES: Record<HouseStyle, Design> = {
  cottage: { label: "Cottage", w: 140, wall: "M22 60H118V120H22Z", roof: "M13 66L70 18L127 66Z", chimney: [94, 16], front: <circle class="f-round" cx="70" cy="47" r="7" />, door: { x: 60 }, panes: [[90, 80, 18, 18], [32, 80, 18, 18]], boxes: true },
  traditional: { label: "Traditional", w: 156, wall: "M24 56H134V120H24Z", roof: "M15 60L32 28H126L143 60Z", chimney: [112, 12],
    front: <><path class="f-wall" d="M28 60L53 34L78 60V120H28Z" />{edge("M22 64L53 32L84 64")}<path class="f-roof" d="M84 88L98 78L112 88Z" />{trim("M85 90H88V120H85ZM108 90H111V120H108Z")}</>, door: { x: 88 }, panes: [[41, 88, 24, 18], [44, 62, 18, 16], [91, 62, 13, 13], [115, 62, 13, 13], [115, 90, 14, 16]], boxes: true },
  modern: { label: "Modern", w: 160, wall: "M14 78H146V120H14Z", front: <><path class="f-wall" d="M54 38H138V80H54Z" /><path class="f-wood" d="M112 38H138V80H112Z" /><path class="f-wood" d="M72 82H98V120H72Z" /><path class="f-roof" d="M10 74H52V78H10ZM50 34H142V38H50ZM98 80H150V82H98Z" /></>, door: { x: 75, square: true }, panes: [[20, 86, 46, 26, "glass"], [60, 46, 46, 26, "glass"], [106, 90, 32, 18, "glass"], [118, 48, 14, 22, "glass"]] },
  midcentury: { label: "Mid-century", w: 176, wall: "M18 66L70 44L158 66V120H18Z", roof: "M8 68L70 40L168 64V70L70 47L10 75Z", chimney: [54, 28, 18],
    front: <><path class="f-brick" d="M52 54H74V120H52Z" />{line("M52 64H74M52 74H74M52 84H74M52 94H74M52 104H74M63 54V64M58 64V74M68 74V84M58 84V94M68 94V104M60 104V120")}<path class="f-pane" d="M80 55L146 71H80Z" /></>, door: { x: 26, square: true }, panes: [[82, 80, 32, 32, "glass"], [118, 80, 32, 32, "glass"]] },
  ranch: { label: "Ranch", w: 188, wall: "M14 78H174V120H14Z", roof: "M6 80L24 54H164L182 80Z", chimney: [52, 38, 16],
    front: <><path class="f-wall" d="M112 82L142 60L172 82V120H112Z" />{edge("M106 85L142 58L178 85")}{trim("M16 82H19V120H16ZM50 82H53V120H50ZM104 82H107V120H104Z")}</>, door: { x: 26 }, panes: [[126, 90, 32, 18, "shutters"], [60, 90, 16, 16], [82, 90, 16, 16]], boxes: true },
  victorian: { label: "Victorian", w: 138, painted: true, wall: "M48 58H122V120H48ZM18 42H50V120H18Z", roof: "M42 62L85 16L128 62ZM11 45L34 4L57 45Z",
    front: <><path class="f-wall" d="M60 60L85 33L110 60Z" />{trim("M42 62H128V65A4.3 4.3 0 0 1 119.4 65A4.3 4.3 0 0 1 110.8 65A4.3 4.3 0 0 1 102.2 65A4.3 4.3 0 0 1 93.6 65A4.3 4.3 0 0 1 85 65A4.3 4.3 0 0 1 76.4 65A4.3 4.3 0 0 1 67.8 65A4.3 4.3 0 0 1 59.2 65A4.3 4.3 0 0 1 50.6 65H42ZM14 76H54V79H14Z")}{line("M34 4V-8")}<circle class="f-knob" cx="34" cy="-8" r="2.4" /><circle class="f-round" cx="85" cy="51" r="6" />{trim("M52 86H126V89H52ZM54 89H57V120H54ZM86 89H89V120H86ZM121 89H124V120H121Z")}</>,
    door: { x: 61, y: 96 }, panes: [[96, 95, 17, 18, "arch"], [26, 88, 16, 22, "arch"], [26, 50, 16, 20, "arch"], [64, 70, 12, 14], [95, 70, 12, 14]] },
  colonial: { label: "Colonial", w: 158, painted: true, wall: "M20 54H138V120H20Z", roof: "M12 57L27 28H131L146 57Z", chimney: [30, 12], behind: <path class="f-chimney" d="M116 60V12H128V60Z" />,
    front: <><path class="f-trim" d="M61 92L79 81L97 92ZM64 92H68V120H64ZM90 92H94V120H90Z" />{trim("M20 54H138V58H20Z")}</>, door: { x: 69, square: true }, panes: [[30, 92, 14, 17, "shutters"], [114, 92, 14, 17, "shutters"], [72, 64, 14, 14, "shutters"], [30, 64, 14, 16, "shutters"], [114, 64, 14, 16, "shutters"]] },
  a_frame: { label: "A-frame", w: 140, wall: "M24 118L70 18L116 118Z", chimney: [90, 24, 7], front: <>{edge("M14 119L70 8L126 119")}<path class="f-wood" d="M24 78H45L42 82H22ZM40 78H100V81H40Z" />{line("M70 20V44")}</>, door: { x: 60, y: 94 }, panes: [[84, 90, 16, 20, "glass"], [40, 90, 16, 20, "glass"], [56, 50, 28, 22, "glass"]], plant: "pine" },
  craftsman: { label: "Craftsman", w: 172, painted: true, wall: "M20 72H152V120H20Z", roof: "M4 76L86 30L168 76Z", chimney: [126, 26, 14],
    front: <><path class="f-wall" d="M36 75L86 46L136 75Z" />{trim("M14 76H158V81H14Z")}<path class="f-trim" d="M23 81H33L36 100H20ZM139 81H149L152 100H136Z" /><path class="f-brick" d="M18 100H38V120H18ZM134 100H154V120H134Z" /></>, door: { x: 76, square: true }, panes: [[104, 88, 24, 20], [44, 88, 24, 20], [80, 56, 12, 13], [66, 60, 10, 9], [96, 60, 10, 9]] },
  farmhouse: { label: "Farmhouse", w: 166, wall: "M80 66H148V120H80ZM22 58L51 24L80 58V120H22Z", roof: "M78 68L84 42H144L156 68Z", chimney: [124, 26],
    front: <><path class="f-wall" d="M22 58L51 24L80 58V120H22Z" />{line("M31 52V120M71 52V120M41 42V56M61 42V56M51 82V88M90 70V82M142 70V82")}{edge("M16 64L51 22L86 64")}<path class="f-roof" d="M84 85H156V87H84Z" />{trim("M117 88H120V120H117ZM150 88H153V120H150Z")}</>, door: { x: 90 }, panes: [[36, 92, 30, 18], [42, 60, 18, 19], [126, 92, 18, 18], [100, 70, 11, 11], [122, 70, 11, 11]] },
  tudor: { label: "Tudor", w: 152, wall: "M24 58H134V120H24Z", roof: "M14 64L34 22H124L142 64Z", chimney: [104, 4, 16],
    front: <><path class="f-wall" d="M28 64L55 22L82 64V120H28Z" /><path class="f-brick" d="M28 98H134V120H28Z" /><path class="f-timber" d="M28 82H134M28 98H134M41 98V48M69 98V48M41 48H69M55 48V24M96 82V68M122 82V68M96 98L109 82L122 98" />{edge("M20 74L55 16L90 74")}</>, door: { x: 88, y: 96 }, panes: [[42, 102, 26, 13, "glass"], [47, 56, 16, 19, "glass"], [102, 67, 14, 12, "glass"], [115, 102, 14, 12, "glass"]] },
  spanish: { label: "Spanish", w: 164, wall: "M20 64H144V120H20Z", roof: "M58 66L70 48H138L154 66Z", chimney: [120, 34],
    front: <><path class="f-wall" d="M22 46H64V120H22Z" /><path class="f-roof" d="M15 48L43 28L71 48Z" />{trim("M58 68A6 5 0 0 0 70 68A6 5 0 0 0 82 68A6 5 0 0 0 94 68A6 5 0 0 0 106 68A6 5 0 0 0 118 68A6 5 0 0 0 130 68A6 5 0 0 0 142 68A6 5 0 0 0 154 68Z")}<path class="f-shade" d="M74 120V96A9 9 0 0 1 92 96V120ZM98 120V96A9 9 0 0 1 116 96V120Z" /></>, door: { x: 33, y: 94 }, panes: [[122, 88, 16, 22, "arch"], [35, 56, 16, 20, "arch"], [77, 92, 12, 20, "arch"], [101, 92, 12, 20, "arch"]], plant: "cypress" },
  townhouse: { label: "Townhouse", w: 104, painted: true, wall: "M18 24H86V120H18Z", roof: "M12 14H92V24H12Z", chimney: [66, 2],
    front: <>{trim("M18 26H86V29H18ZM18 56H86V58H18ZM18 85H86V87H18Z")}{line("M22 24V29M32 24V29M42 24V29M52 24V29M62 24V29M72 24V29M82 24V29")}<path class="f-stone" d="M54 114H84V120H54Z" /></>, door: { x: 59, y: 97 }, panes: [[26, 93, 20, 18], [26, 63, 16, 18], [62, 63, 16, 18], [26, 34, 16, 18], [62, 34, 16, 18]], boxes: true },
  building: { label: "City building", w: 124, painted: true, wall: "M16 28H108V120H16Z", roof: "M12 22H112V28H12Z", behind: <><path class="f-line" d="M72 24L75 10M92 24L89 10" /><path class="f-wood" d="M71 -4H93V12H71Z" /><path class="f-roof" d="M70 -4L82 -11L94 -4Z" /></>,
    front: <>{trim("M16 60H108V62H16ZM16 91H108V93H16Z")}<path class="f-roof" d="M46 95H78V97H46Z" /></>, door: { x: 52, y: 100, square: true }, panes: [[22, 97, 22, 16, "glass"], [80, 97, 22, 16, "glass"], [22, 66, 22, 19], [51, 66, 22, 19], [80, 66, 22, 19], [22, 35, 22, 19], [51, 35, 22, 19], [80, 35, 22, 19]] },
  cabin: { label: "Cabin", w: 156, wall: "M26 68H130V120H26Z", roof: "M12 74L78 24L144 74Z", chimney: [106, 20, 16],
    front: <><path class="f-wood" d="M26 76H130V120H26ZM46 74L78 50L110 74Z" />{line("M26 84H130M26 93H130M26 102H130M26 111H130M53 69H103")}<path class="f-wood log" d="M20 76H28V120H20ZM128 76H136V120H128Z" /></>, door: { x: 68, y: 96, square: true }, panes: [[100, 86, 20, 18], [36, 86, 20, 18], [71, 54, 14, 13]], plant: "pine" },
  beach: { label: "Beach house", w: 160, painted: true, wall: "M28 46H124V92H28Z", roof: "M18 50L44 20H108L134 50Z",
    front: <><path class="f-wood" d="M32 92H37V120H32ZM68 92H73V120H68ZM115 92H120V120H115ZM18 90H134V94H18ZM80 94H86L112 120H104Z" />{line("M28 56H124M28 64H124M28 72H124M28 80H124")}{trim("M18 77H58V79.5H18ZM100 77H134V79.5H100ZM18 78H20.5V91H18ZM28 78H30V91H28ZM38 78H40V91H38ZM48 78H50V91H48ZM56 78H58V91H56ZM100 78H102V91H100ZM111 78H113V91H111ZM122 78H124V91H122ZM131.5 78H134V91H131.5Z")}<circle class="f-round" cx="76" cy="36" r="6.5" /></>, door: { x: 68, y: 64 }, panes: [[100, 56, 18, 17], [34, 56, 20, 17]], plant: "palm" },
}
export const STYLES = Object.keys(HOUSES) as HouseStyle[]

function Window({ at: [x, y, w, h, look = "cross"], on, box }: { at: Pane; on: boolean; box: boolean }) {
  return <g class={on ? "f-window on" : "f-window"}>
    {look === "arch" ? <path class="f-glass" d={`M${x} ${y + h}V${y + w / 2}A${w / 2} ${w / 2} 0 0 1 ${x + w} ${y + w / 2}V${y + h}Z`} /> : <rect class="f-glass" x={x} y={y} width={w} height={h} rx={look === "glass" ? 1 : 3} />}
    <path class="f-bars" d={look === "glass" ? `M${x + w / 2} ${y}V${y + h}` : `M${x + w / 2} ${y}V${y + h}M${x} ${y + h / 2}H${x + w}`} />
    {look === "shutters" && <path class="f-shut" d={`M${x - 6.5} ${y - 0.5}h4v${h + 1}h-4ZM${x + w + 2.5} ${y - 0.5}h4v${h + 1}h-4Z`} />}
    {box && <g class="f-box"><circle cx={x + 3} cy={y + h + 2} r="2.7" /><circle class="other" cx={x + w / 2} cy={y + h + 1.4} r="2.7" /><circle cx={x + w - 3} cy={y + h + 2} r="2.7" /><rect x={x - 2} y={y + h + 3} width={w + 4} height="4.5" rx="1.6" /></g>}
  </g>
}
function Plants({ kind, w }: { kind: Design["plant"]; w: number }) {
  const bush = <g class="f-bush"><circle cx="13" cy="113" r="8" /><circle cx="22" cy="115" r="6" /><circle cx={w - 12} cy="114" r="7" /></g>
  if (kind === "pine") return <><path class="f-trunk" d="M12 121V108" /><path class="f-pine" d="M12 62L24 86H0ZM12 76L27 104H-3ZM12 92L29 113H-5Z" /><g class="f-bush"><circle cx={w - 11} cy="114" r="7" /></g></>
  if (kind === "palm") return <><path class="f-trunk" d={`M${w - 11} 121Q${w - 8} 94 ${w - 14} 72`} /><path class="f-palm" d={`M${w - 14} 72q-10 -9 -20 0M${w - 14} 72q-6 -13 -15 -12M${w - 14} 72q4 -13 13 -11M${w - 14} 72q10 -7 14 3M${w - 14} 72q-6 3 -9 13`} /><g class="f-bush"><circle cx="12" cy="115" r="6" /></g></>
  if (kind === "cypress") return <><path class="f-pine" d={`M9 121Q-3 92 9 58Q21 92 9 121ZM${w - 9} 121Q${w - 19} 98 ${w - 9} 74Q${w + 1} 98 ${w - 9} 121Z`} /></>
  return kind === "none" ? null : bush
}
const Smoke = ({ x, y }: { x: number; y: number }) => <g class="f-smoke"><circle cx={x} cy={y - 5} r="3" /><circle cx={x + 4} cy={y - 12} r="4" /><circle cx={x + 1} cy={y - 21} r="5" /></g>
const Drawing = ({ w, class: c, color, children }: { w: number; class: string; color?: string; children: ComponentChildren }) => <svg class={`facade ${c}`} viewBox={`0 -14 ${w} 136`} {...(color && { style: { "--house": color } })} aria-hidden>{children}</svg>

/** `sketch` until the contract is signed: a house you can see through. */
export function Facade({ house, color, lights, sketch }: { house: HouseStyle; color: string; lights: number; sketch: boolean }) {
  const h = HOUSES[house], { x: dx, y: dy = 94, square } = h.door, [cx, cy, cw = 12] = h.chimney ?? []
  return <Drawing w={h.w} class={`${sketch ? "sketch" : ""} ${h.painted ? "painted" : ""}`} color={color}>
    {!sketch && <Plants kind={h.plant} w={h.w} />}{h.behind}
    {cx !== undefined && cy !== undefined && <><path class="f-chimney" d={`M${cx} 62V${cy}H${cx + cw}V62Z`} />{!sketch && <Smoke x={cx + cw / 2} y={cy} />}</>}
    <path class="f-wall" d={h.wall} />{h.roof && <path class="f-roof" d={h.roof} />}{h.front}
    {h.panes.map((p, i) => <Window key={p.join()} at={p} on={i < lights} box={h.boxes === true && !sketch && p[1] > 78 && p[4] !== "shutters"} />)}
    <Door x={dx} y={dy} foot={house === "beach" ? 90 : house === "townhouse" ? 114 : 120} square={square === true} />
  </Drawing>
}
const Door = ({ x, y, foot, square }: { x: number; y: number; foot: number; square: boolean }) => <>
  <path class="f-door" d={square ? `M${x} ${foot}V${y - 6}H${x + 20}V${foot}Z` : `M${x} ${foot}V${y}A10 10 0 0 1 ${x + 20} ${y}V${foot}Z`} /><circle class="f-knob" cx={x + 15.5} cy={foot - 15 + (y - 94) / 3} r="1.7" /></>

/** Your own place. */
export function Shop({ name, lights }: { name: string; lights: number }) {
  const sign = fit(name, 112, 13.5, 9.5, 660)
  return <Drawing w={150} class="shop">
    <path class="f-wall" d="M14 38H136V120H14Z" /><path class="f-roof" d="M12 36H138V41H12Z" />
    <text x="75" y="58" text-anchor="middle" style={{ fontSize: `${sign.size}px` }}>{sign.text}</text>
    <Window at={[24, 84, 58, 26]} on={lights > 0} box={false} />
    <path class="f-door" d="M100 120V92A11 11 0 0 1 122 92V120Z" /><circle class="f-knob" cx="117" cy="105" r="1.7" />
    <path class="f-awning" d="M14 65H92V74A6.5 6.5 0 0 1 79 74A6.5 6.5 0 0 1 66 74A6.5 6.5 0 0 1 53 74A6.5 6.5 0 0 1 40 74A6.5 6.5 0 0 1 27 74A6.5 6.5 0 0 1 14 74Z" />
    <g class="f-bush"><circle cx="8" cy="114" r="7" /><circle cx="140" cy="113" r="8" /></g>
  </Drawing>
}

export const Lot = () => <Drawing w={110} class="lot"><path d="M55 118V74M27 38H83V74H27Z" /><path d="M55 47V65M46 56H64" /></Drawing>
