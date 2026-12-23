import { Archive, Ellipsis, Link as LinkIcon, Pencil, Pin, PinOff, Play, Square } from "lucide-preact"
import { useEffect, useRef, useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { warm } from "../../api/data.ts"
import type { Hub, Project, ShareLink } from "../../api/types.ts"
import { me, personById, signedIn } from "../../me.ts"
import { go, Link } from "../../router.tsx"
import { startTimer, stopTimer } from "../../shell/state.ts"
import { attempt, Avatar, Button, copy, Menu, niceDay, plural, toast } from "../../ui/index.tsx"
import { Details } from "./Details.tsx"
import { saveProject } from "./save.ts"
import { daysUntil } from "./words.ts"

export function Header({ hub, tab }: { hub: Hub; tab: string }) {
  const [editing, setEditing] = useState(false)
  const p = hub.project
  return <header class="project-head" style={{ "--c": p.color }}>
    <div class="project-top">
      <div class="grow">
        <h1>{p.name}<span class="project-code">{p.code}</span></h1>
        <div class="project-meta">
          <span>{p.client_name}</span>
          {p.team.length > 0 && <span class="avatars">{p.team.map((id) => <Avatar key={id} person={personById(id)} />)}</span>}
          <InstallNote project={p} />
          {p.status === "archived" && <span>Archived</span>}
        </div>
      </div>
      {tab !== "time" && <TimerButton project={p} />}
      <Actions project={p} onEdit={() => setEditing(true)} />
    </div>
    <Tabs hub={hub} tab={tab} />
    {editing && <Details project={p} onClose={() => setEditing(false)} />}
  </header>
}

function InstallNote({ project: p }: { project: Project }) {
  if (!p.install_date) return null
  const n = daysUntil(p.install_date, signedIn.value.today)
  return <Link to={`/p/${p.id}/install`}>Install {niceDay(p.install_date)}{n > 0 && n < 100 ? `, in ${plural(n, "day")}` : n === 0 ? ", today" : ""}</Link>
}

function TimerButton({ project: p }: { project: Project }) {
  const timer = me.value?.timer
  if (p.status === "archived") return null
  if (timer?.project_id === p.id) return <Button aria-label="Stop timer" onClick={() => { if (timer.task) void stopTimer(timer.task); else document.getElementById("timer-panel")?.showPopover() }}><Square /><span class="wide-only">Stop timer</span></Button>
  return <Button aria-label="Start timer" onClick={() => void startTimer(p.id, "")}><Play /><span class="wide-only">Start timer</span></Button>
}

export const share = (audience: "client" | "trade", id: string, said: string) => attempt(async () => copy((await api.post<ShareLink>(`/links/${audience}/${id}`)).url, said))

function Actions({ project: p, onEdit }: { project: Project; onEdit: () => void }) {
  const archive = async (): Promise<void> => {
    if (!(await saveProject(p.id, { archived: true }))) return
    go("/")
    toast(`${p.name} archived`, { undo: () => void saveProject(p.id, { archived: false }).then(() => go(`/p/${p.id}`)) })
  }
  return <Menu label="More about this project" trigger={<Ellipsis />} items={[
    { label: "Edit details", icon: <Pencil />, run: onEdit },
    { label: p.pinned ? "Take off the sidebar" : "Keep in the sidebar", icon: p.pinned ? <PinOff /> : <Pin />, run: () => void saveProject(p.id, { pinned: !p.pinned }) },
    null,
    { label: "Copy the client's link", icon: <LinkIcon />, run: () => void share("client", p.id, "The client's private link is copied") },
    { label: "Copy the contractor's link", icon: <LinkIcon />, run: () => void share("trade", p.id, "The contractor's link is copied. It shows schedules only.") },
    null,
    p.status === "archived" ? { label: "Bring it back", icon: <Archive />, run: () => void saveProject(p.id, { archived: false }) } : { label: "Archive", icon: <Archive />, run: () => void archive() },
  ]} />
}

function Tabs({ hub, tab }: { hub: Hub; tab: string }) {
  const { project: p } = hub, live = p.status !== "pending", costs = signedIn.value.person.sees_costs
  const tabs: [string, string, boolean, number?][] = [
    ["", "Overview", true], ["proposals", "Proposals", true, hub.proposals], ["orders", "Orders", live || hub.orders > 0, hub.orders], ["schedules", "Schedules", true, hub.schedules],
    ["time", "Time", true], ["billing", "Billing", costs && (live || hub.invoices > 0)], ["install", "Install", live || p.install_date !== null],
  ]
  const bar = useRef<HTMLElement>(null)
  // On a phone the tabs run off the side, so bring the open one into view.
  useEffect(() => { bar.current?.querySelector(".here")?.scrollIntoView({ block: "nearest", inline: "center" }) }, [tab])
  return <nav ref={bar} class="tabs" aria-label="Project">{tabs.filter(([, , show]) => show).map(([id, label, , n]) => <Link key={id} to={`/p/${p.id}${id && `/${id}`}`} class={id === tab ? "here" : ""} onMouseEnter={() => { if (id === "time" || id === "install") warm(`/projects/${p.id}/${id}`) }}>{label}{n ? <span class="num">{n}</span> : null}</Link>)}</nav>
}
