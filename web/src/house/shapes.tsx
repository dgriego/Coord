// Every piece, drawn from its name at its real size in inches. `b` is the body and takes the piece's
// color, `d` is a line on it, `k` is metal, wood or whatever holds it up.
import type { ComponentChildren } from "preact"

type Place = "floor" | "front" | "tall" | "wall" | "ceiling" | "rug"
export interface Shape { w: number; h: number; place: Place; draw: ComponentChildren }

const R = (x: number, y: number, w: number, h: number, r = 0, c = "b") => <rect class={c} x={x} y={y} width={w} height={h} rx={r} />
const P = (d: string, c = "b") => <path class={c} d={d} />
const C = (x: number, y: number, r: number, c = "b") => <circle class={c} cx={x} cy={y} r={r} />
const s = (w: number, h: number, place: Place, draw: ComponentChildren): Shape => ({ w, h, place, draw })

const lampTop = (w: number) => <>{P(`M${w * 0.2} 0H${w * 0.8}L${w} 13H0Z`)}</>
const KINDS: [RegExp, Shape][] = [
  [/floor lamp/, s(18, 62, "tall", <>{P("M9 13V60M3 61H15", "k")}{lampTop(18)}</>)],
  [/lamp/, s(19, 49, "floor", <>{P("M0 27.5H19M9.5 28V48M4 48.5H15", "k")}{P("M9.5 12V15", "k")}{P("M5 27C3 20 6 15 9.5 15S16 20 14 27Z")}{lampTop(19)}</>)],
  [/chandelier/, s(60, 34, "ceiling", <>{P("M30 0V18M4 22V18H56V22", "k")}{[4, 17, 30, 43, 56].map((x) => <ellipse key={x} class="b" cx={x} cy="27" rx="4" ry="5.5" />)}</>)],
  [/pendant/, s(13, 36, "ceiling", <>{P("M6.5 0V22", "k")}{P("M0 35C0 26 3 22 6.5 22S13 26 13 35Z")}</>)],
  [/cart/, s(30, 34, "floor", <>{P("M2 0V30M28 0V30", "k")}{R(1, 6, 28, 3, 1)}{R(1, 22, 28, 3, 1)}{P("M7 6V0H10V6M14 6V-2H17V6", "d")}{C(4, 32, 2, "k")}{C(26, 32, 2, "k")}</>)],
  [/picture light/, s(20, 7, "wall", <>{P("M10 7V3", "k")}{R(0, 0, 20, 4, 2)}</>)],
  [/sconce|wall light/, s(9, 17, "wall", <>{C(4.5, 13, 2.6, "k")}{P("M4.5 13V8", "k")}{P("M2 0H7L9 9H0Z")}</>)],
  [/mirror/, s(27, 35, "wall", <>{P("M0 35V13.5A13.5 13.5 0 0 1 27 13.5V35Z")}{P("M6 26L17 12M11 29L21 16", "d")}</>)],
  [/drap|curtain/, s(46, 95, "tall", <>{P("M0 1H46", "k")}{P("M1 2H15C13 38 16 66 14 95H1ZM45 2H31C33 38 30 66 32 95H45Z")}{P("M5 3V94M10 3C9 48 11 66 10 94M41 3V94M36 3C37 48 35 66 36 94", "d")}</>)],
  [/shade|blind|shutter/, s(32, 35, "wall", <>{R(0, 0, 32, 35, 0, "g")}{R(-1, 0, 34, 20)}{P("M-1 7H33M-1 13.5H33", "d")}</>)],
  [/tile|zellige/, s(32, 32, "wall", <>{R(0, 0, 32, 32)}{P("M0 8H32M0 16H32M0 24H32M8 0V8M24 0V8M16 8V16M8 16V24M24 16V24M16 24V32", "d")}</>)],
  [/wallcover|wallpaper|grasscloth|paint/, s(24, 34, "wall", <>{P("M0 0H24V29C24 33 18 33 18 29V34H0Z")}{P("M4 3V33M9 3V33M14 3V33", "d")}</>)],
  [/slab|marble|counter ?top|quartz/, s(40, 28, "wall", <>{R(0, 0, 40, 28)}{P("M0 20C10 12 14 22 24 10S36 6 40 2M4 28C12 22 20 26 30 16", "d")}</>)],
  [/faucet|tap/, s(14, 15, "wall", <>{P("M5 15V6C5 -1 13 -1 13 6V8H10V6C10 3 8 3 8 6V15Z")}{P("M1 9H5", "k")}</>)],
  [/pull|knob|handle|hardware/, s(22, 7, "wall", <>{P("M2 7V2H20V7H17V4.5H5V7Z")}</>)],
  [/towel/, s(22, 26, "wall", <>{P("M-1 2H23", "k")}{R(2, 1, 18, 25, 1)}{P("M2 20H20M2 22H20", "d")}</>)],
  [/\bart\b|print|painting|photograph/, s(30, 24, "wall", <>{R(0, 0, 30, 24)}{R(3.5, 3.5, 23, 17, 0, "d")}</>)],
  [/rug|carpet|runner/, s(104, 9, "rug", <>{P("M10 0H94L104 9H0Z")}{P("M15 2H89L96 7H8Z", "d")}</>)],
  [/headboard/, s(62, 46, "floor", <>{P("M0 46V8Q0 0 8 0H54Q62 0 62 8V46Z")}{P("M15 1V46M31 0V46M47 1V46", "d")}</>)],
  [/daybed/, s(78, 32, "floor", <>{P("M2 32V0M76 32V0", "k")}{P("M0 4Q4 0 8 4V18H70V4Q74 0 78 4V26H0Z")}{P("M8 18H70", "d")}</>)],
  [/\bbed\b/, s(72, 46, "floor", <>{P("M4 40V3Q4 0 8 0H64Q68 0 68 3V40Z")}{P("M20 0V20M36 0V20M52 0V20", "d")}{R(11, 14, 22, 10, 4, "g")}{R(39, 14, 22, 10, 4, "g")}{P("M2 44V26Q2 21 8 21H64Q70 21 70 26V44Z")}{P("M2 30H70", "d")}</>)],
  [/nightstand|bedside/, s(24, 25, "floor", <>{P("M3 20V25M21 20V25", "k")}{R(0, 0, 24, 21, 1)}{P("M0 10.5H24M10 5.5H14M10 15.5H14", "d")}</>)],
  [/sofa|sectional|settee|loveseat/, s(92, 32, "floor", <>{P("M8 28V32M84 28V32", "k")}{P("M8 0H84Q88 0 88 4V20H4V4Q4 0 8 0Z")}{P("M0 10Q0 8 3 8H7Q10 8 10 11V18H82V11Q82 8 85 8H89Q92 8 92 10V28H0Z")}{P("M46 1V18M10 18H82M46 18V28M10 11V28M82 11V28", "d")}</>)],
  [/coffee table|cocktail table/, s(52, 16, "front", <>{P("M6 5L4 16H12L13 5M46 5L48 16H40L39 5", "b")}{R(0, 0, 52, 5, 1.5)}</>)],
  [/side table|end table|accent table/, s(20, 23, "front", <>{P("M10 3V22M4 23H16", "k")}{R(0, 0, 20, 4, 2)}</>)],
  [/dining table|\btable\b|desk\b(?! chair)/, s(76, 30, "floor", <>{P("M7 4L4 30H8L12 4M69 4L72 30H68L64 4", "k")}{R(0, 0, 76, 4, 1)}</>)],
  [/desk chair|office chair/, s(24, 37, "floor", <>{P("M12 22V33M4 36L12 33L20 36", "k")}{R(4, 0, 16, 18, 4)}{R(2, 18, 20, 5, 2.5)}</>)],
  [/lounge|armchair|club chair|accent chair/, s(32, 32, "floor", <>{P("M5 28L3 32M27 28L29 32", "k")}{P("M5 3Q5 0 9 0H23Q27 0 27 3V20H5Z")}{P("M0 13Q0 11 3 11T7 14V19H25V14Q25 11 29 11T32 13V28H0Z")}{P("M7 19H25V28M7 19V28", "d")}</>)],
  [/stool/, s(17, 31, "front", <>{P("M3 11L0 31M14 11L17 31M2 23H15", "k")}{P("M1 0H16V8Q16 11 13 11H4Q1 11 1 8Z")}</>)],
  [/chair/, s(20, 34, "floor", <>{P("M3 20V34M17 20V34", "k")}{P("M2 0H18V13H2Z")}{P("M3 13V18M17 13V18", "k")}{R(1, 17, 18, 4, 1.5)}{P("M7 0V13M13 0V13", "d")}</>)],
  [/ottoman|pouf/, s(27, 17, "front", <>{P("M4 14V17M23 14V17", "k")}{R(0, 0, 27, 15, 5)}{P("M0 6H27", "d")}</>)],
  [/bench/, s(48, 18, "front", <>{P("M5 7V18M43 7V18", "k")}{R(0, 0, 48, 8, 3)}{P("M16 0V8M32 0V8", "d")}</>)],
  [/console|credenza|sideboard|dresser|buffet/, s(58, 31, "floor", <>{P("M4 26V31M54 26V31", "k")}{R(0, 0, 58, 27, 1)}{P("M19 2V27M39 2V27M15 12V16M43 12V16", "d")}</>)],
  [/vanity|cabinet/, s(48, 34, "floor", <>{R(1, 4, 46, 30, 0)}{R(0, 0, 48, 4, 1, "g")}{P("M24 6V34M20 15V21M28 15V21", "d")}</>)],
  [/bookcase|shelf|shelving|étagère/, s(36, 78, "tall", <>{R(0, 0, 36, 78, 1)}{P("M2 18H34M2 36H34M2 54H34M7 6V18M11 4V18M15 7V18M22 26V36M26 24V36M30 27V36M8 44V54M12 42V54", "d")}</>)],
  [/planter|plant|tree/, s(24, 50, "tall", <>{P("M12 34C12 24 11 18 12 6M12 26C6 24 3 18 2 11M12 22C18 20 21 14 22 8M12 16C9 12 8 6 9 1", "leaf")}{P("M4 33H20L17.5 50H6.5Z")}</>)],
  [/pillow|cushion/, s(20, 17, "front", <>{P("M1 2Q10 4 19 1Q17 9 19 17Q10 14 1 17Q3 9 1 2Z")}{P("M5 5Q10 8 15 5", "d")}</>)],
  [/throw|blanket|bedding|linen/, s(24, 14, "front", <>{R(0, 7, 24, 7, 3)}{R(1, 0, 22, 7.5, 3)}{P("M4 14V16M9 14V16M14 14V16M19 14V16", "d")}</>)],
]
/** Something we have no drawing for arrives in a box. */
const BOX = s(24, 22, "floor", <>{R(0, 0, 24, 22, 1)}{P("M0 6H24M9 0V6L12 9L15 6V0", "d")}</>)
export const shapeFor = (name: string): Shape => KINDS.find(([re]) => re.test(name.toLowerCase()))?.[1] ?? BOX
