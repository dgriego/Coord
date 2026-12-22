import { Pin, Plus } from "lucide-preact"
import { useState } from "preact/hooks"
import { api } from "../api/client.ts"
import { patchData, refresh, useData, warm } from "../api/data.ts"
import type { ProjectCard } from "../api/types.ts"
import { go, Link } from "../router.tsx"
import { attempt, Button, cx, Dialog, Empty, Input, plural, Segmented } from "../ui/index.tsx"
import { projectsOpen } from "./state.ts"

const close = (): void => { projectsOpen.value = false }

export function AllProjects() {
  const [which, setWhich] = useState<"now" | "archived">("now")
  const [q, setQ] = useState("")
  const projects = useData<ProjectCard[]>(which === "now" ? "/projects" : "/projects?archived=1").data
  const found = projects?.filter((p) => `${p.name} ${p.client_name} ${p.code}`.toLowerCase().includes(q.toLowerCase()))
  return <Dialog title="All projects" wide onClose={close}>
    <div class="row wrap projects-bar">
      <Input value={q} onValue={setQ} placeholder="Find by name or client" aria-label="Find a project" type="search" />
      <Segmented label="Which projects" value={which} onPick={setWhich} options={[{ value: "now", label: "Current" }, { value: "archived", label: "Archived" }]} />
      <Button look="primary" onClick={() => { close(); go("/new") }}><Plus />New project</Button>
    </div>
    {found?.length === 0 ? <Empty title={q ? "Nothing by that name" : which === "now" ? "Your first project starts here" : "Nothing archived"} />
      : <div class="projects">{found?.map((p) => <Tile key={p.id} project={p} />)}</div>}
  </Dialog>
}

function Tile({ project: p }: { project: ProjectCard }) {
  const pin = async (): Promise<void> => {
    patchData<ProjectCard[]>("/projects", (all) => all.map((x) => (x.id === p.id ? { ...x, pinned: !p.pinned } : x)))
    await attempt(() => api.patch(`/projects/${p.id}`, { pinned: !p.pinned }))
    await refresh()
  }
  return <div class="project-tile" style={{ "--c": p.color }} onClick={close} onMouseEnter={() => warm(`/projects/${p.id}`)}>
    <Link to={`/p/${p.id}`} class="project-link"><span class="project-cloth" /><b class="truncate">{p.name}</b><span class="small muted truncate">{p.client_name}</span>
      <span class="xs faint">{p.status === "pending" ? "Pending" : p.needs > 0 ? `${plural(p.needs, "thing")} to decide` : p.code}</span></Link>
    {p.status !== "archived" && <button type="button" class={cx("pin", p.pinned && "on")} aria-pressed={p.pinned} aria-label={`Keep ${p.name} in the sidebar`} onClick={(e) => { e.stopPropagation(); void pin() }}><Pin /></button>}
  </div>
}
