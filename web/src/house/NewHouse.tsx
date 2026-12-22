// A new project draws itself while you describe it.
import { useState } from "preact/hooks"
import { api } from "../api/client.ts"
import { refresh } from "../api/data.ts"
import type { Created, ProjectIn } from "../api/types.ts"
import { signedIn } from "../me.ts"
import { go } from "../router.tsx"
import { Action, Button, Field, Input } from "../ui/index.tsx"
import { kindOf } from "./Facade.tsx"
import { Scene } from "./Scene.tsx"
import { World } from "./World.tsx"

const USUAL = ["Living room", "Kitchen", "Dining room", "Primary bedroom", "Guest bedroom", "Primary bath", "Powder room", "Entry", "Office", "Nursery"]
export function NewHouse() {
  const { person } = signedIn.value
  const [name, setName] = useState(""), [client, setClient] = useState(""), [rooms, setRooms] = useState<string[]>([]), [other, setOther] = useState("")
  const add = (r: string): void => { const t = r.trim(); if (t && !rooms.includes(t)) setRooms([...rooms, t]); setOther("") }
  const build = async (): Promise<void> => {
    const body: ProjectIn = { name: name.trim(), client_name: client.trim(), client_email: "", address: "", lead: person.id, team: [person.id], rooms }
    const { id } = await api.post<Created>("/projects", body)
    await refresh()
    go(`/h/${id}`)
  }
  return <World steps={[{ to: "/", label: "The street" }]} title={name || "A new house"} sub={client ? `For ${client}.` : "It draws itself as you describe it."} say={null}
    picture={<div class="sketching"><Scene rooms={rooms.map((r) => ({ id: r, name: r, lit: false, pieces: [] }))} color="#9aa39b" flat={kindOf({ id: "", name }) === "flat"} name="The house so far" onRoom={(r) => setRooms(rooms.filter((x) => x !== r))} /></div>}>
    <div class="fields wide"><Field label="What do you call it?"><Input autofocus value={name} onValue={setName} maxLength={120} placeholder="Hillside Residence" /></Field><Field label="Who's it for?"><Input value={client} onValue={setClient} maxLength={120} placeholder="The Hollis family" /></Field></div>
    <div class="field"><span>Which rooms?</span><div class="acts">{USUAL.map((r) => <Button key={r} aria-pressed={rooms.includes(r)} onClick={() => (rooms.includes(r) ? setRooms(rooms.filter((x) => x !== r)) : add(r))}>{r}</Button>)}
      {rooms.filter((r) => !USUAL.includes(r)).map((r) => <Button key={r} aria-pressed onClick={() => setRooms(rooms.filter((x) => x !== r))}>{r}</Button>)}
      <form onSubmit={(e) => { e.preventDefault(); add(other) }}><input class="input" aria-label="Another room" placeholder="Another room" value={other} maxLength={80} onInput={(e) => setOther(e.currentTarget.value)} onBlur={() => add(other)} /></form></div></div>
    <div class="acts"><Action look="primary" size="lg" disabled={!name.trim() || !client.trim() || rooms.length === 0} run={build}>Put it on the street</Action></div>
  </World>
}
