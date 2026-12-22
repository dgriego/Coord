import { useState } from "preact/hooks"
import type { Card } from "../../api/types.ts"
import { Button, Dialog } from "../../ui/index.tsx"
import { CardIcon } from "../daybook/Desk.tsx"
import { FocusCard } from "../daybook/FocusCard.tsx"
import { useMoves } from "../daybook/useMoves.ts"

const SHOWN = 3
/** What this project is waiting on. Each opens the same card as the Daybook, right here. */
export function Decisions({ cards }: { cards: Card[] }) {
  const [open, setOpen] = useState<string | null>(null), [all, setAll] = useState(false)
  const { move, snooze, leavingFor } = useMoves(() => setOpen(null))
  if (cards.length === 0) return null
  const card = cards.find((c) => c.key === open)
  return <section class="decisions" aria-label="Waiting on you">
    {(all ? cards : cards.slice(0, SHOWN)).map((c) => <button key={c.key} type="button" onClick={() => setOpen(c.key)}><CardIcon kind={c.kind} /><span>{c.title}</span></button>)}
    {cards.length > SHOWN && <Button look="ghost" size="sm" onClick={() => setAll(!all)}>{all ? "Show fewer" : `${cards.length - SHOWN} more`}</Button>}
    {card && <Dialog title={card.title} onClose={() => setOpen(null)}><div class="card-dialog"><FocusCard card={card} leaving={leavingFor(card)} onMove={(m, a) => void move(card, m, a)} onSnooze={() => void snooze(card)} /></div></Dialog>}
  </section>
}
