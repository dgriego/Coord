// One thing that needs you: what happened, why it matters, and the move most people would make.
import { useState } from "preact/hooks"
import { fileUrl } from "../api/client.ts"
import type { Card } from "../api/types.ts"
import { signedIn } from "../me.ts"
import { Question } from "../screens/daybook/Question.tsx"
import { type Answer, type Move, movesFor } from "../screens/daybook/moves.ts"
import { useMoves } from "../screens/daybook/useMoves.ts"
import { attempt, Button, cx, money } from "../ui/index.tsx"
import { openTarget } from "./Say.tsx"
import { go } from "../router.tsx"

/** The desk's addresses, as places in a house. */
async function follow(to: string, c: Card): Promise<void> {
  const [, kind, id, tab] = to.split("/")
  if (kind === "item") return openTarget(`item:${id}`)
  if (kind === "tasks") return go("/studio")
  if (kind === "po") return openTarget(c.item_id ? `item:${c.item_id}` : `po:${id}`)
  if (kind !== "p") return go(to)
  if (tab === "time" || tab === "billing") return go(to)
  go(`/h/${c.project_id}${tab === "orders" ? "?see=yes" : tab === "install" ? "?see=coming" : ""}`)
}

export function NeedCard({ card: c, big, here, onGone }: { card: Card; big?: boolean; /** Already looking at it. */ here?: boolean; onGone?: () => void }) {
  const me = signedIn.value, moves = movesFor(c, me).filter((mv) => !(here && mv.to?.split("/")[1] !== "tasks" && mv.to)), m = useMoves(() => onGone?.())
  const [asking, setAsking] = useState<Move | null>(null)
  const blank: Answer = { text: "", day: me.today, cents: null, secs: null }
  const go1 = (mv: Move): void => { if (mv.to) void attempt(() => follow(mv.to!, c)); else if (mv.ask) setAsking(mv); else void m.move(c, mv, blank) }
  return <article class={cx("need", big && "big", m.leavingFor(c) && "leaving")} aria-label={c.title}>
    <div class="need-words"><h2>{c.title}</h2><p>{c.detail}</p></div>
    {(c.memo_file || c.cutting_file) && <div class="cloths">{[["Your memo", c.memo_file], ["Their cutting", c.cutting_file]].map(([label, f]) => <figure key={label}>{f ? <img src={fileUrl(f)} alt={label!} /> : <span class="cloth-none">No photo</span>}<figcaption>{label}</figcaption></figure>)}</div>}
    {c.was !== null && c.now !== null && <p class="price-change"><s>{money(c.was)}</s> <b>{money(c.now)}</b></p>}
    {asking ? <Question move={asking} blank={blank} onCancel={() => setAsking(null)} onAnswer={(a) => { setAsking(null); void m.move(c, asking, a) }} />
      : <div class="acts">{moves.map((mv, i) => <Button key={mv.label} look={i === 0 && big ? "primary" : "plain"} onClick={() => go1(mv)}>{mv.to?.startsWith("/po/") ? "Show me" : mv.label}</Button>)}<Button look="ghost" onClick={() => void m.snooze(c)}>Tomorrow</Button></div>}
  </article>
}
/** One at a time, with the rest in sight. Pick any of them and it comes to the front. */
export function Cards({ cards, home, onShow }: { cards: Card[]; home?: string; onShow?: (key: string) => void }) {
  const [key, setKey] = useState<string | null>(null), now = cards.find((c) => c.key === key) ?? cards[0]
  if (!now) return null
  const rest = cards.filter((c) => c !== now)
  return <div class="cards"><div class="start">{home && <p class="start-where">{now === cards[0] ? "Start here" : "You picked"}<span>{now.project_name ?? home}</span></p>}<NeedCard key={now.key} card={now} big /></div>
    {rest.length > 0 && <div class="then"><h3>Then</h3><ul>{rest.map((c) => <li key={c.key}><button type="button" onClick={() => { setKey(c.key); onShow?.(c.key) }}><span class="then-dot" style={{ "--c": c.project_color ?? "#c9c4b6" }} />{c.title}{home && <span>{c.project_name ?? home}</span>}</button></li>)}</ul></div>}</div>
}
