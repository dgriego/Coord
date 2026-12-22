// One piece, up close: where it is, the next move, what it costs and what they pay.
import { useState } from "preact/hooks"
import { api, fileUrl } from "../api/client.ts"
import type { Component, Hub, Item, PoDetail } from "../api/types.ts"
import { signedIn } from "../me.ts"
import { quantity } from "../money/index.ts"
import { go } from "../router.tsx"
import { VendorPick } from "../screens/project/item/VendorPick.tsx"
import { addPart, editPart, moveItem, removeItem, removePart, saveItem } from "../screens/project/save.ts"
import { Action, attempt, Button, ColorPicker, EditText, FileDrop, money, MoneyField, niceDay, QtyField, Select } from "../ui/index.tsx"
import { arrived, askForYes, clientLink, type Drafted, readyParts, vendorLink, waitingParts, writeOrders } from "./acts.ts"
import { NeedCard } from "./Card.tsx"
import { OrderRows } from "./Papers.tsx"
import { Slip } from "./Slip.tsx"
import { stageOf, STAGES } from "./stage.ts"
import { answerFor, theClient, whereIs } from "./words.ts"

export function PieceGround({ hub, item: i }: { hub: Hub; item: Item }) {
  const stage = stageOf(i), step = STAGES.findIndex((s) => s.id === stage), cards = hub.cards.filter((c) => c.item_id === i.id)
  return <div class="piece-ground">
    <div class="piece-main">
      <ol class="how-real" aria-label="How real it is">{STAGES.map((s, n) => <li key={s.id} class={n < step ? "past" : n === step ? "now" : ""} {...(n === step && { "aria-current": "step" as const })}><span class={`mark ${s.id}`} style={{ "--c": i.color }} aria-hidden />{s.word}</li>)}</ol>
      {cards.map((c, n) => <NeedCard key={c.key} card={c} big={n === 0} here />)}
      <Next hub={hub} item={i} quiet={cards.length > 0} />
    </div>
    <Costs item={i} />
    <About hub={hub} item={i} />
  </div>
}

function Next({ hub, item: i, quiet }: { hub: Hub; item: Item; quiet: boolean }) {
  const { person, studio } = signedIn.value, me = person.name.split(" ")[0]!, who = theClient(hub.project.client_name), stage = stageOf(i)
  const [slip, setSlip] = useState<{ text: string; to: string } | null>(null), [orders, setOrders] = useState<Drafted[]>([]), [broken, setBroken] = useState(false)
  const parts = readyParts(i), homeless = parts.find((c) => !c.vendor_id), look = quiet ? "plain" : "primary"
  const pos = [...new Map(i.components.flatMap((c) => (c.po_id && c.vendor_name ? [[c.po_id, c.vendor_name] as const] : [])))]
  const chase = async (po: string, vendor: string): Promise<void> => { const d = await api.get<PoDetail>(`/pos/${po}`); setSlip({ to: vendor, text: `Hi! Checking on ${d.po.code}, the ${i.name}. ${d.po.eta ? `Is ${niceDay(d.po.eta)} still right?` : "When should we expect it?"} You can answer right here: ${await vendorLink(po)}` }) }
  return <section class="next"><h2>{whereIs(i, hub.project.client_name)}</h2>
    <div class="acts">
      {stage === "idea" && hub.project.status === "active" && (i.price > 0 ? <Action look={look} run={async () => { const text = await askForYes(hub, [i], me); if (text) setSlip({ text, to: who }) }}>{i.client === "declined" ? "Ask again" : `Ask ${who}`}</Action> : <p>Give it a price, then you can ask {who}.</p>)}
      {stage === "asked" && <Action look={look} run={async () => setSlip({ to: who, text: `Hi! No rush, just making sure you saw the ${i.name}. You can answer here: ${await clientLink(hub)}` })}>Nudge {who}</Action>}
      {stage === "yes" && parts.length > 0 && person.sees_costs && <Action look={look} disabled={Boolean(homeless)} run={async () => setOrders(await writeOrders(hub, parts))}>{homeless ? "Choose a vendor first" : "Write the order"}</Action>}
      {stage === "coming" && waitingParts(i).length > 0 && <><Action look={look} run={() => arrived([i])}>It arrived</Action><Button onClick={() => setBroken(!broken)}>It arrived damaged</Button></>}
      {stage === "coming" && person.sees_costs && pos.map(([po, vendor]) => <Action key={po} run={() => attempt(() => chase(po, vendor))}>Ask {vendor}</Action>)}
      {stage !== "idea" && <Button look="ghost" onClick={() => setSlip({ to: who, text: answerFor(i, hub, me) })}>Tell {who} where it is</Button>}
    </div>
    {broken && <Broken item={i} onDone={() => setBroken(false)} />}
    {orders.length > 0 && <OrderRows orders={orders} studio={studio.name} />}
    {slip && <Slip key={slip.text} text={slip.text} to={slip.to} onDone={() => setSlip(null)} />}
  </section>
}

