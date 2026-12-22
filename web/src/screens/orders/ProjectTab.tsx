// A project's orders: what's ready to place, then every order and where it is.
import { ArrowRight, Columns3 } from "lucide-preact"
import { api } from "../../api/client.ts"
import { refresh, useData, warm } from "../../api/data.ts"
import type { Component, Hub, Item, Po } from "../../api/types.ts"
import { signedIn, team } from "../../me.ts"
import { formatQuantity } from "../../money/index.ts"
import { go, Link } from "../../router.tsx"
import { Action, cx, Empty, Ghost, money, Pill, plural, Swatch, toast } from "../../ui/index.tsx"
import { orderSays } from "../proposals/words.ts"
import "../../styles/docs.css"
import "../../styles/orders.css"

type Ready = { item: Item; part: Component }
/** One order each: a vendor, and where it ships. The same grouping the server makes. */
function groups(items: Item[]): { key: string; vendor: string | null; shipTo: string; lines: Ready[] }[] {
  const out = new Map<string, Ready[]>()
  for (const item of items) for (const part of item.components) {
    if (part.stage !== "to_order" || part.po_id) continue
    const key = `${part.vendor_id ?? ""}|${part.ship_to}`
    out.set(key, [...(out.get(key) ?? []), { item, part }])
  }
  return [...out].map(([key, lines]) => ({ key, vendor: lines[0]!.part.vendor_name, shipTo: lines[0]!.part.ship_to, lines }))
}

function ReadyToOrder({ hub }: { hub: Hub }) {
  const all = groups(hub.items), ready = all.filter((g) => g.vendor), without = all.filter((g) => !g.vendor).flatMap((g) => g.lines)
  if (all.length === 0) return null
  const can = signedIn.value.person.sees_costs
  const make = async (): Promise<void> => {
    const made = await api.post<Po[]>(`/projects/${hub.project.id}/pos`, { component_ids: ready.flatMap((g) => g.lines.map((l) => l.part.id)) })
    if (made.length === 1) go(`/po/${made[0]!.id}`)
    else toast(`${made.length} orders ready to check and send`)
    await refresh()
  }
  const buyers = team.value.filter((p) => p.sees_costs).map((p) => p.name.split(" ")[0])
  return <section class="card ready" aria-label="Ready to order">
    <header><div><h2>Paid for and ready to order</h2></div>
      {ready.length > 0 && (can ? <Action look="primary" size="lg" run={make}>Make {plural(ready.length, "order")}</Action> : <span class="muted small">{buyers.slice(0, 2).join(" or ")} can place these</span>)}</header>
    <div class="ready-groups">{ready.map((g) => <article key={g.key}>
      <h3>{g.vendor}</h3>
      {g.lines.map(({ item, part }) => <div key={part.id} class="ready-line"><Swatch color={item.color} image={item.image} weave={part.com} /><span class="grow"><span class="truncate">{part.name}</span><span class="muted xs truncate">{item.name}</span></span><span class="num muted small">{formatQuantity(part.qty)} {part.unit}</span></div>)}
      {g.shipTo && <p class="muted xs">Ships to {g.shipTo.split(",")[0]}</p>}
    </article>)}</div>
    {without.length > 0 && <p class="ready-missing">{plural(without.length, "piece")} can't go yet without a vendor: {without.map(({ item }, i) => <>{i > 0 && ", "}<Link key={item.id} to={`/item/${item.id}`}>{item.name}</Link></>)}</p>}
  </section>
}

function OrderRow({ po }: { po: Po }) {
  const says = orderSays(po, signedIn.value.today), off = po.status === "cancelled"
  return <Link to={`/po/${po.id}`} class={cx("doc-row", off && "faded")} onMouseEnter={() => warm(`/pos/${po.id}`)}>
    <span class="mono doc-code">{po.code}</span>
    <span class="grow"><b class="truncate">{po.vendor_name}</b>{!off && <span class="muted small">{plural(po.lines, "line")}</span>}</span>
    <Pill tone={says.tone}>{says.text}</Pill>
    {po.total !== null && !off && <span class="num doc-total">{money(po.total)}</span>}
  </Link>
}

export default function ProjectTab({ hub }: { hub: Hub }) {
  const { data } = useData<Po[]>(`/projects/${hub.project.id}/pos`)
  if (!data) return <Ghost height={220} />
  const nothing = data.length === 0 && groups(hub.items).length === 0
  if (nothing) return <Empty title="Nothing to order yet"><p>Once the client has paid for a proposal, its pieces show up here, already sorted by vendor.</p></Empty>
  const drafts = data.filter((p) => p.status === "draft"), done = data.filter((p) => (p.status === "received" && !p.flag) || p.status === "cancelled"), open = data.filter((p) => !drafts.includes(p) && !done.includes(p))
  const list = (title: string, rows: Po[]) => rows.length > 0 && <section class="doc-group"><h3>{title}</h3><div class="card doc-list">{rows.map((p) => <OrderRow key={p.id} po={p} />)}</div></section>
  return <div class="doc-stack">
    <ReadyToOrder hub={hub} />
    {list("To check and send", drafts)}
    {list("On order", open)}
    {list("Finished", done)}
    <Link to={`/orders?project=${hub.project.id}`} class="quiet-link"><Columns3 />See these on the board<ArrowRight /></Link>
  </div>
}
