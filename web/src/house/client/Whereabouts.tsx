// Where everything is, room by room: what it looks like, what's happening to it, and how far along it is.
import { HOW_FAR, whereIs } from "../../outside/client/words.ts"
import { Art } from "../Drawn.tsx"
import type { Seen, SeenRoom } from "./picture.ts"

export function Whereabouts({ rooms }: { rooms: SeenRoom[] }) {
  // What they're being asked about is already on the page, with its question.
  const known = rooms.map((r) => ({ ...r, pieces: r.pieces.filter((p) => !p.line) })).filter((r) => r.pieces.length > 0)
  if (known.length === 0) return null
  return <section class="where" aria-label="Where everything is"><h2>Where everything is</h2>
    {known.map((r) => <section key={r.id} aria-label={r.name} data-room={r.name}><h3>{r.name}</h3><ul>{r.pieces.map((p) => <Row key={p.id} p={p} />)}</ul></section>)}</section>
}
function Row({ p }: { p: Seen }) {
  const far = HOW_FAR[p.item!.step]
  return <li class="where-row"><Art name={p.name} color={p.color} image={p.image} stage={p.stage} />
    <div><b>{p.name}{p.qty > 1 && ` × ${p.qty}`}</b><span>{whereIs(p.item!)}</span><i class="where-line" aria-hidden>{[1, 2, 3, 4, 5, 6].map((n) => <i key={n} class={n <= far ? "on" : ""} />)}</i></div></li>
}
