// At the top of an open piece: where it is, in a sentence, and the one move that takes it further.
import { useState } from "preact/hooks"
import { api, fileUrl } from "../api/client.ts"
import type { Hub, Item, PoDetail } from "../api/types.ts"
import { signedIn } from "../me.ts"
import { Action, attempt, Button, FileDrop, niceDay } from "../ui/index.tsx"
import { arrived, askForYes, clientLink, type Drafted, readyParts, vendorLink, waitingParts, writeOrders } from "./acts.ts"
import { NeedCard } from "./Card.tsx"
import { OrderRows } from "./Papers.tsx"
import { Slip } from "./Slip.tsx"
import { stageOf } from "./stage.ts"
import { answerFor, theClient, whereIs } from "./words.ts"

export function NextMove({ hub, item }: { hub: Hub; item: Item }) {
  const cards = hub.cards.filter((c) => c.item_id === item.id)
  return <div class="next-move">{cards.map((c, n) => <NeedCard key={c.key} card={c} big={n === 0} here />)}<Next hub={hub} item={item} quiet={cards.length > 0} /></div>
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
