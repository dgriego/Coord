import { Link2, UserPlus, X } from "lucide-preact"
import { useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { refresh, useData } from "../../api/data.ts"
import type { Invite, Person, PersonPatch } from "../../api/types.ts"
import { me, signedIn } from "../../me.ts"
import { go, query } from "../../router.tsx"
import { Action, attempt, Avatar, Button, ColorPicker, confirm, dayOf, Dialog, EditText, Field, Input, Switch, toast } from "../../ui/index.tsx"
import { ShareDialog } from "../billing/ShareDialog.tsx"
import { shortDay } from "../proposals/words.ts"

async function savePerson(id: string, p: PersonPatch): Promise<void> {
  const change = (x: Person): Person => (x.id === id ? { ...x, ...p } : x)
  const now = me.value!
  me.value = { ...now, person: change(now.person), people: now.people.map(change) }
  if (!await attempt(() => api.patch(`/people/${id}`, p))) me.value = now
}

const Costs = ({ on, onToggle, label, disabled = false }: { on: boolean; onToggle: () => void; label: string; disabled?: boolean }) =>
  <label class="set-line"><span><b>Sees costs</b><span class="muted small">{on ? "What you pay, your markup, orders and invoices." : "Everything except what you pay and what you make on it."}</span></span><Switch on={on} onToggle={onToggle} aria-label={label} disabled={disabled} /></label>

function PersonDialog({ p, onClose }: { p: Person; onClose: () => void }) {
  const boss = signedIn.value.person.owner, self = signedIn.value.person.id === p.id
  const remove = async (): Promise<void> => {
    if (!await confirm(`Remove ${p.name}?`, "They're signed out right away. Their hours and notes stay, under their name.", "Remove")) return
    await savePerson(p.id, { active: false })
    onClose()
  }
  return <Dialog title={self ? "You" : p.name} onClose={onClose}><div class="set-form" style={{ marginTop: 16 }}>
    <div class="grid-2"><Field label="Name"><EditText aria-label="Name" value={p.name} onSave={(name) => { if (name) void savePerson(p.id, { name }) }} /></Field><Field label="What they do"><EditText aria-label="What they do" placeholder="Senior designer" value={p.title} onSave={(title) => void savePerson(p.id, { title })} /></Field></div>
    <div class="field"><span>Color</span><ColorPicker value={p.color} onPick={(color) => void savePerson(p.id, { color })} /></div>
    {boss && <><Costs on={p.sees_costs || p.owner} disabled={p.owner} onToggle={() => void savePerson(p.id, { sees_costs: !p.sees_costs })} label={`${p.name} sees costs`} />
      {!self && <label class="set-line"><span><b>Owner</b><span class="muted small">Can change the studio, the team and how you bill.</span></span><Switch on={p.owner} onToggle={() => void savePerson(p.id, { owner: !p.owner })} aria-label={`${p.name} is an owner`} /></label>}</>}
  </div><div class="dialog-foot">{boss && !self && <Button look="ghost" onClick={() => void remove()}>Remove from the studio</Button>}<span class="grow" /><Button look="primary" onClick={onClose}>Done</Button></div></Dialog>
}

export function InviteDialog({ onClose }: { onClose: () => void }) {
  const { studio, person } = signedIn.value
  const [name, setName] = useState("")
  const [title, setTitle] = useState("")
  const [sees_costs, setCosts] = useState(false)
  const [made, setMade] = useState<Invite | null>(null)
  if (made) return <ShareDialog title={`Invite ${made.name}`} url={made.url} subject={`Join ${studio.name} on Coord`} message={`Hi ${made.name.split(" ")[0]},\n\nHere's your way in to ${studio.name} on Coord. It takes a minute to set up.\n\n${person.name}`} onClose={onClose} />
  return <Dialog title="Who's joining?" onClose={onClose}><div class="set-form" style={{ marginTop: 16 }}>
    <div class="grid-2"><Field label="Name"><Input autofocus value={name} onValue={setName} /></Field><Field label="What they do"><Input value={title} onValue={setTitle} placeholder="Design assistant" /></Field></div>
    <Costs on={sees_costs} onToggle={() => setCosts(!sees_costs)} label="Sees costs" /></div>
    <div class="dialog-foot"><Button onClick={onClose}>Cancel</Button><Action look="primary" disabled={!name.trim()} run={async () => { setMade(await api.post<Invite>("/invites", { name: name.trim(), title: title.trim(), owner: false, sees_costs })); await refresh() }}>Make the invite</Action></div></Dialog>
}

export function Team() {
  const { people, person } = signedIn.value
  const { data: invites } = useData<Invite[]>(person.owner ? "/invites" : null)
  const [open, setOpen] = useState<string | null>(null)
  const [inviting, setInviting] = useState(false)
  const you = query.value.has("you"), chosen = people.find((p) => p.id === (you ? person.id : open))
  const close = (): void => { setOpen(null); if (you) go("/settings/team", true, true) }
  const row = (p: Person) => { const inside = <><Avatar person={p} large /><span class="grow"><b>{p.name}{p.id === person.id && <span class="muted"> · you</span>}</b><span class="muted small">{p.title}</span></span><span class="muted small">{p.owner ? "Owner" : p.sees_costs ? "Sees costs" : ""}</span></>
    return person.owner || p.id === person.id ? <button key={p.id} type="button" class="doc-row" onClick={() => setOpen(p.id)}>{inside}</button> : <div key={p.id} class="doc-row">{inside}</div> }
  return <>
    <header class="set-head"><h2>Team</h2>{person.owner && <Button look="primary" onClick={() => setInviting(true)}><UserPlus />Invite someone</Button>}</header>
    <div class="card doc-list">{people.filter((p) => p.active).map(row)}
      {invites?.map((v) => <div key={v.id} class="doc-row"><span class="invite-mark"><Link2 /></span><span class="grow"><b>{v.name}</b><span class="muted small">Invited. Their link works once, until {shortDay(dayOf(v.expires))}. If it got lost, cancel this and invite them again.</span></span><Button look="ghost" size="sm" icon aria-label={`Cancel ${v.name}'s invite`} onClick={() => void attempt(() => api.delete(`/invites/${v.id}`)).then((ok) => { if (ok) toast("Invite cancelled"); return refresh() })}><X /></Button></div>)}</div>
    {chosen && <PersonDialog p={chosen} onClose={close} />}
    {inviting && <InviteDialog onClose={() => setInviting(false)} />}
  </>
}
