// Home. Your projects stand in a row, and the lights that are on are the things that need you.
import { useEffect, useRef, useState } from "preact/hooks"
import { useData, warm } from "../api/data.ts"
import type { Daybook, ProjectCard } from "../api/types.ts"
import { signedIn } from "../me.ts"
import { go } from "../router.tsx"
import { hubPath } from "../screens/project/save.ts"
import { Button, cx, plural } from "../ui/index.tsx"
import { Cards } from "./Card.tsx"
import { Facade, frontage, kindOf, Lot, Shop } from "./Facade.tsx"
import { hourNow } from "./sky.ts"
import { World } from "./World.tsx"

const HELLO = { night: "Good evening", dawn: "Good morning", day: new Date().getHours() < 12 ? "Good morning" : "Good afternoon", dusk: "Good evening" }
export function Neighborhood() {
  const { person, studio } = signedIn.value, first = person.name.split(" ")[0]!
  const { data: projects } = useData<ProjectCard[]>("/projects"), { data: book } = useData<Daybook>("/daybook")
  const [shown, setShown] = useState<string | null>(null)
  const cards = book?.cards ?? [], now = cards.find((c) => c.key === shown) ?? cards[0], own = cards.filter((c) => !c.project_id).length
  // The house you are being asked about walks into view.
  const row = useRef<HTMLDivElement>(null)
  useEffect(() => { row.current?.querySelector(".now")?.scrollIntoView({ inline: "center", block: "nearest" }) }, [now?.key, projects?.length])
  const lights = (p: ProjectCard): number => cards.filter((c) => c.project_id === p.id).length
  const title = !book ? " " : cards.length === 0 && projects?.length ? `Lights out, ${first}.` : `${HELLO[hourNow()]}, ${first}.`
  const sub = !book ? "" : cards.length === 0 ? (projects?.length ? "Nothing needs you. Go and choose a fabric." : "Your neighborhood is empty.") : `The lights are on where something needs you. ${plural(cards.length, "thing")} to do.`
  return <World steps={[]} title={title} sub={sub} picture={<div class="neighborhood" ref={row}><div class="houses">
    <a class={cx("plot own", now && !now.project_id && "now")} href="/studio" style={{ "--w": 150 }} onClick={(e) => { e.preventDefault(); go("/studio") }}><Shop name={studio.name} lights={own} /><b>{studio.name}</b><span>{own ? `${own} to do` : "Your studio"}</span></a>
    {projects?.map((p) => <a key={p.id} class={cx("plot", now?.project_id === p.id && "now")} href={`/h/${p.id}`} style={{ "--w": frontage(kindOf(p)) }} onMouseEnter={() => warm(hubPath(p.id))} onFocus={() => warm(hubPath(p.id))} onClick={(e) => { if (e.metaKey || e.ctrlKey) return; e.preventDefault(); go(`/h/${p.id}`) }}>
      <Facade kind={kindOf(p)} color={p.color} lights={lights(p)} sketch={p.status === "pending"} /><b>{p.name}</b><span>{p.status === "pending" ? "Still a sketch" : lights(p) ? `${lights(p)} to do` : "All quiet"}</span></a>)}
    {projects && <a class="plot lot" href="/new" style={{ "--w": 110 }} onClick={(e) => { e.preventDefault(); go("/new") }}><Lot /><b>New house</b><span>Empty lot</span></a>}
  </div></div>}>
    <div class="two"><div>{projects?.length === 0 && <div class="lead"><h2>Every project is a house</h2><p>Name it, pick its rooms, and fill them one piece at a time. Each piece starts as a pencil sketch and turns real as your client says yes, you order it, and it arrives.</p><div class="acts"><Button look="primary" onClick={() => go("/new")}>Put up the first house</Button>{person.owner && <Button onClick={() => go("/settings/billing")}>Set your tax and markup</Button>}</div></div>}
      {cards.length > 0 && <Cards cards={cards} home={studio.name} onShow={setShown} />}
      {book && !now && book.cleared_today > 0 && <p>You cleared {plural(book.cleared_today, "thing")} today.</p>}</div>
      {book && <div class="news">
        {projects && projects.length > 0 && <Button onClick={() => go("/orders")}>Every order, everywhere</Button>}
        {book.arriving.length > 0 && <section><h3>Arriving this week</h3><ul>{book.arriving.slice(0, 7).map((r) => <li key={r.text}>{r.text}</li>)}</ul></section>}
        {book.good_news.length > 0 && <section><h3>Good news</h3><ul>{book.good_news.map((r) => <li key={r.text}>{r.text}</li>)}</ul></section>}
      </div>}</div>
  </World>
}
