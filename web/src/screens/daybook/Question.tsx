import { useState } from "preact/hooks"
import { Button, Field, Input, MoneyField, TimeField } from "../../ui/index.tsx"
import type { Answer, Move } from "./moves.ts"

/** The one thing a move needs to know first, right on the card. */
export function Question({ move, blank, onCancel, onAnswer }: { move: Move; blank: Answer; onCancel: () => void; onAnswer: (a: Answer) => void }) {
  const { what, label, start } = move.ask!
  const [a, set] = useState<Answer>({ ...blank, ...start })
  const ready = what === "time" ? a.secs !== null : what === "payment" ? a.cents !== null : true
  const submit = (e: Event): void => {
    e.preventDefault()
    // Leaving a number field is what reads it, and Enter doesn't leave.
    if (document.activeElement instanceof HTMLElement) document.activeElement.blur()
    if (ready) onAnswer(a)
  }
  return <form class="focus-ask" onSubmit={submit} onKeyDown={(e) => { if (e.key === "Escape") { e.stopPropagation(); onCancel() } }}>
    {what === "payment" && <div class="grid-2"><MoneyField label="Amount" value={a.cents} onValue={(cents) => set((x) => ({ ...x, cents }))} /><Field label={label}><Input autofocus value={a.text} onValue={(text) => set((x) => ({ ...x, text }))} placeholder="Check 1042" /></Field></div>}
    {what === "text" && <Field label={label}><Input autofocus value={a.text} onValue={(text) => set((x) => ({ ...x, text }))} placeholder="A little too yellow next to the memo" /></Field>}
    {what === "day" && <Field label={label}><Input autofocus type="date" value={a.day} min={blank.day} onValue={(day) => set((x) => ({ ...x, day }))} /></Field>}
    {what === "time" && <TimeField label={label} value={a.secs} onValue={(secs) => set((x) => ({ ...x, secs }))} placeholder="2:30" />}
    <div class="row"><Button look="primary" size="lg" type="submit">{what === "text" ? "Send it back" : what === "time" ? "Stop and save" : what === "day" ? "Save the date" : "Record it"}</Button><Button look="ghost" size="lg" onClick={onCancel}>Never mind</Button></div>
  </form>
}
