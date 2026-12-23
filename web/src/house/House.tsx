// One project. A small picture of the house up top, and under it every room with what's going in it.
import { lazy, Suspense } from "preact/compat"
import { useEffect, useMemo, useState } from "preact/hooks"
import { fileUrl } from "../api/client.ts"
import { useData } from "../api/data.ts"
import type { Hub, Item } from "../api/types.ts"
import { signedIn } from "../me.ts"
import { cents } from "../money/index.ts"
import { back, canGoBack, go, match, query } from "../router.tsx"
import { ItemSheet } from "../screens/project/item/index.tsx"
import { picked } from "../screens/project/ItemCard.tsx"
import { PickBar, Wall } from "../screens/project/Overview.tsx"
import { Rail } from "../screens/project/Rail.tsx"
import { hubPath, saveProject } from "../screens/project/save.ts"
import { daysUntil } from "../screens/project/words.ts"
import { cx, EditText, money, niceDay, plural } from "../ui/index.tsx"
import { Cards, NeedCard } from "./Card.tsx"
import { Clock } from "./Clock.tsx"
import { Crew } from "./Crew.tsx"
import { Picture } from "./Drawn.tsx"
import { NextMove } from "./NextMove.tsx"
import { Papers, Sketch } from "./Papers.tsx"
import { Scene } from "./Scene.tsx"
import { itemPath, roomsOf, type Stage, stageOf, STAGES } from "./stage.ts"
import { StagePanel } from "./StagePanel.tsx"
import { theClient } from "./words.ts"
import { World } from "./World.tsx"

const Schedules = lazy(() => import("../screens/schedules/ProjectTab.tsx"))
const CARDS = { to: itemPath, picture: (i: Item) => <Picture item={i} /> }
type See = "rooms" | "needs" | Stage | "schedules" | "papers"
const HOME = [{ to: "/", label: "The neighborhood" }]
const toRoom = (id: string): void => document.getElementById(`room-${id}`)?.scrollIntoView({ behavior: "smooth", block: "start" })

export function House({ params }: { params: Record<string, string> }) {
  const { id, room, item } = params as { id: string; room?: string; item?: string }
  const { data: hub, error } = useData<Hub>(hubPath(id))
  const [hover, setHover] = useState<string | null>(null)
  const rooms = useMemo(() => (hub ? roomsOf(hub, fileUrl) : []), [hub])
  const asked = query.value.get("see") as See | null, [at, turnTo] = useState<See>(asked ?? "rooms")
  useEffect(() => { if (asked) turnTo(asked) }, [asked])
  // Kept in the address, so coming back from a schedule or an order lands where you left.
  const setAt = (to: See): void => { turnTo(to); go(`/h/${id}${to === "rooms" ? "" : `?see=${to}`}`, true, true) }
  useEffect(() => { if (hub && room && !item) toRoom(room) }, [room, hub === undefined])
  useEffect(() => () => { picked.value = null }, [])
  // Escape goes back to the neighborhood, unless there's something closer to put down first.
  useEffect(() => {
    const key = (e: KeyboardEvent): void => {
      if (e.key !== "Escape" || e.defaultPrevented || (e.target as Element).closest?.("input, textarea, select, dialog") || match("/h/:id/:room?/:item?")?.item) return
      if (picked.value) picked.value = null
      else go("/")
    }
    addEventListener("keydown", key)
    return () => removeEventListener("keydown", key)
  }, [])
  if (!hub) return <World steps={HOME} title={error ? "This house isn't here" : " "} picture={null} say={null}>{error && <p>It may have been deleted. {error.message}</p>}</World>

  const p = hub.project, { today } = signedIn.value, cards = hub.cards.filter((c) => c.kind !== "onboarding")
  const piece = hub.items.find((i) => i.id === item), count = (s: Stage): number => hub.items.filter((i) => stageOf(i) === s).length
  const left = p.install_date ? daysUntil(p.install_date, today) : null
  const total = (k: "planned" | "paid") => cents(hub.rooms.reduce((n, r) => n + r.money[k], 0))
  const only = at === "needs" ? "lit" : at === "rooms" || at === "schedules" || at === "papers" ? null : at
  const close = (): void => { if (canGoBack.value) back(); else go(`/h/${id}`, true, true) }
  const walkTo = (r: string): void => { setAt("rooms"); requestAnimationFrame(() => toRoom(r)) }
  const tab = (to: See, label: string, n?: number, mark?: Stage) => <button key={to} type="button" class={cx("tab", to === "needs" && "lamp")} aria-pressed={at === to} onClick={() => setAt(to)}>{mark && <span class={cx("mark", mark)} style={{ "--c": p.color }} aria-hidden />}{label}{n !== undefined && <b class="num">{n}</b>}</button>

  return <><World beside steps={HOME} title={<EditText aria-label="Project name" value={p.name} onSave={(name) => { if (name) void saveProject(id, { name }) }} />}
    sub={<>For {theClient(p.client_name)}. {p.install_date ? <>Install {niceDay(p.install_date)}{left !== null && left >= 0 && `, in ${plural(left, "day")}`}. </> : p.status === "active" && "No install day yet. "}{total("planned") > 0 && <span class="line"><span class="num">{money(total("planned"))}</span> planned, <span class="num">{money(total("paid"))}</span> paid.</span>}</>}
    clock={p.status === "active" && <Clock project={p} time={hub.time} />}
    tools={<Crew project={p} />}
    picture={rooms.length > 0 && <div class={cx(p.status === "pending" && "sketching")}><Scene rooms={rooms} house={p.house} color={p.color} name={p.name} only={only} hover={hover} onHover={setHover} onRoom={walkTo} /></div>} say={{ hub }}>
    <div class="ribbon" role="group" aria-label="What to look at">
      {tab("rooms", "Rooms")}{cards.length > 0 && tab("needs", "Needs you", cards.length)}
      {STAGES.map((s) => count(s.id) > 0 && tab(s.id, s.word, count(s.id), s.id))}
      <span class="ribbon-gap" />{tab("schedules", "Schedules")}{tab("papers", "Papers")}
    </div>
    {p.status === "pending" && at !== "papers" && at !== "schedules" && <Sketch hub={hub} />}
    {at === "rooms" ? <div class="overview"><Wall hub={hub} look={CARDS} />
        <div class="beside-rooms">{cards.length > 0 && <section class="lit-now" aria-label="Needs you"><NeedCard key={cards[0]!.key} card={cards[0]!} big />{cards.length > 1 && <button type="button" class="more" onClick={() => setAt("needs")}>And {plural(cards.length - 1, "more thing")}</button>}</section>}<Rail hub={hub} /></div></div>
      : at === "needs" ? <Cards cards={cards} /> : at === "schedules" ? <Suspense fallback={null}><Schedules hub={hub} /></Suspense> : at === "papers" ? <Papers hub={hub} /> : <StagePanel key={at} hub={hub} stage={at} hover={hover} onHover={setHover} />}
  </World>
    {picked.value && <PickBar hub={hub} chosen={hub.items.filter((i) => picked.value!.has(i.id))} />}
    {piece && <ItemSheet key={piece.id} item={piece} hub={hub} onClose={close} next={<NextMove hub={hub} item={piece} />} />}
  </>
}
