import { ChevronsUpDown, FolderOpen, Inbox, ListTodo, Package, Plus, Search, Settings } from "lucide-preact"
import type { ComponentChildren } from "preact"
import { useData, warm } from "../api/data.ts"
import type { Daybook, ProjectCard } from "../api/types.ts"
import { signedIn } from "../me.ts"
import { Link, match } from "../router.tsx"
import { daybookPath } from "../screens/daybook/data.ts"
import { Avatar, Dot } from "../ui/index.tsx"
import { MeMenu } from "./MeMenu.tsx"
import { jumpOpen, projectsOpen } from "./state.ts"

const KEYS = /Mac|iP/.test(navigator.platform) ? "⌘K" : "Ctrl K"

export function Sidebar() {
  const { person, studio } = signedIn.value
  const cards = useData<Daybook>(daybookPath.value).data?.cards.length ?? 0
  const pinned = useData<ProjectCard[]>("/projects").data?.filter((p) => p.pinned) ?? []
  return <aside class="side">
    <div class="brand"><span class="brand-mark" /><div class="grow"><b>Coord</b><div class="xs muted truncate">{studio.name}</div></div></div>
    <button type="button" class="jump" onClick={() => { jumpOpen.value = true }}><Search />Jump to…<kbd>{KEYS}</kbd></button>
    <nav class="nav" aria-label="Main">
      <NavLink to="/" icon={<Inbox />} count={cards}>Daybook</NavLink>
      <NavLink to="/tasks" icon={<ListTodo />}>Studio tasks</NavLink>
      <NavLink to="/orders" icon={<Package />}>Orders</NavLink>
    </nav>
    <nav class="nav" aria-label="Projects">
      <span class="nav-label">Projects</span>
      {pinned.map((p) => <ProjectLink key={p.id} project={p} />)}
      <button type="button" class="link" onClick={() => { projectsOpen.value = true }}><FolderOpen />All projects</button>
      <NavLink to="/new" icon={<Plus />}>New project</NavLink>
    </nav>
    <div class="side-foot">
      <nav class="nav" aria-label="Studio"><NavLink to="/settings" icon={<Settings />} under="/settings/:tab?">Settings</NavLink></nav>
      <MeMenu class="me" trigger={<><Avatar person={person} large /><span class="grow"><b class="truncate">{person.name}</b><span class="xs muted truncate">{person.title}</span></span><ChevronsUpDown /></>} />
    </div>
  </aside>
}

function NavLink({ to, icon, count, under, children }: { to: string; icon: ComponentChildren; count?: number; under?: string; children: ComponentChildren }) {
  return <Link to={to} class={under && match(under) ? "here" : ""}>{icon}<span class="grow truncate">{children}</span>{count ? <span class="count num">{count}</span> : null}</Link>
}
function ProjectLink({ project: p }: { project: ProjectCard }) {
  const here = match("/p/:id/:tab?")?.id === p.id
  return <Link to={`/p/${p.id}`} class={here ? "here" : ""} onMouseEnter={() => warm(`/projects/${p.id}`)}>
    <span class="nav-dot"><Dot color={p.color} /></span><span class="grow truncate">{p.name}</span>
    {p.status === "pending" ? <span class="xs faint">Pending</span> : p.needs > 0 && <span class="xs faint num" title={`${p.needs} waiting on the studio`}>{p.needs}</span>}
  </Link>
}
