// The bar at the top of every page, and the one at the bottom of a phone.
import { ArrowLeft, FolderOpen, Inbox, ListTodo, Package, Search } from "lucide-preact"
import { useEffect } from "preact/hooks"
import { useData } from "../api/data.ts"
import type { Daybook, Item, ProjectCard } from "../api/types.ts"
import { signedIn } from "../me.ts"
import { back, canGoBack, Link, match, path } from "../router.tsx"
import { daybookPath } from "../screens/daybook/data.ts"
import { Avatar, Button, Dot } from "../ui/index.tsx"
import { MeMenu } from "./MeMenu.tsx"
import { jumpOpen, projectsOpen } from "./state.ts"
import { TimerPill } from "./TimerPill.tsx"

const NAMES: Record<string, string> = { "/": "Daybook", "/tasks": "Studio tasks", "/new": "New project", "/orders": "Orders" }
const KINDS: Record<string, string> = { po: "Purchase order", proposal: "Proposal", schedule: "Schedule", invoice: "Invoice", settings: "Settings" }

function useCrumb(): { name: string; color?: string } {
  const item = match("/item/:id")?.id
  const from = useData<Item>(item ? `/items/${item}` : null).data?.project_id
  const id = match("/p/:id/:tab?")?.id ?? from
  const project = useData<ProjectCard[]>("/projects").data?.find((p) => p.id === id)
  if (project) return { name: project.name, color: project.color }
  const at = path.value.split("?")[0]!
  return { name: NAMES[at] ?? KINDS[at.split("/")[1]!] ?? "" }
}

export function TopBar() {
  const { name, color } = useCrumb()
  useEffect(() => { document.title = name ? `${name} · Coord` : "Coord" }, [name])
  const home = path.value === "/" && !canGoBack.value
  return <header class="top">
    <Button look="ghost" icon aria-label="Back" disabled={home} onClick={back}><ArrowLeft /></Button>
    <div class="crumb truncate">{color && <Dot color={color} />}<b class="truncate">{name}</b></div>
    <span class="grow" />
    <TimerPill />
    <MeMenu class="me-small" trigger={<Avatar person={signedIn.value.person} large />} />
  </header>
}

export function BottomBar() {
  const cards = useData<Daybook>(daybookPath.value).data?.cards.length ?? 0
  return <nav class="bottom" aria-label="Main">
    <Link to="/"><span class="tab-icon"><Inbox />{cards > 0 && <i />}</span>Daybook</Link>
    <button type="button" class={match("/p/:id/:tab?") ? "here" : ""} onClick={() => { projectsOpen.value = true }}><FolderOpen />Projects</button>
    <button type="button" onClick={() => { jumpOpen.value = true }}><Search />Jump</button>
    <Link to="/orders"><Package />Orders</Link>
    <Link to="/tasks"><ListTodo />Tasks</Link>
  </nav>
}
