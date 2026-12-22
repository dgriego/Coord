import type { Cents, Hub, Invoice, Onboarding, Secs } from "../../api/types.ts"
import { cents } from "../../money/index.ts"
import { signedIn } from "../../me.ts"
import { money } from "../../ui/index.tsx"

/** "12 h 45 min". Whole minutes, for a headline. Invoices carry the exact time. */
export function spoken(s: Secs): string {
  const h = Math.floor(s / 3600), m = Math.floor((s % 3600) / 60)
  return [h > 0 && `${h} h`, (m > 0 || h === 0) && `${m} min`].filter(Boolean).join(" ")
}

type Said = { big: string; small: string; share: number | null }
/** What no invoice has used or sent back yet. The server counts it the same way, drafts included. */
export const firstPaymentLeft = (start: Onboarding | undefined, invoices: Invoice[]): Cents =>
  cents(Math.max(0, invoices.reduce((left, v) => left - v.refund + v.lines.reduce((s, l) => s + (l.kind === "upfront" ? l.amount : 0), 0), start?.upfront_received ?? 0)))

/** Where billing stands today, in the studio's own way of billing. `kept` is what's left of the first payment. */
export function billingSays(hub: Hub, start: Onboarding | undefined, kept: Cents, mode: string, name: string): Said | null {
  const { covered, used, unbilled, total } = hub.time, first = name.toLowerCase(), settled = kept === 0 && (start?.upfront_received ?? 0) > 0
  switch (mode) {
    case "prepaid": {
      if (covered === null || used === null || covered === 0) return { big: `${spoken(unbilled)} to bill`, small: `There's no ${first} on this project, so every hour is billed.`, share: null }
      if (used < covered && settled) return { big: unbilled > 0 ? `${spoken(unbilled)} to bill` : "Everything so far is billed", small: `The ${first} was settled on the last invoice.`, share: null }
      if (used < covered) return { big: `${spoken(covered - used)} left on the ${first}`, small: "Billing starts when it runs out.", share: used / covered }
      return { big: used === covered ? `The ${first} is used up` : `${spoken(used - covered)} past the ${first}`, small: unbilled > 0 ? "There's time here to bill." : "Everything so far is billed.", share: 1 }
    }
    case "held": {
      return { big: unbilled > 0 ? `${spoken(unbilled)} to bill` : "Everything so far is billed", small: kept > 0 ? `${money(kept)} ${first} is set aside for the last invoice.` : settled ? `The ${first} was settled on the last invoice.` : `No ${first} is being held.`, share: null }
    }
    case "flat": return total > 0 ? { big: `${spoken(total)} worked`, small: "For your eyes only. Hours never show on a flat fee invoice.", share: null } : null
    default: return { big: unbilled > 0 ? `${spoken(unbilled)} to bill` : "Everything so far is billed", small: hub.project.rate === null ? "" : `At ${money(hub.project.rate)} an hour.`, share: null }
  }
}

export function Now({ hub, start, invoices }: { hub: Hub; start: Onboarding | undefined; invoices: Invoice[] }) {
  const { studio } = signedIn.value, says = billingSays(hub, start, firstPaymentLeft(start, invoices), studio.billing, studio.upfront_name)
  if (!says) return null
  return <section class="card bill-now"><h2>{says.big}</h2>{says.small && <p class="muted">{says.small}</p>}
    {says.share !== null && <div class="bar" style={{ "--c": says.share >= 1 ? "var(--warn)" : "var(--ok)" }}><i style={{ width: `${Math.min(1, says.share) * 100}%` }} /></div>}</section>
}
