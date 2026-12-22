// One project. The picture answers "where are we?", the ribbon under it answers "what's next?".
import { useEffect, useMemo, useState } from "preact/hooks"
import { api, fileUrl } from "../api/client.ts"
import { useData } from "../api/data.ts"
import type { Hub, Item } from "../api/types.ts"
import { signedIn } from "../me.ts"
import { cents } from "../money/index.ts"
import { go, match, query } from "../router.tsx"
import { addRoom, hubPath, saveProject } from "../screens/project/save.ts"
import { daysUntil } from "../screens/project/words.ts"
import { Action, Button, cx, EditText, money, niceDay, plural } from "../ui/index.tsx"
import { kindOf } from "./Facade.tsx"
import { Cards } from "./Card.tsx"
import { Papers, Sketch } from "./Papers.tsx"
import { PieceGround } from "./PieceGround.tsx"
import { RoomGround } from "./RoomGround.tsx"
import { Scene } from "./Scene.tsx"
import { Slip } from "./Slip.tsx"
import { type Stage, stageOf, STAGES, roomsOf } from "./stage.ts"
import { StagePanel } from "./StagePanel.tsx"
import { theClient, weeklyNote } from "./words.ts"
import { clientLink } from "./acts.ts"
import { World } from "./World.tsx"

type See = "needs" | "start" | Stage | "papers" | "note"
export function House({ params }: { params: Record<string, string> }) {
  const { id, room, item } = params as { id: string; room?: string; item?: string }
  const { data: hub, error } = useData<Hub>(hubPath(id))
  const [hover, setHover] = useState<string | null>(null)
  const rooms = useMemo(() => (hub ? roomsOf(hub, fileUrl) : []), [hub])
  const asked = query.value.get("see") as See | null
  const [see, setSee] = useState<See | null>(asked)
  useEffect(() => { if (asked) setSee(asked) }, [asked])
  // Escape steps back out, one doorway at a time.
  useEffect(() => {
    const key = (e: KeyboardEvent): void => {
      if (e.key !== "Escape" || e.defaultPrevented || (e.target as Element).closest?.("input, textarea, select, dialog")) return
      // Asked at the keypress, so two quick presses go two doorways.
      const at = match("/h/:id/:room?/:item?")
      if (at) go(at.item ? `/h/${at.id}/${at.room}` : at.room ? `/h/${at.id}` : "/", false, Boolean(at.room))
    }
    addEventListener("keydown", key)
    return () => removeEventListener("keydown", key)
  }, [])
  if (!hub) return error ? <World steps={[{ to: "/", label: "The street" }]} title="This house isn't here" picture={null} say={null}><p>It may have been deleted. {error.message}</p></World> : <World steps={[{ to: "/", label: "The street" }]} title=" " picture={null} say={null}>{null}</World>

  const p = hub.project, { today } = signedIn.value
  const inRoom = hub.rooms.find((r) => r.id === room), piece = hub.items.find((i) => i.id === item)
  const counts = new Map(STAGES.map((s) => [s.id, hub.items.filter((i) => stageOf(i) === s.id).length]))
  const at: See = see ?? (hub.items.length === 0 && hub.cards.length === 0 ? "start" : hub.cards.length ? "needs" : (["asked", "yes", "idea", "coming"] as const).find((s) => counts.get(s)) ?? "papers")
  const only = inRoom ? null : at === "needs" ? "lit" : at === "papers" || at === "note" || at === "start" ? null : at
  const steps = [{ to: "/", label: "The street" }, ...(inRoom ? [{ to: `/h/${id}`, label: p.name }] : []), ...(piece && inRoom ? [{ to: `/h/${id}/${room}`, label: inRoom.name }] : [])]
  const left = p.install_date ? daysUntil(p.install_date, today) : null
  const total = (k: "planned" | "approved" | "paid") => cents(hub.rooms.reduce((n, r) => n + r.money[k], 0))
  const scene = <div class={cx(p.status === "pending" && "sketching")}><Scene rooms={rooms} color={p.color} flat={kindOf(p) === "flat"} name={p.name} room={inRoom?.id} piece={piece?.id} only={see === null || hub.items.length === 0 ? null : only} hover={hover} onHover={setHover}
    onRoom={(r) => go(`/h/${id}/${r}`, false, true)} onPiece={(k) => go(`/h/${id}/${k.room}/${k.id}`, false, true)} /></div>

  if (piece && inRoom) return <World steps={steps} title={piece.name} picture={scene} say={{ hub, room }} deep><PieceGround key={piece.id} hub={hub} item={piece} /></World>
  if (inRoom) return <World steps={steps} title={inRoom.name} sub={<RoomMoney hub={hub} id={inRoom.id} />} picture={scene} say={{ hub, room }}><RoomGround hub={hub} room={inRoom} hover={hover} onHover={setHover} /></World>

  const tab = (to: See, label: string, n: number | null, mark?: Stage) => <button key={to} type="button" class={cx("tab", to === "needs" && "lamp")} aria-pressed={at === to} onClick={() => setSee(to)}>{mark && <span class={cx("mark", mark)} style={{ "--c": p.color }} aria-hidden />}{label}{n !== null && <b class="num">{n}</b>}</button>
  return <World steps={steps} title={<EditText aria-label="Project name" value={p.name} onSave={(name) => { if (name) void saveProject(id, { name }) }} />}
    sub={<>For {theClient(p.client_name)}. {p.install_date ? <>Install {niceDay(p.install_date)}{left !== null && left >= 0 && `, in ${plural(left, "day")}`}. </> : p.status === "active" && "No install day yet. "}{total("planned") > 0 && <span class="line"><span class="num">{money(total("planned"))}</span> planned, <span class="num">{money(total("paid"))}</span> paid.</span>}</>}
    picture={scene} say={{ hub }}>
    <div class="ribbon" role="group" aria-label="What to look at">
      {hub.cards.length > 0 && tab("needs", "Needs you", hub.cards.length)}
      {STAGES.map((s) => counts.get(s.id)! > 0 && tab(s.id, s.word, counts.get(s.id)!, s.id))}
      <span class="ribbon-gap" />{p.status === "active" && tab("note", "Weekly note", null)}{tab("papers", "Papers", null)}
    </div>
    {p.status === "pending" && at !== "papers" && <Sketch hub={hub} />}
    {at === "start" ? <div class="lead"><h2>{hub.rooms.length ? "Step into a room and start" : "Which room comes first?"}</h2><p>{hub.rooms.length ? "Or say it from here: “linen sofa for the living room”. Paste a link, or a whole list from a spreadsheet." : ""}</p></div> : at === "needs" ? <Needs hub={hub} /> : at === "papers" ? <Papers hub={hub} /> : at === "note" ? <Note hub={hub} /> : <StagePanel key={at} hub={hub} stage={at} hover={hover} onHover={setHover} />}
    {hub.rooms.length === 0 && <AddRoom id={id} />}
  </World>
}

