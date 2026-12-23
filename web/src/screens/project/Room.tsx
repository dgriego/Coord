import { ArrowDown, ArrowUp, Ellipsis, Trash2 } from "lucide-preact"
import type { Hub, Item, Room } from "../../api/types.ts"
import { Button, cx, EditText, Menu, money, MoneyField, Popover, toast } from "../../ui/index.tsx"
import { AddItem } from "./AddItem.tsx"
import { reading } from "./add.ts"
import { drop, isDragged, over, spot } from "./drag.ts"
import { canPropose, type CardLook, ItemCard, picked, ReadingCard, togglePick } from "./ItemCard.tsx"
import { editRoom, moveRoom, removeRoom } from "./save.ts"
import { roomWords } from "./words.ts"

export function RoomSection({ hub, room, look }: { hub: Hub; room: Room; look?: CardLook | undefined }) {
  const id = hub.project.id, items = hub.items.filter((i) => i.room_id === room.id)
  const here = spot.value?.room === room.id ? spot.value.at : -1, still = items.filter((i) => !isDragged(i.id))
  return <section id={`room-${room.id}`} class={cx("room", here >= 0 && "over")} aria-label={room.name} onDragOver={(e) => over(e, room.id)} onDrop={drop}>
    <header class="room-head">
      <EditText class="room-name" value={room.name} aria-label="Room name" onSave={(name) => { if (name) void editRoom(id, room.id, { name }) }} />
      {picked.value ? <PickAll items={items} /> : <><Budget project={id} room={room} /><RoomMenu hub={hub} room={room} empty={items.length === 0} /></>}
    </header>
    <div class="things">
      {items.map((i) => <ItemCard key={i.id} item={i} marker={here >= 0 && still[here]?.id === i.id} lit={hub.cards.some((c) => c.item_id === i.id)} look={look} />)}
      {reading.value.filter((r) => r.room === room.id).map((r) => <ReadingCard key={r.key} reading={r} />)}
      {here >= still.length && here >= 0 && <span class="end-marker" />}
      {!picked.value && <AddItem project={id} room={room.id} roomName={room.name} />}
    </div>
  </section>
}

function PickAll({ items }: { items: Item[] }) {
  const ids = items.filter(canPropose).map((i) => i.id), all = ids.length > 0 && ids.every((i) => picked.value!.has(i))
  return ids.length ? <Button look="ghost" size="sm" onClick={() => togglePick(ids, !all)}>{all ? "None of these" : "All of these"}</Button> : null
}

/** One thin line and a few words. It only raises its voice when the room is over. */
function Budget({ project, room: r }: { project: string; room: Room }) {
  const { planned, approved, paid } = r.money, { text, over } = roomWords(r)
  const scale = Math.max(planned, r.budget), width = (n: number): string => `${scale ? (n / scale) * 100 : 0}%`
  return <Popover class={cx("budget", over > 0 && "is-over")} label={`${r.name}: ${text}`} trigger={<><span class="num">{text}</span>{r.budget > 0 && <span class="budget-line"><i style={{ width: width(planned) }} /><b style={{ width: width(approved) }} /></span>}</>}>
    {(close) => <form class="stack gap-12" onSubmit={(e) => { e.preventDefault(); close() }}>
      <MoneyField label="Budget for this room" value={r.budget || null} placeholder="$25,000" onValue={(budget) => void editRoom(project, r.id, { budget: budget ?? 0 })} optional />
      <dl class="sums num"><dt>Planned</dt><dd>{money(planned)}</dd><dt>Approved</dt><dd>{money(approved)}</dd><dt>Paid</dt><dd>{money(paid)}</dd></dl>
      <p class="xs muted">What the client pays, before freight and tax.</p>
    </form>}
  </Popover>
}

function RoomMenu({ hub, room, empty }: { hub: Hub; room: Room; empty: boolean }) {
  const id = hub.project.id, at = hub.rooms.indexOf(room)
  const remove = (): void => {
    if (empty) void removeRoom(id, room)
    else toast(`Move what's in ${room.name} first, or delete it`, { bad: true })
  }
  return <Menu label={`More about ${room.name}`} trigger={<Ellipsis />} items={[
    at > 0 ? { label: "Move up", icon: <ArrowUp />, run: () => void moveRoom(id, room, at - 1) } : null,
    at < hub.rooms.length - 1 ? { label: "Move down", icon: <ArrowDown />, run: () => void moveRoom(id, room, at + 1) } : null,
    { label: "Remove", icon: <Trash2 />, danger: true, run: remove },
  ].filter((m) => m !== null)} />
}
