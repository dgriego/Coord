// The picture: one house, cut open. Walking into a room moves the camera, never the page.
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "preact/hooks"
import { cx, plural } from "../ui/index.tsx"
import type { RefObject } from "preact"
import { best, type Box, type Drawn, type HousePlan, type Placed } from "./plan.ts"
import { type Piece, type PlanRoom, type Stage, wordFor } from "./stage.ts"

const still = matchMedia("(prefers-reduced-motion: reduce)")

/** Fabrics and photos fill the shape itself. Fetched by hand so they work wherever the app runs. */
const pictures = new Map<string, Promise<string>>()
function usePictures(urls: string[]): Record<string, string> {
  const [ready, setReady] = useState<Record<string, string>>({})
  const key = urls.join()
  useEffect(() => {
    let on = true
    for (const url of urls) {
      const made = pictures.get(url) ?? fetch(url).then((r) => (r.ok ? r.blob() : Promise.reject(new Error("no picture")))).then((b) => URL.createObjectURL(b))
      pictures.set(url, made)
      made.then((src) => { if (on) setReady((x) => ({ ...x, [url]: src })) }, () => pictures.delete(url))
    }
    return () => { on = false }
  }, [key])
  return ready
}

/** Glides from where the camera is to where it should be. */
function useCamera(to: Box): Box {
  const [at, setAt] = useState(to), now = useRef(to)
  useLayoutEffect(() => {
    const from = now.current
    if (still.matches || (from.x === to.x && from.y === to.y && from.w === to.w && from.h === to.h)) { now.current = to; setAt(to); return }
    const began = performance.now()
    let frame = 0
    const step = (t: number): void => {
      const k = Math.min(1, (t - began) / 520), e = 1 - (1 - k) ** 4
      const mix = (a: number, b: number): number => a + (b - a) * e
      now.current = { x: mix(from.x, to.x), y: mix(from.y, to.y), w: mix(from.w, to.w), h: mix(from.h, to.h) }
      setAt(now.current)
      if (k < 1) frame = requestAnimationFrame(step)
    }
    frame = requestAnimationFrame(step)
    return () => cancelAnimationFrame(frame)
  }, [to.x, to.y, to.w, to.h])
  return at
}

function useSize(): [RefObject<HTMLDivElement | null>, { w: number; h: number }] {
  const ref = useRef<HTMLDivElement>(null), [size, setSize] = useState({ w: innerWidth, h: innerHeight * 0.5 })
  useLayoutEffect(() => {
    const watch = new ResizeObserver(([e]) => { const { width: w, height: h } = e!.contentRect; if (w > 1 && h > 1) setSize({ w, h }) })
    watch.observe(ref.current!)
    return () => watch.disconnect()
  }, [])
  return [ref, size]
}

interface SceneProps {
  rooms: PlanRoom[]
  color: string
  name: string
  /** Where the camera stands. */
  room?: string | undefined
  piece?: string | undefined
  /** Everything else steps back. */
  only?: Stage | "lit" | null
  hover?: string | null
  onHover?: (id: string | null) => void
  onRoom?: (id: string) => void
  onPiece?: (p: Piece) => void
}
export function Scene({ rooms, color, name, room, piece, only, hover, onHover, onRoom, onPiece }: SceneProps) {
  const [ref, size] = useSize()
  const phone = size.w < 620
  const shape = Math.round((size.w / size.h) * 10) / 10
  const plan = useMemo(() => best(rooms, shape), [rooms, shape])
  const pics = usePictures([...new Set(rooms.flatMap((r) => r.pieces.flatMap((p) => (p.image && p.stage !== "idea" && p.stage !== "asked" ? [p.image] : []))))])
  const here = plan.rooms.find((r) => r.room.id === room), focus = here?.placed.find((p) => p.piece.id === piece)
  const cam = useCamera(useMemo(() => frameFor(plan, size, here, focus), [plan, size.w, size.h, here, focus]))
  const u = cam.w / size.w
  const sees = (p: Piece): boolean => (piece ? p.id === piece : !only || (only === "lit" ? p.lit : p.stage === only))
  return <div class="scene" ref={ref}>
    <svg viewBox={`${cam.x} ${cam.y} ${cam.w} ${cam.h}`} style={{ "--u": u, "--house": color }} role="group" aria-label={name}>
      <defs>
        <pattern id="asked" width="5" height="5" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><rect width="5" height="5" fill="#f6f1e4" /><path d="M0 0V5" stroke="#23262b" stroke-width=".9" opacity=".34" /></pattern>
        <radialGradient id="glow" cx=".5" cy=".12" r=".95"><stop offset="0" stop-color="#ffe6a0" /><stop offset=".55" stop-color="#fbeac6" /><stop offset="1" stop-color="#f3e4c8" /></radialGradient>
        {Object.entries(pics).map(([url, src]) => <pattern key={url} id={`pic-${ident(url)}`} width="1" height="1" patternContentUnits="objectBoundingBox"><image href={src} width="1" height="1" preserveAspectRatio="xMidYMid slice" /></pattern>)}
      </defs>
      <rect class="earth" x={-4000} y="0" width="9000" height="4000" />
      <Roof plan={plan} />
      <rect class="walls" x="0" y={-plan.h} width={plan.w} height={plan.h} rx="4" />
      {plan.rooms.map((r) => <RoomView key={r.room.id} r={r} u={u} small={phone} open={room === r.room.id} asleep={room !== undefined && room !== r.room.id} sees={sees} pics={pics} hover={hover ?? null} onHover={onHover} onRoom={onRoom} onPiece={onPiece} />)}
    </svg>
  </div>
}
const ident = (url: string): string => url.replace(/\W/g, "")