const RoomMoney = ({ hub, id }: { hub: Hub; id: string }) => {
  const r = hub.rooms.find((x) => x.id === id)!, over = r.money.planned - r.budget
  return <>{r.budget === 0 ? <><span class="num">{money(r.money.planned)}</span> planned.</> : over > 0 ? <><b class="num">{money(cents(over))}</b> over its {money(r.budget)} budget.</> : <><span class="num">{money(r.money.planned)}</span> of {money(r.budget)}, <span class="num">{money(cents(-over))}</span> left.</>}</>
}

const Needs = ({ hub }: { hub: Hub }) => <Cards cards={hub.cards.filter((c) => c.kind !== "onboarding")} />

function Note({ hub }: { hub: Hub }) {
  const { person } = signedIn.value, [text, setText] = useState<string | null>(null), who = theClient(hub.project.client_name)
  return <div class="need big"><div class="need-words"><h2>This week's note to {who}</h2><p>Written from what really happened, so they don't have to ask. No costs in it.</p></div>
    {text === null ? <div class="acts"><Action look="primary" run={async () => setText(weeklyNote(hub, person.name.split(" ")[0]!, await clientLink(hub)))}>Write it for me</Action></div> : <Slip text={text} to={who} />}</div>
}

export function AddRoom({ id }: { id: string }) {
  return <div class="acts">{["Living room", "Kitchen", "Primary bedroom", "Bathroom", "Entry"].map((n) => <Button key={n} onClick={() => void addRoom(id, n)}>{n}</Button>)}</div>
}
export const itemPath = (i: Item): string => `/h/${i.project_id}/${i.room_id}/${i.id}`
export const reloadItem = (id: string): Promise<Item> => api.get<Item>(`/items/${id}`)
