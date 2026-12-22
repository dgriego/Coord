import type { Item, Pricing } from "../../../api/types.ts"
import { cents } from "../../../money/index.ts"
import { signedIn } from "../../../me.ts"
import { Button, money, MoneyField, RateField, Segmented } from "../../../ui/index.tsx"
import { saveItem } from "../save.ts"

/** Without costs, this is just what the client pays, and nothing looks missing. */
export function Price({ item: i }: { item: Item }) {
  const pays = <div class="price-total"><span class="muted">{i.agreed ? "The client agreed to" : "The client pays"}</span><b class="num">{money(i.price)}</b></div>
  if (!i.costs) return <div class="price">{pays}</div>
  const { cost, margin, pricing } = i.costs
  const set = (p: Pricing): void => void saveItem(i, { pricing: p })
  const mode = (m: Pricing["mode"]): void => { if (m !== pricing.mode) set(m === "fixed" ? { mode: m, price: i.price } : { mode: m, markup: signedIn.value.studio.markup ?? 0 }) }
  return <div class="price">
    {!i.agreed && <div class="price-how">
      <Segmented label="How it's priced" value={pricing.mode} onPick={mode} options={[{ value: "markup", label: "Markup" }, { value: "fixed", label: "Set price" }]} />
      {pricing.mode === "markup" ? <RateField small label="Markup" value={pricing.markup} onValue={(markup) => { if (markup !== null) set({ mode: "markup", markup }) }} />
        : <MoneyField small label="Price" value={pricing.price} onValue={(price) => { if (price !== null) set({ mode: "fixed", price }) }} />}
    </div>}
    <dl class="sums num"><dt>It costs</dt><dd>{money(cost)}</dd><dt>You make</dt><dd>{money(margin)}</dd></dl>
    {pays}
  </div>
}

export function Freight({ item: i }: { item: Item }) {
  const { freight_actual: actual, freight_decision: decision } = i
  const more = actual === null ? 0 : actual - i.freight
  const decide = (freight_decision: "bill" | "absorb") => () => void saveItem(i, { freight_decision })
  return <>
    <div class="grid-2">
      {i.agreed ? <div class="field"><span>Agreed with the client</span><span class="num agreed">{money(i.freight)}</span></div> : <MoneyField label="Estimate" value={i.freight} onValue={(freight) => { if (freight !== null) void saveItem(i, { freight }) }} />}
      <MoneyField label="What it really was" value={actual} placeholder="When the bill comes" onValue={(freight_actual) => { if (freight_actual !== null) void saveItem(i, { freight_actual }) }} optional />
    </div>
    {more !== 0 && <div class="row spread freight-gap"><span class="small">{money(cents(Math.abs(more)))} {more > 0 ? "more" : "less"} than you quoted.{decision && <span class="muted"> {decision === "absorb" ? "The studio keeps the difference." : more > 0 ? "It goes on the next invoice." : "The client gets it back on the next invoice."}</span>}</span>
      {decision ? <Button look="ghost" size="sm" onClick={decide(decision === "bill" ? "absorb" : "bill")}>{decision === "bill" ? "Absorb instead" : "Bill instead"}</Button> : <span class="row"><Button size="sm" onClick={decide("bill")}>{more > 0 ? "Bill it" : "Give it back"}</Button><Button look="ghost" size="sm" onClick={decide("absorb")}>{more > 0 ? "Absorb it" : "Keep it"}</Button></span>}</div>}
  </>
}
