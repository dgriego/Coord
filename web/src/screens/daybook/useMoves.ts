import { useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { patchData, refresh } from "../../api/data.ts"
import type { Card, Daybook, Hub } from "../../api/types.ts"
import { loadMe } from "../../me.ts"
import { attempt, toast } from "../../ui/index.tsx"
import type { Leaving } from "./FocusCard.tsx"
import type { Answer, Move } from "./moves.ts"

const LEAVE_MS = 260
const still = (): boolean => matchMedia("(prefers-reduced-motion: reduce)").matches
const wait = (ms: number) => new Promise<void>((done) => setTimeout(done, still() ? 0 : ms))

/** Starts the copy inside the click, as browsers ask, and fills in the words when they arrive. */
const copyWhenReady = (text: Promise<string>): Promise<void> =>
  navigator.clipboard.write([new ClipboardItem({ "text/plain": text.then((t) => new Blob([t], { type: "text/plain" })) })])

function drop(card: Card, cleared: number): void {
  for (const path of ["/daybook", "/daybook?mine=1"]) patchData<Daybook>(path, (d) => ({ ...d, cards: d.cards.filter((c) => c.key !== card.key), cleared_today: d.cleared_today + cleared, snoozed: d.snoozed + 1 - cleared }))
  if (card.project_id) patchData<Hub>(`/projects/${card.project_id}`, (h) => ({ ...h, cards: h.cards.filter((c) => c.key !== card.key) }))
}

/** The card leaves at once. If saving fails, it comes back with the reason. */
export function useMoves(onGone: (c: Card) => void) {
  const [leaving, setLeaving] = useState<{ key: string; how: Leaving } | null>(null)
  const leave = async (card: Card, how: "done" | "later", putAway: boolean, run: () => Promise<string>): Promise<void> => {
    if (leaving) return
    let said = ""
    const saving = attempt(async () => { said = await run() })
    setLeaving({ key: card.key, how })
    await wait(LEAVE_MS)
    drop(card, how === "done" ? 1 : 0)
    onGone(card)
    setLeaving(null)
    if (await saving) toast(said, undoFor(card, putAway))
    await Promise.all([refresh(), ...(card.kind === "long_timer" ? [loadMe()] : [])])
  }
  return {
    leavingFor: (c: Card): Leaving => (leaving?.key === c.key ? leaving.how : null),
    move: (card: Card, m: Move, a: Answer) => leave(card, "done", m.copy !== undefined, async () => { if (m.copy) await copyWhenReady(m.copy()); return m.run!(a) }),
    snooze: (card: Card) => leave(card, "later", true, async () => { await api.post("/daybook/snooze", { key: card.key }); return "Back tomorrow morning" }),
  }
}
/** A finished task opens again. A card put away for a while comes back. */
function undoFor({ key, task }: Card, putAway: boolean): { undo?: () => void } {
  const again = (run: () => Promise<unknown>) => ({ undo: () => void attempt(run).then(refresh) })
  if (putAway) return again(() => api.delete(`/daybook/snooze/${encodeURIComponent(key)}`))
  return task ? again(() => api.patch(`/tasks/${task.id}`, { done: false })) : {}
}
