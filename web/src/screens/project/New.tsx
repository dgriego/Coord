import "../../styles/project.css"
import { useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { refresh, useData } from "../../api/data.ts"
import type { Created, ProjectCard } from "../../api/types.ts"
import { signedIn, team } from "../../me.ts"
import { go } from "../../router.tsx"
import { Action, ColorPicker, Field, Input } from "../../ui/index.tsx"
import { TeamPicker } from "./Details.tsx"
import { RoomChips } from "./Rooms.tsx"
import { codeFrom } from "./words.ts"

/** Good first colors for a project. The rest are a tap away. */
const CLOTHS = ["#7b8b69", "#9fb0c4", "#b8955a", "#a46a5a", "#5f8f8b", "#8a7fa8", "#8b5e3c"]
export default function NewProject(_: { params: Record<string, string> }) {
  const projects = useData<ProjectCard[]>("/projects").data ?? [], { person } = signedIn.value
  const [name, setName] = useState(""), [client, setClient] = useState(""), [typed, setTyped] = useState<string | null>(null)
  const [more, setMore] = useState(false), [email, setEmail] = useState(""), [address, setAddress] = useState("")
  const [rooms, setRooms] = useState<string[]>([]), [people, setPeople] = useState([person.id]), [picked, setPicked] = useState<string | null>(null)
  const color = picked ?? CLOTHS.find((c) => !projects.some((p) => p.color === c)) ?? CLOTHS[0]!, code = typed ?? codeFrom(name, projects.map((p) => p.code))
  const create = async (): Promise<void> => {
    const { id } = await api.post<Created>("/projects", { name, client_name: client, client_email: email, address, color, lead: person.id, team: people, rooms, ...(typed && { code: typed }) })
    await refresh()
    go(`/p/${id}`, true)
  }
  return <form class="page new-project" onSubmit={(e) => { e.preventDefault(); document.getElementById("create")?.click() }}>
    <div class="new-cloth" style={{ "--c": color }}>
      <input autofocus ref={(el) => { if (document.activeElement === document.body) el?.focus() }} class="new-name" value={name} onInput={(e) => setName(e.currentTarget.value)} placeholder="Hillside Residence" aria-label="Project name" maxLength={200} autocomplete="off" />
      <label class="new-code" title="Starts every order number"><span class="sr">Code</span><input value={code} onInput={(e) => setTyped(e.currentTarget.value.toUpperCase().replace(/[^A-Z0-9]/g, ""))} onBlur={() => { if (!typed) setTyped(null) }} placeholder="CODE" maxLength={8} aria-label="Code" /></label>
    </div>
    <div class="new-fields">
      <Field label="Who's it for?"><Input value={client} onValue={setClient} placeholder="The Hollis family" maxLength={200} autocomplete="off" /></Field>
      {more ? <div class="grid-2"><Field label="Their email"><Input autofocus type="email" value={email} onValue={setEmail} placeholder="hello@hollis.com" /></Field><Field label="The address"><Input value={address} onValue={setAddress} placeholder="14 Orchard Lane, Rye" /></Field></div>
        : <button type="button" class="text-button small" onClick={() => setMore(true)}>Add their email and address</button>}
      <div class="field"><span>Which rooms?</span><RoomChips chosen={rooms} onToggle={(r) => setRooms(rooms.includes(r) ? rooms.filter((x) => x !== r) : [...rooms, r])} /></div>
      {team.value.length > 1 && <div class="field"><span>Who's on it?</span><TeamPicker chosen={people} onChange={setPeople} /></div>}
      <div class="field"><span>Color</span><ColorPicker value={color} onPick={setPicked} /></div>
      <div class="row"><Action id="create" look="primary" size="lg" disabled={!name.trim() || !client.trim()} run={create}>Start the project</Action></div>
    </div>
  </form>
}