function Broken({ item, onDone }: { item: Item; onDone: () => void }) {
  const [note, setNote] = useState(""), [photo, setPhoto] = useState<string | null>(null)
  return <div class="broken"><label class="field"><span>What's wrong with it?</span><textarea class="textarea" autofocus value={note} placeholder="Split along the back left leg" onInput={(e) => setNote(e.currentTarget.value)} /></label>
    {photo ? <img class="broken-photo" src={fileUrl(photo)} alt="The damage" /> : <FileDrop accept="image/*" onFile={async (f) => setPhoto((await api.upload(f)).id)}><b>Take a photo</b><span>The box too. Vendors ask for both.</span></FileDrop>}
    <Action look="primary" disabled={!note.trim()} run={async () => { if (await arrived([item], true, note, photo ?? undefined)) onDone() }}>Start the claim</Action></div>
}

function Costs({ item: i }: { item: Item }) {
  const { person } = signedIn.value, [name, setName] = useState("")
  const add = (): void => { if (name.trim()) { void addPart(i, name.trim(), i.components.length ? 1000 : i.qty * 1000); setName("") } }
  return <section class="costs"><h3>What it's made of</h3>
    {i.components.map((c) => <Part key={c.id} item={i} part={c} />)}
    <form class="new-part" onSubmit={(e) => { e.preventDefault(); add() }}><input class="input" aria-label="Add a part" value={name} maxLength={200} placeholder={i.components.length ? "Add its fabric, a finish, labor…" : "Add what you're buying"} onInput={(e) => setName(e.currentTarget.value)} onBlur={add} /></form>
    <dl class="pays">
      {i.costs && person.sees_costs && <><div><dt>It costs you</dt><dd class="num">{money(i.costs.cost)}</dd></div><div><dt>You make</dt><dd class="num">{money(i.costs.margin)}</dd></div></>}
      {i.agreed ? <div class="sum"><dt>They pay, agreed</dt><dd class="num">{money(i.price)}</dd></div> : <div class="sum"><MoneyField label="They pay" value={i.price} disabled={!person.sees_costs} onValue={(price) => { if (price !== null) void saveItem(i, { pricing: { mode: "fixed", price } }) }} /></div>}
      {i.agreed ? i.freight > 0 && <div><dt>Freight, estimated</dt><dd class="num">{money(i.freight)}</dd></div> : <div><MoneyField label="Freight, your best guess" value={i.freight} onValue={(freight) => { if (freight !== null) void saveItem(i, { freight }) }} /></div>}
    </dl></section>
}

function Part({ item, part: c }: { item: Item; part: Component }) {
  const { person } = signedIn.value
  if (c.locked) return <div class="part-row done"><b>{c.name}</b><span>{c.vendor_name}, {c.po_id && person.sees_costs ? <a class="pdf-link" href={`/po/${c.po_id}`} onClick={(e) => { e.preventDefault(); go(`/po/${c.po_id}`) }}>{c.po_code}</a> : c.po_code}{c.eta && c.stage !== "received" && c.stage !== "installed" ? `, due ${niceDay(c.eta)}` : ""}</span></div>
  return <div class="part-row"><EditText aria-label="Part" value={c.name} onSave={(name) => { if (name) void editPart(item, c.id, { name }) }} />
    <VendorPick part={c} onPick={(v) => void editPart(item, c.id, { vendor_id: v?.id ?? null, vendor_name: v?.name ?? null })} />
    <QtyField label="How many" value={c.qty} onValue={(qty) => { if (qty !== null) void editPart(item, c.id, { qty: quantity(qty) }) }} />
    {person.sees_costs && <MoneyField label={`Cost per ${c.unit === "ea" ? "one" : c.unit}`} value={c.unit_cost} optional onValue={(unit_cost) => void editPart(item, c.id, { unit_cost })} />}
    <Button look="ghost" aria-label={`Remove ${c.name}`} onClick={() => void removePart(item, c)}>Remove</Button></div>
}

function About({ hub, item: i }: { hub: Hub; item: Item }) {
  const back = (): void => go(`/h/${i.project_id}/${i.room_id}`, false, true)
  return <section class="about"><h3>About it</h3>
    <label class="field"><span>Name</span><EditText aria-label="Name" value={i.name} onSave={(name) => { if (name) void saveItem(i, { name }) }} /></label>
    <div class="about-look"><FileDrop accept="image/*" onFile={async (f) => { const { id } = await api.upload(f); await saveItem(i, { image: id }) }}>{i.image ? <img src={fileUrl(i.image)} alt="" /> : <b>Add a photo or fabric</b>}</FileDrop><ColorPicker value={i.color} onPick={(color) => void saveItem(i, { color })} /></div>
    <label class="field"><span>Room</span><Select aria-label="Room" value={i.room_id} options={hub.rooms.map((r) => ({ value: r.id, label: r.name }))} onPick={(room) => { go(`/h/${i.project_id}/${room}/${i.id}`, true, true); void moveItem(i, room, 0) }} /></label>
    <label class="field"><span>Notes</span><EditText multiline aria-label="Notes" value={i.notes} placeholder="Anything to remember" onSave={(notes) => void saveItem(i, { notes })} /></label>
    {Object.entries(i.specs).filter(([, v]) => v).length > 0 && <dl class="specs">{Object.entries(i.specs).filter(([, v]) => v).map(([k, v]) => <div key={k}><dt>{k}</dt><dd>{v}</dd></div>)}</dl>}
    <div class="acts">{i.source_url && <a class="btn" href={i.source_url} target="_blank" rel="noopener noreferrer">Where I found it</a>}<Button look="ghost" onClick={() => { back(); void removeItem(i) }}>Take it out</Button></div>
  </section>
}
