// Your own building: the studio's to-dos, everyone in it, and who you buy from.
import { api } from "../api/client.ts"
import { forgetEverything, useData } from "../api/data.ts"
import type { Daybook, ProjectCard, Task, Vendor } from "../api/types.ts"
import { me, personById, signedIn } from "../me.ts"
import { go, query } from "../router.tsx"
import { save } from "../screens/project/save.ts"
import { Action, Button, plural, relativeDay } from "../ui/index.tsx"
import { NeedCard } from "./Card.tsx"
import { Shop } from "./Facade.tsx"
import { World } from "./World.tsx"

export function Studio() {
  const { studio, person, people, today } = signedIn.value, gone = useData<ProjectCard[]>("/projects?archived=1").data ?? [], tasks = useData<Task[]>("/tasks").data ?? [], vendors = useData<Vendor[]>("/vendors").data ?? []
  const cards = (useData<Daybook>("/daybook").data?.cards ?? []).filter((c) => !c.project_id && !c.task), wanted = query.value.get("vendor")
  const flip = (t: Task): Promise<boolean> => save(() => api.patch(`/tasks/${t.id}`, { done: !t.done }))
  const leave = async (): Promise<void> => { await api.post("/logout"); forgetEverything(); go("/", true); me.value = null }
  return <World steps={[{ to: "/", label: "The neighborhood" }]} title={studio.name} sub={`${plural(people.filter((p) => p.active).length, "person", "people")} and ${plural(vendors.length, "vendor")}.`} beside picture={<div class="own-shop"><Shop name={studio.name} lights={cards.length} /></div>}>
    {cards.map((c) => <NeedCard key={c.key} card={c} big />)}
    <div class="papers">
      <section><h3>To do</h3>{tasks.length === 0 && <p>Nothing. Type a to-do in the line above, like “call the framer friday”.</p>}
        <ul class="paper-rows">{tasks.map((t) => <li key={t.id} class="paper-row"><label class="todo"><input type="checkbox" checked={t.done !== null} onChange={() => void flip(t)} /><b class={t.done ? "crossed" : ""}>{t.name}</b></label><span>{[t.due && relativeDay(t.due, today), personById(t.assignee)?.name].filter(Boolean).join(", ")}</span></li>)}</ul></section>
      <section><h3>Vendors</h3><ul class="paper-rows">{[...vendors].sort((a, b) => Number(b.id === wanted) - Number(a.id === wanted) || b.open_orders - a.open_orders).map((v) => <li key={v.id} class="paper-row"><b>{v.name}</b><span>{v.open_orders ? plural(v.open_orders, "open order") : "Nothing open"}{v.ack_days !== null && `, confirms in about ${plural(v.ack_days, "day")}`}</span>{v.email && <a class="pdf-link" href={`mailto:${v.email}`}>Email</a>}</li>)}</ul></section>
      <section><h3>Here with you</h3><ul class="paper-rows">{people.filter((p) => p.active).map((p) => <li key={p.id} class="paper-row"><b>{p.name}</b><span>{p.title}{!p.sees_costs && ", doesn't see costs"}</span></li>)}</ul></section>
      {gone.length > 0 && <section><h3>Moved out</h3><ul class="paper-rows">{gone.map((p) => <li key={p.id} class="paper-row"><b>{p.name}</b><span>{p.client_name}</span><Button look="ghost" onClick={() => go(`/h/${p.id}`)}>Open</Button></li>)}</ul></section>}
      <section><h3>How you run it</h3><p>What you bill, your tax and markup, your contract, your team and vendors.</p><div class="acts">{person.owner && <Button onClick={() => go("/settings/billing")}>How you bill</Button>}<Button onClick={() => go("/settings/team")}>Team</Button><Button onClick={() => go("/settings/contracts")}>Contracts</Button><Button onClick={() => go("/settings/vendors")}>Vendors</Button><Button onClick={() => go(person.owner ? "/settings/studio" : "/settings/types")}>Everything else</Button><Action look="ghost" run={leave}>Sign out, {person.name.split(" ")[0]}</Action></div></section>
    </div>
  </World>
}
