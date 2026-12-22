// What's owed, what came in, and anything over. Used by proposals, invoices and the first payment.
import { X } from "lucide-preact"
import { useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { refresh } from "../../api/data.ts"
import type { Cents, Payment, PaymentIn } from "../../api/types.ts"
import { signedIn } from "../../me.ts"
import { Action, Button, Dialog, Field, Input, money, MoneyField, niceDay, confirm, attempt } from "../../ui/index.tsx"
import "../../styles/billing.css"

type RecordProps = { title: string; due: Cents; save: (p: PaymentIn) => Promise<unknown>; onClose: () => void }
export function RecordPayment({ title, due, save, onClose }: RecordProps) {
  const [amount, setAmount] = useState<Cents | null>(due)
  const [note, setNote] = useState("")
  const [on, setOn] = useState(signedIn.value.today)
  return <Dialog title={title} onClose={onClose}>
    <div class="grid-2" style={{ marginTop: 16 }}>
      <MoneyField label="How much came in" value={amount} onValue={setAmount} />
      <Field label="When"><Input type="date" value={on} onValue={setOn} /></Field>
    </div>
    <div style={{ marginTop: 12 }}><Field label="How they paid"><Input value={note} onValue={setNote} placeholder="Check 1042" /></Field></div>
    {amount !== null && amount !== due && <p class="small muted" style={{ marginTop: 12 }}>{amount < due ? `That leaves ${money(due - amount)} to come.` : `That's ${money(amount - due)} over. It shows as a credit.`}</p>}
    <div class="dialog-foot"><Button onClick={onClose}>Cancel</Button>
      <Action look="primary" disabled={amount === null || amount <= 0} run={async () => { await save({ amount: amount!, note, on }); onClose() }}>Record it</Action></div>
  </Dialog>
}

/** What came in, each with a way to take it back. A record is never edited, only removed and entered again. */
export function PaymentList({ payments, after = "You can record it again." }: { payments: Payment[]; after?: string }) {
  if (payments.length === 0) return null
  const remove = async (p: Payment): Promise<void> => {
    if (!await confirm(`Remove the ${money(p.amount)} payment?`, `It comes off what was received. ${after}`, "Remove it")) return
    await attempt(() => api.delete(`/payments/${p.id}`))
    await refresh()
  }
  return <ul class="pay-list">{payments.map((p) => <li key={p.id}><span class="grow truncate">{p.note || "Payment"}<span class="faint"> · {niceDay(p.day)}</span></span><span class="num">{money(p.amount)}</span>
    {signedIn.value.person.sees_costs && <Button look="ghost" size="sm" icon aria-label={`Remove the ${money(p.amount)} payment`} onClick={() => remove(p)}><X /></Button>}</li>)}</ul>
}

type Props = { total: Cents; received: Cents; payments: Payment[]; save: (p: PaymentIn) => Promise<unknown>; what: string; primary?: boolean }
/** `what` finishes "Payment for …". */
export function Payments({ total, received, payments, save, what, primary = false }: Props) {
  const [open, setOpen] = useState(false)
  const left = total - received
  const can = signedIn.value.person.sees_costs
  return <section class="card pad pay" aria-label="Payment">
    <div class="pay-left"><span class="muted small">{left > 0 ? (received > 0 ? "Still to come" : "To pay") : left < 0 ? "Credit" : "Paid in full"}</span>
      <b class="num">{money(left > 0 ? left : left < 0 ? -left : received)}</b></div>
    {received > 0 && left > 0 && <div class="bar" style={{ "--c": "var(--ok)" }}><i style={{ width: `${(received / total) * 100}%` }} /></div>}
    <PaymentList payments={payments} />
    {can && left > 0 && <Button look={primary ? "primary" : "plain"} onClick={() => setOpen(true)}>Record a payment</Button>}
    {open && <RecordPayment title={`Payment for ${what}`} due={left} save={async (p) => { await save(p); await refresh() }} onClose={() => setOpen(false)} />}
  </section>
}
