import type { PortalHome, PortalItem } from "../../api/types.ts"
import { Swatch } from "../../ui/index.tsx"
import { HOW_FAR, longDay, whereIs } from "./words.ts"

function Row({ i, file }: { i: PortalItem; file: (id: string) => string }) {
  return <li class={`where ${i.step}`}>
    <Swatch color={i.color} {...(i.image && { src: file(i.image) })} />
    <div><b>{i.name}{i.qty > 1 && <span> × {i.qty}</span>}</b><p>{whereIs(i)}</p>
      <div class="where-bar" aria-hidden>{Array.from({ length: 6 }, (_, n) => <i key={n} class={n < HOW_FAR[i.step] ? "on" : ""} />)}</div></div>
  </li>
}

export function Whereabouts({ home, file }: { home: PortalHome; file: (id: string) => string }) {
  const items = home.items.filter((i) => i.step !== "choosing"), rooms = [...new Set(items.map((i) => i.room))]
  if (items.length === 0) return null
  return <section class="whereabouts"><h2>Where everything is</h2>
    {home.install_date && <p class="whereabouts-day">Install day is {longDay(home.install_date)}.</p>}
    {rooms.map((room) => <section key={room}><h3>{room}</h3><ul>{items.filter((i) => i.room === room).map((i) => <Row key={i.name} i={i} file={file} />)}</ul></section>)}
  </section>
}
