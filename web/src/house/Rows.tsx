// The same pieces as the picture, as words. Everything the picture can do, this can do.
import type { ComponentChildren } from "preact"
import type { Hub, Item } from "../api/types.ts"
import { go } from "../router.tsx"
import { cx, money } from "../ui/index.tsx"
import { stageOf } from "./stage.ts"
import { whereIs } from "./words.ts"

/** How it's drawn: a dotted line, hatching, an outline, a tint, then the real thing. */
export const Mark = ({ item: i }: { item: Pick<Item, "color"> & { stage: string } }) => <span class={cx("mark", i.stage)} style={{ "--c": i.color }} aria-hidden />

interface RowsProps { hub: Hub; items: Item[]; room?: boolean; /** Leave out what the heading already says. */ brief?: boolean; hover: string | null; onHover: (id: string | null) => void; pick?: { on: Set<string>; flip: (id: string) => void }; tail?: (i: Item) => ComponentChildren }
export function Rows({ hub, items, room = true, brief, hover, onHover, pick, tail }: RowsProps) {
  const rooms = new Map(hub.rooms.map((r) => [r.id, r.name]))
  return <ul class="rows">{items.map((i) => {
    const to = `/h/${i.project_id}/${i.room_id}/${i.id}`
    return <li key={i.id} class={cx(hover === i.id && "hover")} onMouseEnter={() => onHover(i.id)} onMouseLeave={() => onHover(null)}>
      {pick && <input type="checkbox" checked={pick.on.has(i.id)} onChange={() => pick.flip(i.id)} aria-label={i.name} />}
      <a href={to} onClick={(e) => { if (e.metaKey || e.ctrlKey) return; e.preventDefault(); go(to, false, true) }}>
        <Mark item={{ color: i.color, stage: stageOf(i) }} /><span class="row-name"><b>{i.name}{i.qty > 1 && <span class="times"> × {i.qty}</span>}</b><span>{room && `${rooms.get(i.room_id)}. `}{i.flag ? <em>{i.flag}. </em> : null}{!brief || i.client === "declined" ? whereIs(i, hub.project.client_name) : ""}</span></span>
        {i.price > 0 && <span class="row-price num">{money(i.price)}</span>}
      </a>{tail?.(i)}
    </li>
  })}</ul>
}
