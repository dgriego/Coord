import "../../styles/daybook.css"
import { useLayoutEffect, useState } from "preact/hooks"
import { useData } from "../../api/data.ts"
import type { Daybook, ProjectCard } from "../../api/types.ts"
import { signedIn, team } from "../../me.ts"
import { go, goTo } from "../../router.tsx"
import { Button, cx, Empty, Ghost, plural, Segmented } from "../../ui/index.tsx"
import { Clear, daypart, Room } from "./Clear.tsx"
import { daybookPath, onlyMine, setOnlyMine } from "./data.ts"
import { Arriving, byProject, Desk } from "./Desk.tsx"
import { FocusCard } from "./FocusCard.tsx"
import { useMoves } from "./useMoves.ts"

const HELLO = { morning: "Good morning", midday: "Hello", afternoon: "Good afternoon", evening: "Good evening" }

export default function DaybookScreen(_: { params: Record<string, string> }) {
  const { person, today } = signedIn.value
  const { data, error } = useData<Daybook>(daybookPath.value)
  const projects = useData<ProjectCard[]>("/projects").data
  const date = new Date(`${today}T12:00:00`).toLocaleDateString("en-US", { weekday: "long", month: "long", day: "numeric" })
  return <div class="page daybook">
    <header class="greet">
      <div class="grow"><p class="muted">{date}</p><h1>{HELLO[daypart()]}, {person.name.split(" ")[0]}</h1></div>
      {team.value.length > 1 && <Segmented label="Whose work" value={onlyMine.value ? "mine" : "all"} onPick={(v) => setOnlyMine(v === "mine")} options={[{ value: "all", label: "Whole studio" }, { value: "mine", label: "Just mine" }]} />}
    </header>
    {data && data.good_news.length > 0 && <GoodNews rows={data.good_news} />}
    {!data ? error ? <Empty title="The Daybook didn't open"><p>{error.message}</p></Empty> : <Ghost height={420} />
      : projects?.length === 0 && data.cards.length === 0 ? <div class="desk is-clear"><FirstDay /></div> : <Deck day={data} />}
  </div>
}

const GoodNews = ({ rows }: { rows: Daybook["good_news"] }) => <ul class="good-news" aria-label="Good news">{rows.slice(0, 3).map((r) => <li key={r.text}>
  {r.target ? <button type="button" onClick={() => goTo(r.target!)}>{r.text}</button> : r.text}
</li>)}</ul>

function Deck({ day }: { day: Daybook }) {
  const groups = byProject(day.cards), all = groups.flat()
  const [picked, pick] = useState<string | null>(null)
  const at = Math.max(0, all.findIndex((c) => c.key === picked)), card = all[at]
  // The next card down is usually the same project, so your head stays in one place.
  const { move, snooze, leavingFor } = useMoves((gone) => pick(all[all.indexOf(gone) + 1]?.key ?? all[0]?.key ?? null))
  useKeys({ step: (n) => pick(all[Math.min(all.length - 1, Math.max(0, at + n))]?.key ?? null), snooze: () => { if (card) void snooze(card) } })
  return <div class={cx("desk", !card && "is-clear")}>
    <div class="deck-side">
      {card ? <div class="deck" data-under={Math.min(2, all.length - 1)}><FocusCard key={card.key} card={card} leaving={leavingFor(card)} onMove={(m, a) => void move(card, m, a)} onSnooze={() => void snooze(card)} /></div>
        : <Clear>{day.snoozed > 0 && <p class="small faint">{plural(day.snoozed, "card")} coming back later</p>}</Clear>}
      {card && <Ticks done={day.cleared_today} left={all.length} />}
    </div>
    <aside class="desk-side" aria-label="Everything on your desk">
      <Desk groups={groups} current={card?.key} onPick={(key) => { pick(key); document.querySelector(".deck")?.scrollIntoView({ block: "nearest" }) }} />
      <Arriving rows={day.arriving} />
    </aside>
  </div>
}

/** A mark for each card, filled in as you go. */
const Ticks = ({ done, left }: { done: number; left: number }) => <div class="ticks">
  <span class="tick-row" role="img" aria-label={`${done} done today, ${left} to go`}>{Array.from({ length: Math.min(24, done + left) }, (_, i) => <i key={i} class={i < done ? "on" : ""} />)}</span>
  <span class="keys"><kbd>J</kbd><kbd>K</kbd> look through<kbd>S</kbd> tomorrow</span>
</div>

const press = (): void => document.querySelector<HTMLElement>(".focus-moves .primary")?.click()
function useKeys({ step, snooze }: { step: (n: number) => void; snooze: () => void }): void {
  // In step with what's drawn, so a held key never works from the card before.
  useLayoutEffect(() => {
    const onKey = (e: KeyboardEvent): void => {
      if (e.metaKey || e.ctrlKey || e.altKey || !(e.target instanceof Element) || e.target.closest("input, textarea, select, dialog, [popover]")) return
      const act = { j: () => step(1), ArrowDown: () => step(1), k: () => step(-1), ArrowUp: () => step(-1), s: snooze, Enter: press }[e.key]
      if (!act || (e.key === "Enter" && e.target.closest("button, a"))) return
      e.preventDefault()
      act()
    }
    addEventListener("keydown", onKey)
    return () => removeEventListener("keydown", onKey)
  })
}

const FirstDay = () => <section class="clear" data-part={daypart()}>
  <Room part={daypart()} />
  <div class="clear-words"><h2>Every room starts empty</h2><p>Add a project and its rooms. From then on, whatever needs you shows up here.</p><Button look="primary" size="lg" onClick={() => go("/new")}>Start a project</Button></div>
</section>

