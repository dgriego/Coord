import "../../styles/time.css"
import { CalendarDays, Check } from "lucide-preact"
import { useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { useData } from "../../api/data.ts"
import type { Hub, InstallLine, InstallPlan, InstallState, Item, Room } from "../../api/types.ts"
import { signedIn } from "../../me.ts"
import { goTo, Link } from "../../router.tsx"
import { Action, cx, Ghost, Input, plural, Popover, Swatch } from "../../ui/index.tsx"
import { save, saveProject } from "./save.ts"
import { daysUntil } from "./words.ts"

export default function Install({ hub }: { hub: Hub }) {
  const { data } = useData<InstallPlan>(`/projects/${hub.project.id}/install`)
  if (!data) return <Ghost height={300} />
  const risky = data.lines.filter((l) => l.state === "at_risk")
  const rooms = hub.rooms.map((room) => ({ room, lines: data.lines.filter((l) => l.room === room.name), items: hub.items.filter((i) => i.room_id === room.id) })).filter((r) => r.items.length > 0)
  return <div class="install">
    <InstallDay hub={hub} lines={data.lines} />
    {risky.length > 0 && <section class="at-risk" aria-label="Might not make it"><h2>Might not make it</h2>{risky.map((l) => <Line key={l.component_id} line={l} hub={hub} />)}</section>}
    <div class="install-rooms">{rooms.map((r) => <RoomCard key={r.room.id} {...r} hub={hub} />)}</div>
    {rooms.length === 0 && <p class="muted">Once there are things in the <Link to={`/p/${hub.project.id}`} class="inline-link">rooms</Link>, this shows what's here and what's on its way.</p>}
  </div>
}

const count = (lines: InstallLine[], s: InstallState): number => lines.filter((l) => l.state === s).length
function InstallDay({ hub, lines }: { hub: Hub; lines: InstallLine[] }) {
  const { id, install_date: date } = hub.project
  const save = (d: string): void => void saveProject(id, { install_date: d })
  if (!date) return <section class="install-day"><h2>When is install day?</h2><p class="muted">Set it and Coord watches every delivery against it.</p><Input type="date" value="" onValue={save} aria-label="Install day" /></section>
  const n = daysUntil(date, signedIn.value.today)
  const said = [[count(lines, "ready"), "here"], [count(lines, "on_the_way"), "on the way"], [count(lines, "not_ordered"), "to order"]].filter(([k]) => k).map(([k, w]) => `${k} ${w}`)
  return <section class="install-day">
    <p class="muted">{n > 1 ? `${n} days to go` : n === 1 ? "Tomorrow" : n === 0 ? "Today's the day" : `${plural(-n, "day")} ago`}</p>
    <Popover class="install-date" label="Change install day" trigger={<>{new Date(`${date}T12:00:00`).toLocaleDateString("en-US", { weekday: "long", month: "long", day: "numeric" })}<CalendarDays /></>}>
      {(close) => <div class="stack"><Input type="date" value={date} onValue={(d) => { save(d); if (d) close() }} aria-label="Install day" /></div>}
    </Popover>
    {said.length > 0 && <p class="muted">{said.join(", ")}</p>}
  </section>
}

/** The part of the item that's coming, with the item's own face. */
function Line({ line: l, hub, done }: { line: InstallLine; hub: Hub; done?: boolean }) {
  const item = hub.items.find((i) => i.id === l.item_id), po = item?.components.find((c) => c.id === l.component_id)?.po_id
  return <button type="button" class={cx("install-line", l.state, done && "done")} onClick={() => goTo(l.state === "at_risk" && po ? `po:${po}` : `item:${l.item_id}`)}>
    <Swatch color={item?.color ?? "#c2b7a4"} image={item?.image ?? null} weave /><span class="grow"><b>{l.name}</b><span class="small">{done ? "In the room" : l.why}</span></span>{(done || l.state === "ready") && <span class="tick-mark"><Check /></span>}
  </button>
}

function RoomCard({ hub, room, lines, items }: { hub: Hub; room: Room; lines: InstallLine[]; items: Item[] }) {
  // What just went in stays on the card for a moment, ticking off one by one.
  const [placed, setPlaced] = useState<InstallLine[]>([])
  const ready = lines.filter((l) => l.state === "ready"), waiting = lines.filter((l) => l.state !== "ready" && l.state !== "installed")
  const choosing = items.filter((i) => ["specified", "proposed", "approved"].includes(i.journey)).length, done = items.every((i) => i.journey === "installed")
  const install = async (): Promise<void> => {
    setPlaced(ready)
    if (!(await save(() => api.post<Item[]>(`/rooms/${room.id}/installed`)))) setPlaced([])
  }
  const shown = lines.filter((l) => !placed.some((p) => p.component_id === l.component_id))
  return <section class={cx("install-room", done && "is-done", placed.length > 0 && "just-placed")} aria-label={room.name}>
    <header class="row spread"><h2>{room.name}</h2>
      {!done && ready.length > 0 && placed.length === 0 && <Action look={waiting.length + choosing === 0 ? "primary" : "plain"} size="sm" run={install}>{waiting.length + choosing === 0 ? "It's all in" : "Install what's here"}</Action>}
      {done && <span class="done-words">Done, and it looks wonderful</span>}</header>
    {placed.map((l, n) => <div key={l.component_id} class="placed" style={{ "--n": n }}><Line line={l} hub={hub} done /></div>)}
    {shown.map((l) => <Line key={l.component_id} line={l} hub={hub} />)}
    {done && placed.length === 0 && <div class="done-things">{items.map((i) => <Link key={i.id} to={`/item/${i.id}`} aria-label={i.name} title={i.name}><Swatch color={i.color} image={i.image} weave /></Link>)}</div>}
    {choosing > 0 && <p class="small muted">{plural(choosing, "thing")} not bought yet</p>}
  </section>
}
