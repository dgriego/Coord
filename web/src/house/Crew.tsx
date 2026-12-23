// Under a project's name: who's on it, how to add someone, and everything about the project itself.
import "../styles/settings.css"
import { Archive, CalendarDays, Check, Ellipsis, Link as LinkIcon, Play, UserPlus } from "lucide-preact"
import { useState } from "preact/hooks"
import type { Project } from "../api/types.ts"
import { me, personById, signedIn, team } from "../me.ts"
import { go } from "../router.tsx"
import { Details } from "../screens/project/Details.tsx"
import { share } from "../screens/project/Header.tsx"
import { saveProject } from "../screens/project/save.ts"
import { InviteDialog } from "../screens/settings/Team.tsx"
import { startTimer } from "../shell/state.ts"
import { HousePicker } from "./HousePicker.tsx"
import { Avatar, Button, cx, Dialog, Menu, Popover, toast } from "../ui/index.tsx"

export function Crew({ project: p }: { project: Project }) {
  const [open, setOpen] = useState<"details" | "invite" | "house" | null>(null), done = p.status === "archived"
  const archive = async (): Promise<void> => {
    if (!(await saveProject(p.id, { archived: true }))) return
    go("/")
    toast(`${p.name} moved out of the neighborhood`, { undo: () => void saveProject(p.id, { archived: false }) })
  }
  const flip = (id: string): void => void saveProject(p.id, { team: p.team.includes(id) ? p.team.filter((x) => x !== id) : [...p.team, id] })
  const look = <HousePicker house={p.house} color={p.color} onHouse={(house) => void saveProject(p.id, { house })} onColor={(color) => void saveProject(p.id, { color })} />
  return <div class="crew">
    <span class="avatars">{p.team.map((id) => <Avatar key={id} person={personById(id)} large />)}</span>
    <Popover label="Add a designer" class="crew-button" panel="popover crew-panel" trigger={<><UserPlus />Add a designer</>}>{(close) => <>
      <h3>Who's on {p.name}?</h3>
      {team.value.map((x) => { const on = p.team.includes(x.id); return <button key={x.id} type="button" role="checkbox" aria-checked={on} aria-label={x.name} class={cx("crew-row", on && "on")} onClick={() => flip(x.id)}><Avatar person={x} large /><span class="grow"><b>{x.name}</b><span class="muted small">{x.title}</span></span>{on && <Check />}</button> })}
      {signedIn.value.person.owner ? <Button onClick={() => { close(); setOpen("invite") }}><UserPlus />Invite someone new</Button> : <p class="muted small">Someone new? An owner can invite them.</p>}
    </>}</Popover>
    <button type="button" class="crew-button" onClick={() => setOpen("details")}>Details</button>
    {/* Together, so the last little button never drops to a line of its own. */}
    <span class="crew-last"><button type="button" class="crew-button" onClick={() => setOpen("house")}>House style</button>
    <Menu label="More about this project" trigger={<Ellipsis />} items={[
      p.status === "active" && me.value?.timer?.project_id !== p.id ? { label: "Start the timer", icon: <Play />, run: () => void startTimer(p.id, "") } : null,
      p.status === "pending" ? null : { label: "Install day", icon: <CalendarDays />, run: () => go(`/p/${p.id}/install`) },
      { label: "Copy the client's link", icon: <LinkIcon />, run: () => void share("client", p.id, "The client's private link is copied") },
      { label: "Copy the contractor's link", icon: <LinkIcon />, run: () => void share("trade", p.id, "The contractor's link is copied. It shows schedules only.") },
      done ? { label: "Bring it back", icon: <Archive />, run: () => void saveProject(p.id, { archived: false }) } : { label: "Move it out of the neighborhood", icon: <Archive />, run: () => void archive() },
    ].filter((x) => x !== null)} /></span>
    {open === "details" && <Details project={p} onClose={() => setOpen(null)} look={look} />}
    {open === "house" && <Dialog title={`How ${p.name} looks`} onClose={() => setOpen(null)}><div class="stack gap-16 details">{look}</div><div class="dialog-foot"><Button look="primary" onClick={() => setOpen(null)}>Done</Button></div></Dialog>}
    {open === "invite" && <InviteDialog onClose={() => setOpen(null)} />}
  </div>
}
