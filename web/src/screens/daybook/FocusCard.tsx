import { AlarmClock, CornerDownLeft } from "lucide-preact"
import { useEffect, useRef, useState } from "preact/hooks"
import type { Card } from "../../api/types.ts"
import { personById, signedIn } from "../../me.ts"
import { go, Link } from "../../router.tsx"
import { Avatar, Button, cx, Dot, relativeDay } from "../../ui/index.tsx"
import { type Answer, type Move, movesFor } from "./moves.ts"
import { Question } from "./Question.tsx"
import { Visual } from "./Visual.tsx"

export type Leaving = "done" | "later" | null
interface Props { card: Card; leaving?: Leaving; onMove: (m: Move, a: Answer) => void; onSnooze: () => void }

/** One thing to decide, and everything needed to decide it. */
export function FocusCard({ card, leaving = null, onMove, onSnooze }: Props) {
  const me = signedIn.value, moves = movesFor(card, me)
  const [asking, setAsking] = useState<Move | null>(null)
  const box = useRef<HTMLElement>(null)
  const blank: Answer = { text: "", day: me.today, cents: null, secs: null }
  const choose = (m: Move): void => {
    if (m.to) go(m.to)
    else if (m.ask) setAsking(m)
    else onMove(m, blank)
  }
  // When the last card took the focus with it, this one picks it up.
  useEffect(() => { if (document.activeElement === document.body) box.current?.focus({ preventScroll: true }) }, [asking])
  return <article ref={box} tabIndex={-1} class={cx("focus-card", leaving)} aria-label={card.title}>
    <Visual card={card} />
    <div class="focus-body">
      <Where card={card} />
      <h2>{card.title}</h2>
      {card.detail && <p>{card.detail}</p>}
    </div>
    {asking ? <Question move={asking} blank={blank} onCancel={() => setAsking(null)} onAnswer={(a) => { setAsking(null); onMove(asking, a) }} />
      : <div class="focus-moves">
        {moves.map((m, i) => <Button key={m.label} look={i === 0 ? "primary" : i === 1 ? "plain" : "ghost"} size="lg" onClick={() => choose(m)}>{m.label}{i === 0 && <CornerDownLeft class="key-hint" />}</Button>)}
        <Button look="ghost" size="lg" icon class="snooze" aria-label="Remind me tomorrow" title="Remind me tomorrow (S)" onClick={onSnooze}><AlarmClock /></Button>
      </div>}
  </article>
}

function Where({ card: c }: { card: Card }) {
  const { today, person } = signedIn.value, due = c.task?.due
  return <div class="focus-where">
    {c.project_id ? <Link to={`/p/${c.project_id}`} class="row"><Dot color={c.project_color!} />{c.project_name}</Link> : <span>Studio</span>}
    {due && <span class={cx(due < today && "late")}>{due < today ? "Was due " : "Due "}{relativeDay(due, today).toLowerCase()}</span>}
    <span class="grow" />
    {c.assignee !== person.id && <Avatar person={personById(c.assignee)} />}
  </div>
}
