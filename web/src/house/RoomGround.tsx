import { useState } from "preact/hooks"
import type { Hub, Room } from "../api/types.ts"
import { signedIn } from "../me.ts"
import { reading } from "../screens/project/add.ts"
import { editRoom, removeRoom } from "../screens/project/save.ts"
import { go } from "../router.tsx"
import { Action, Button, EditText, MoneyField, plural } from "../ui/index.tsx"
import { askForYes, setInPlace } from "./acts.ts"
import { Cards } from "./Card.tsx"
import { Rows } from "./Rows.tsx"
import { Slip } from "./Slip.tsx"
import { stageOf, STAGES } from "./stage.ts"
import { theClient } from "./words.ts"

export function RoomGround({ hub, room, hover, onHover }: { hub: Hub; room: Room; hover: string | null; onHover: (id: string | null) => void }) {
  const items = hub.items.filter((i) => i.room_id === room.id), cards = hub.cards.filter((c) => items.some((i) => i.id === c.item_id))
  const [said, setSaid] = useState<string | null>(null), [settings, setSettings] = useState(false)
  const who = theClient(hub.project.client_name), me = signedIn.value.person.name.split(" ")[0]!
  const ideas = items.filter((i) => stageOf(i) === "idea" && i.client !== "declined"), priced = ideas.filter((i) => i.price > 0), here = items.filter((i) => stageOf(i) === "here")
  const sorted = STAGES.flatMap((s) => items.filter((i) => stageOf(i) === s.id))
  const links = reading.value.filter((r) => r.room === room.id)
  return <>
    <Cards cards={cards} />
    <div class="acts">
      {priced.length > 0 && hub.project.status === "active" && <Action look={cards.length ? "plain" : "primary"} run={async () => setSaid(await askForYes(hub, priced, me))}>Ask {who} about {priced.length === 1 ? `the ${priced[0]!.name}` : `these ${plural(priced.length, "idea")}`}</Action>}
      {here.length > 0 && <Action look={cards.length || priced.length ? "plain" : "primary"} run={() => setInPlace(room.id)}>{here.length === items.length ? "It's all in place" : `Put in the ${plural(here.length, "piece")} that ${here.length === 1 ? "is" : "are"} here`}</Action>}
      <Button look="ghost" aria-expanded={settings} onClick={() => setSettings(!settings)}>Room name and budget</Button>
    </div>
    {settings && <div class="fields"><label class="field"><span>Room name</span><EditText aria-label="Room name" value={room.name} onSave={(name) => { if (name) void editRoom(hub.project.id, room.id, { name }) }} /></label>
      <MoneyField label="Budget" value={room.budget || null} optional placeholder="No budget" onValue={(budget) => void editRoom(hub.project.id, room.id, { budget: budget ?? 0 as never })} />
      {items.length === 0 && <Button look="ghost" onClick={() => { go(`/h/${hub.project.id}`, false, true); void removeRoom(hub.project.id, room) }}>Remove this room</Button>}</div>}
    {said && <Slip text={said} to={who} onDone={() => setSaid(null)} />}
    {links.map((l) => <p key={l.key} class="reading-link" role="status">Reading {l.host}…</p>)}
    {items.length === 0 ? <div class="lead"><h2>Start filling this room</h2><p>Type a name above, like “linen sofa”. Paste a link and Coord reads the picture and price. Or paste a whole list from a spreadsheet.</p></div> : <Rows hub={hub} items={sorted} room={false} hover={hover} onHover={onHover} />}
  </>
}
