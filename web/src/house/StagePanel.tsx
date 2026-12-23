// Everything at one stage, and the one move that takes it to the next.
import { useState } from "preact/hooks"
import type { Hub, Item } from "../api/types.ts"
import { signedIn } from "../me.ts"
import { cents } from "../money/index.ts"
import { Action, Button, money, niceDay, plural } from "../ui/index.tsx"
import { arrived, askForYes, clientLink, type Drafted, readyParts, setInPlace, waitingParts, writeOrders } from "./acts.ts"
import { OrderRows } from "./Papers.tsx"
import { Rows } from "./Rows.tsx"
import { Slip } from "./Slip.tsx"
import { type Stage, stageOf } from "./stage.ts"
import { due, theClient } from "./words.ts"

interface Props { hub: Hub; stage: Stage; hover: string | null; onHover: (id: string | null) => void }
const sum = (items: Item[]) => cents(items.reduce((n, i) => n + i.price, 0))

export function StagePanel({ hub, stage, hover, onHover }: Props) {
  const items = hub.items.filter((i) => stageOf(i) === stage)
  const Panel = { idea: Ideas, asked: Asked, yes: Yes, coming: Coming, here: Here, in: Done }[stage]
  return <Panel hub={hub} items={items} hover={hover} onHover={onHover} />
}
type PanelProps = Omit<Props, "stage"> & { items: Item[] }

function usePicks(items: Item[], start: (i: Item) => boolean = () => true) {
  const [off, setOff] = useState(() => new Set(items.filter((i) => !start(i)).map((i) => i.id)))
  const picked = items.filter((i) => !off.has(i.id))
  return { picked, pick: { on: new Set(picked.map((i) => i.id)), flip: (id: string) => setOff((x) => { const n = new Set(x); if (!n.delete(id)) n.add(id); return n }) } }
}

function Ideas({ hub, items, ...rest }: PanelProps) {
  const ready = items.filter((i) => i.client !== "declined"), { picked, pick } = usePicks(ready, (i) => i.price > 0)
  const [said, setSaid] = useState<string | null>(null), who = theClient(hub.project.client_name), me = signedIn.value.person.name.split(" ")[0]!
  if (said) return <div class="need big"><div class="need-words"><h2>Ready for {who}</h2><p>Paste this into a text or an email. Their page opens on it, with nothing to sign in to.</p></div><Slip text={said} to={who} onDone={() => setSaid(null)} /></div>
  const free = ready.filter((i) => i.price === 0).length, asksFree = picked.some((i) => i.price === 0)
  return <><div class="lead"><h2>{picked.length === 0 ? "Pick what to show them" : `Ask ${who} about ${plural(picked.length, "piece")}`}</h2><p><span class="num">{money(sum(picked))}</span> before freight and tax.{free > 0 && ` ${plural(free, "piece")} ${free === 1 ? "has" : "have"} no price yet.`}</p>
    {hub.project.status === "active" ? <Action look="primary" size="lg" disabled={picked.length === 0 || asksFree} run={async () => setSaid(await askForYes(hub, picked, me))}>Ask for a yes</Action> : <p>You can ask once the agreement is signed.</p>}</div>
    <Rows hub={hub} items={items} brief pick={pick} {...rest} /></>
}

function Asked({ hub, items, ...rest }: PanelProps) {
  const who = theClient(hub.project.client_name), [text, setText] = useState<string | null>(null)
  return <><div class="lead"><h2>With {who}</h2><p>You'll see it here the moment they answer.</p>
    <Action look="primary" size="lg" run={async () => setText(`Hi! No rush, just making sure you saw the latest for ${hub.project.name}. You can say yes to what you love here: ${await clientLink(hub)}`)}>Give them a nudge</Action></div>
    {text && <Slip text={text} to={who} onDone={() => setText(null)} />}<Rows hub={hub} items={items} brief {...rest} /></>
}

