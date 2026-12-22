import { Check } from "lucide-preact"
import { api } from "../../../api/client.ts"
import type { Activity, Component, Item, Journey as Step } from "../../../api/types.ts"
import { signedIn } from "../../../me.ts"
import { Link } from "../../../router.tsx"
import { ago, Button, cx, niceDay, STEPS, stepLabel } from "../../../ui/index.tsx"
import { save } from "../save.ts"

const order = (s: Step): number => STEPS.findIndex((x) => x.id === s)
const PART: Record<NonNullable<Component["stage"]>, string> = { to_order: "ready to order", sent: "ordered", acknowledged: "confirmed", making: "being made", shipped: "on its way", received: "here", installed: "installed" }

/** "Wren linen: confirmed, due Dec 28". One part alone doesn't repeat what the line above it says. */
function partWords(c: Component, i: Item, several: boolean): string {
  const said = PART[c.stage!], due = c.eta && !["received", "installed"].includes(c.stage!) ? `due ${niceDay(c.eta)}` : ""
  if (several) return `${c.name}: ${[said, due].filter(Boolean).join(", ")}`
  return [said !== stepLabel(i.journey).toLowerCase() && said, due].filter(Boolean).join(", ").replace(/^./, (l) => l.toUpperCase())
}

/** What's behind it, where it is now, and what's left. */
export function Journey({ item: i, activity, active }: { item: Item; activity: Activity[]; active: boolean }) {
  const at = order(i.journey), next = STEPS.slice(at + 1).map((s) => s.label.toLowerCase())
  const happened = activity.filter((a) => a.target === `item:${i.id}`)
  const moving = i.components.filter((c) => c.stage !== null)
  const canClear = active && signedIn.value.person.sees_costs && at < order("paid") && i.components.length > 0
  return <>
    <ol class="journey">
      {happened.toReversed().map((a) => <li key={a.at} class="past"><i><Check /></i><span>{a.who} {a.text}<span class="faint"> {ago(a.at)}</span></span></li>)}
      <li class={cx("now", i.flag && "stuck")}><i /><div><b>{stepLabel(i.journey)}</b>{i.flag && <span class="muted">, {i.flag.toLowerCase()}</span>}
        {moving.map((c) => <p key={c.id} class="small muted">{partWords(c, i, moving.length > 1)}{c.po_id && <> <Link to={`/po/${c.po_id}`} class="po-link link-small">{c.po_code || "Draft order"}</Link></>}</p>)}
      </div></li>
      {next.length > 0 && <li class="ahead"><i /><span>Then {next.slice(0, 3).join(", ")}{next.length > 3 ? " and on to installed" : ""}</span></li>}
    </ol>
    {canClear && <div class="row wrap"><span class="small muted">Did they pay some other way?</span><Button size="sm" onClick={() => void save(() => api.post<Item>(`/items/${i.id}/clear`))}>OK to order</Button></div>}
  </>
}
