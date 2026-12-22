import { Check } from "lucide-preact"
import type { BillingMode } from "../../api/types.ts"
import { signedIn } from "../../me.ts"
import { cx, EditText, Field, MoneyField, RateField, Select } from "../../ui/index.tsx"
import { saveStudio } from "./save.ts"

/** The examples use one easy client, so the four are simple to compare. */
const WAYS: { mode: BillingMode; title: string; story: string }[] = [
  { mode: "prepaid", title: "They buy hours up front", story: "A client pays $4,500. At $150 an hour that's 30 hours. Your first invoice starts at hour 31." },
  { mode: "held", title: "You hold a payment to the end", story: "A client pays $4,500 and you set it aside. You bill every hour as you go. It comes off the last invoice, and anything left goes back." },
  { mode: "flat", title: "You charge a flat fee", story: "You agree on $20,000. $6,000 for the concept, $9,000 for selections, $5,000 at install. Each is billed when it's done." },
  { mode: "plain", title: "You just bill your hours", story: "Nothing up front. 12 hours in March at $150 is a $1,800 invoice." },
]
const NAMES = ["Retainer", "Deposit", "Design fee", "Down payment"]
const ROUNDING = [[1, "To the minute"], [6, "Up to 6 minutes"], [10, "Up to 10 minutes"], [15, "Up to 15 minutes"], [30, "Up to 30 minutes"], [60, "Up to the hour"]] as const

export function Billing() {
  const { studio: s } = signedIn.value
  const rounding = ROUNDING.some(([n]) => n === s.increment_min) ? ROUNDING : [[s.increment_min, `Up to ${s.increment_min} minutes`] as const, ...ROUNDING]
  return <>
    <header class="set-head"><h2>How do you bill?</h2><p>Pick the one that sounds like you. It applies to the whole studio.</p></header>
    <div class="ways" role="radiogroup" aria-label="How you bill">{WAYS.map((w) => <button key={w.mode} type="button" role="radio" aria-checked={s.billing === w.mode} class={cx("way", s.billing === w.mode && "on")} onClick={() => { if (s.billing !== w.mode) void saveStudio({ billing: w.mode }) }}><span class="way-check"><Check /></span><b>{w.title}</b><span>{w.story}</span></button>)}</div>
    {s.billing !== "plain" && <><h3 class="set-sub">The first payment</h3>
      <section class="card pad set-form">
        <div class="field"><span>You call it a</span><div class="row wrap gap-4">{NAMES.map((n) => <button key={n} type="button" class="name-chip" aria-pressed={s.upfront_name === n} onClick={() => void saveStudio({ upfront_name: n })}>{n}</button>)}<div class="name-own"><EditText aria-label="Your own name for it" placeholder="Something else" value={NAMES.includes(s.upfront_name) ? "" : s.upfront_name} onSave={(upfront_name) => { if (upfront_name) void saveStudio({ upfront_name }) }} /></div></div></div>
        <div class="grid-2"><MoneyField label="Usually" value={s.upfront_default} onValue={(v) => { if (v !== null) void saveStudio({ upfront_default: v }) }} hint="You can change or skip it for any client." /></div>
      </section></>}
    <h3 class="set-sub">Your numbers</h3>
    <section class="card pad set-form">
      <div class="grid-2">
        <MoneyField label="Hourly rate" value={s.rate} onValue={(v) => { if (v !== null) void saveStudio({ rate: v }) }} />
        <Field label="Round time"><Select value={String(s.increment_min)} onPick={(v) => void saveStudio({ increment_min: Number(v) })} options={rounding.map(([n, label]) => ({ value: String(n), label }))} /></Field>
        <RateField label="Markup on new pieces" value={s.markup} onValue={(v) => { if (v !== null) void saveStudio({ markup: v }) }} hint="Clients never see it." />
        <RateField label="Sales tax" value={s.tax} onValue={(v) => { if (v !== null) void saveStudio({ tax: v }) }} />
      </div>
      <Field label="How clients pay you" hint="Shown beside every amount they owe."><EditText multiline aria-label="How clients pay you" placeholder="Checks to…" value={s.pay_instructions} onSave={(pay_instructions) => void saveStudio({ pay_instructions })} /></Field>
    </section>
  </>
}