function Yes({ hub, items, ...rest }: PanelProps) {
  const { person, studio } = signedIn.value, ready = items.filter((i) => readyParts(i).length > 0), { picked, pick } = usePicks(ready)
  const [orders, setOrders] = useState<Drafted[]>([])
  const parts = picked.flatMap(readyParts), homeless = parts.filter((c) => !c.vendor_id)
  if (orders.length) return <><div class="lead"><h2>{plural(orders.length, "order")}, one for each vendor</h2><p>Look them over, then send. Sending fixes the prices and gives each its number.</p><Button look="ghost" onClick={() => setOrders([])}>Done</Button></div><OrderRows orders={orders} studio={studio.name} /></>
  return <><div class="lead"><h2>{ready.length ? "Ready to order" : "Waiting for their payment"}</h2><p>{homeless.length ? `Say who makes the ${homeless[0]!.name} first.` : ready.length ? "Coord writes one order for each vendor, with the right address on each." : "Nothing is ordered with your money. Record the payment under Needs you, and these are ready."}</p>
    {ready.length > 0 && (person.sees_costs ? <Action look="primary" size="lg" disabled={parts.length === 0 || homeless.length > 0} run={async () => setOrders(await writeOrders(hub, parts))}>Write the orders</Action> : <p>Someone who sees costs can order these.</p>)}</div>
    <Rows hub={hub} items={items} {...(ready.length === items.length && { pick })} {...rest} /></>
}

function Coming({ hub, items, ...rest }: PanelProps) {
  const sorted = [...items].sort((a, b) => (due(a) ?? "9").localeCompare(due(b) ?? "9")), { picked, pick } = usePicks(sorted, () => false)
  const day = hub.project.install_date, late = day ? items.filter((i) => (due(i) ?? "") > day).length : 0, unknown = items.filter((i) => !due(i)).length
  return <><div class="lead"><h2>{late ? `${plural(late, "piece")} won't make install day` : day && !unknown ? "Everything lands before install day" : "On the way"}</h2><p>{sorted[0] && due(sorted[0]) ? `Next: ${sorted[0].name}, ${niceDay(due(sorted[0])!)}.` : ""}{unknown > 0 && ` ${plural(unknown, "piece")} ${unknown === 1 ? "has" : "have"} no date yet.`} Tick what the truck brought.</p>
    <Action look="primary" size="lg" disabled={picked.length === 0} run={() => arrived(picked.filter((i) => waitingParts(i).length))}>{picked.length ? `${plural(picked.length, "piece")} arrived` : "It arrived"}</Action></div>
    <Rows hub={hub} items={sorted} pick={pick} {...rest} /></>
}

function Here({ hub, items, ...rest }: PanelProps) {
  const rooms = hub.rooms.map((r) => { const all = hub.items.filter((i) => i.room_id === r.id && i.client !== "declined"); return { r, here: all.filter((i) => stageOf(i) === "here").length, missing: all.filter((i) => !["here", "in"].includes(stageOf(i))).length } }).filter((x) => x.here)
  return <><div class="lead"><h2>In the warehouse</h2><p>{rooms.filter((x) => x.missing === 0).length ? `${rooms.filter((x) => x.missing === 0).map((x) => x.r.name).join(" and ")} can go in now.` : "Each room still waits for something."}</p></div>
    <ul class="paper-rows">{rooms.map(({ r, here, missing }) => <li key={r.id} class="paper-row"><b>{r.name}</b><span>{plural(here, "piece")} here{missing ? `, ${missing} still missing` : ", nothing missing"}</span><Action look={missing ? "plain" : "primary"} run={() => setInPlace(r.id)}>{missing ? "Put in what's here" : "It's all in place"}</Action></li>)}</ul>
    <Rows hub={hub} items={items} {...rest} /></>
}
const Done = ({ hub, items, ...rest }: PanelProps) => <><div class="lead"><h2>In place</h2><p>{plural(items.length, "piece")} exactly where you pictured.</p></div><Rows hub={hub} items={items} brief {...rest} /></>