/** The part of the drawing to show, shaped like the space there is for it. */
function frameFor(plan: HousePlan, size: { w: number; h: number }, room?: Drawn, piece?: Placed): Box {
  const shape = size.w / size.h
  const target: Box = piece ? { x: piece.x - piece.w * 0.5 - 14, y: piece.y - 22, w: piece.w * 2 + 28, h: piece.h + 40 }
    : room ? { x: room.x - 10, y: room.y - 6, w: room.w + 20, h: room.h + 12 }
      : { x: -70, y: -plan.h - plan.peak - 34, w: plan.w + 132, h: plan.h + plan.peak + 34 }
  // Never so close that a lamp becomes wallpaper.
  const least = piece ? 120 : 0
  const h = Math.max(target.h, target.w / shape, least), w = h * shape
  const foot = target.y + target.h
  // Looking at something, the floor it stands on is the bottom of the picture.
  const low = room ? room.y + room.h + 6 : 0
  return { x: target.x + target.w / 2 - w / 2, y: Math.min(low - h, piece ? target.y - (h - target.h) / 2 : foot - h), w, h }
}

/** A big friendly roof, a chimney, and a garden to stand in. */
function Roof({ plan: { w, h, peak } }: { plan: HousePlan }) {
  const chimney = w * 0.7, ridge = w * 0.24
  return <><g class="garden"><path d="M-36 0V-46" /><circle cx="-36" cy="-66" r="26" /><circle cx="-50" cy="-48" r="15" /><circle cx="-21" cy="-47" r="14" /><circle cx={w + 20} cy="-11" r="13" /><circle cx={w + 38} cy="-15" r="18" /></g>
    <g class="roof"><path class="stack" d={`M${chimney} ${-h - 4}V${-h - peak - 16}H${chimney + 20}V${-h - 4}Z`} /><path d={`M-14 ${-h - 4}L${ridge} ${-h - peak}H${w - ridge}L${w + 14} ${-h - 4}Z`} /><rect class="attic" x={w / 2 - 15} y={-h - peak * 0.78} width="30" height={peak * 0.5} rx="4" /><path class="bars" d={`M${w / 2} ${-h - peak * 0.78}v${peak * 0.5}M${w / 2 - 15} ${-h - peak * 0.53}h30`} /></g></>
}

interface RoomProps { r: Drawn; u: number; small: boolean; open: boolean; asleep: boolean; sees: (p: Piece) => boolean; pics: Record<string, string>; hover: string | null; onHover: SceneProps["onHover"]; onRoom: SceneProps["onRoom"]; onPiece: SceneProps["onPiece"] }
function RoomView({ r, u: px, small, open, asleep, sees, pics, hover, onHover, onRoom, onPiece }: RoomProps) {
  const u = small ? px * 0.86 : px, { room, x, y, w, h, placed } = r, floor = y + h - 15
  const press = (run: () => void) => ({ onClick: run, onKeyDown: (e: KeyboardEvent) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); run() } } })
  const tag = Math.min(w - 10 * u, (room.name.length * 6.6 + 18) * u)
  const real = room.pieces.filter((p) => p.stage === "here" || p.stage === "in").length
  const says = `${room.name}, ${plural(room.pieces.length, "piece")}, ${real} here${room.lit ? ", needs you" : ""}`
  const enter = onRoom && !open ? { role: "button" as const, tabindex: 0, "aria-label": says, ...press(() => onRoom(room.id)) } : { role: "group" as const, "aria-label": says }
  return <g class={cx("cell", room.lit && "lit", open && "open", asleep && "asleep")} {...enter}>
    <rect class="cell-wall" x={x} y={y} width={w} height={h} rx="3" />
    <rect class="cell-floor" x={x} y={floor} width={w} height="15" />
    {placed.map((p) => {
      const { piece: k } = p, on = onPiece && open
      const act = on ? { role: "button" as const, tabindex: 0, "aria-label": `${k.name}. ${wordFor(k.stage)}${k.lit ? ", needs you" : ""}`, ...press(() => onPiece(k)), onPointerEnter: (e: PointerEvent) => { if (e.pointerType === "mouse") onHover?.(k.id) }, onPointerLeave: () => onHover?.(null) } : {}
      const fill = k.image && pics[k.image] ? `url(#pic-${ident(k.image)})` : k.color
      return <g key={k.id} class={cx("piece", k.stage, !sees(k) && "dim", hover === k.id && "hover")} style={{ "--c": k.color, "--f": fill }} {...act}>
        <title>{k.name}</title>
        {/* A lamp is a small thing to hit. */}
        {on && <rect class="hit" x={p.x - 3} y={p.y - 3} width={p.w + 6} height={p.h + 6} />}
        {Array.from({ length: p.copies }, (_, i) => <g key={i} transform={`translate(${p.x + i * (p.shape.w + 5)} ${p.y})${p.shape.place === "rug" ? ` scale(${p.w / p.shape.w} 1)` : ""}`}>{p.shape.draw}</g>)}
        {k.lit && !asleep && sees(k) && <circle class="bulb" cx={p.x + p.w / 2} cy={p.y - 7 * u} r={4.5 * u} />}
      </g>
    })}
    {!open && <><rect class="cell-tag" x={x + 5 * u} y={y + 5 * u} width={tag} height={20 * u} rx={10 * u} /><text class="cell-name" style={{ "--u": u }} x={x + 14 * u} y={y + 19 * u} textLength={Math.max(1, tag - 18 * u)} lengthAdjust="spacingAndGlyphs">{room.name}</text></>}
    {open && placed.length === 0 && <text class="cell-empty" text-anchor="middle" x={x + w / 2} y={y + h / 2}>Nothing here yet</text>}
  </g>
}
