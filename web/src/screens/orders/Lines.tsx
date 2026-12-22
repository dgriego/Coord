import type { Item, PoDetail } from "../../api/types.ts"
import { formatQuantity } from "../../money/index.ts"
import { Link } from "../../router.tsx"
import { money, Pill, Swatch } from "../../ui/index.tsx"

export const itemOf = (items: Item[], componentId: string): Item | undefined => items.find((i) => i.components.some((c) => c.id === componentId))

export function Lines({ d, items }: { d: PoDetail; items: Item[] }) {
  return <section class="card po-lines" aria-label="What's on it">
    {d.components.map((c) => {
      const item = itemOf(items, c.id)
      return <Link key={c.id} to={`/item/${item?.id ?? d.item_ids[0]}`} class="po-line">
        <Swatch color={item?.color ?? "#c2b7a4"} image={item?.image ?? null} weave={c.com} />
        <span class="grow"><b>{c.name}</b><span class="muted small">{item?.name}</span></span>
        {c.stage === "received" && <Pill tone="ok">Here</Pill>}
        <span class="num po-qty">{formatQuantity(c.qty)} {c.unit}{c.unit_cost !== null && <span class="muted small">{money(c.unit_cost)} each</span>}</span>
      </Link>
    })}
    {d.po.total !== null && <div class="po-total"><span>Total</span><b class="num">{money(d.po.total)}</b></div>}
  </section>
}
