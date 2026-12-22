// What each kind of card lets you do. The first move is the obvious one.
import { api } from "../../api/client.ts"
import type { Card, Cents, Day, Me, Po, PoDetail, Proposal, Secs, ShareLink, Task, TimeEntry } from "../../api/types.ts"
import { formatDuration, formatMoney } from "../../money/index.ts"
import { plural } from "../../ui/index.tsx"
import { addDays } from "../tasks/parse.ts"

export interface Answer { text: string; day: Day; cents: Cents | null; secs: Secs | null }
export interface Move {
  label: string
  /** Goes somewhere instead of finishing the card. */
  to?: string
  /** A question to answer first. */
  ask?: { what: "payment" | "day" | "text" | "time"; label: string; start?: Partial<Answer> }
  /** Does it, and returns what to say once it's done. */
  run?: (a: Answer) => Promise<string>
  /** Copies a message on the way. `run` then puts the card away for a few days. */
  copy?: () => Promise<string>
}

const link = async (audience: "client" | "vendor", id: string): Promise<string> => (await api.post<ShareLink>(`/links/${audience}/${id}`)).url
const QUIET_DAYS = 3
/** A reminder went out. If nothing comes of it, the card returns. */
const waiting = (c: Card, me: Me, who: string) => async (): Promise<string> => {
  await api.post("/daybook/snooze", { key: c.key, until: addDays(me.today, QUIET_DAYS) })
  return `Copied, ready to paste. If ${who} stay quiet, this comes back in ${QUIET_DAYS} days.`
}
const toVendor = (c: Card, ask: (code: string) => string) => async (): Promise<string> => {
  const [{ po }, url] = await Promise.all([api.get<PoDetail>(`/pos/${c.po_id}`), link("vendor", c.po_id!)])
  return `Hi! ${ask(po.code)} You can answer right here: ${url}`
}
const say = (run: (a: Answer) => Promise<unknown>, said: string) => async (a: Answer): Promise<string> => { await run(a); return said }

function vendorMoves(c: Card, me: Me, ask: (code: string) => string, label: string): Move[] {
  if (!c.po_id) return [{ label: "Take a look", to: c.item_id ? `/item/${c.item_id}` : `/p/${c.project_id}/orders` }]
  const open = { label: "Open the order", to: `/po/${c.po_id}` }
  return me.person.sees_costs ? [{ label, copy: toVendor(c, ask), run: waiting(c, me, "they") }, open] : [open]
}
const newDate = (c: Card): Move[] => (c.po_id ? [{
  label: "Set a new date", ask: { what: "day", label: "When will it arrive?" },
  run: async (a) => { await api.patch<PoDetail>(`/pos/${c.po_id}`, { eta: a.day }); return "New date saved" },
}] : [])

const MOVES: Record<Card["kind"], (c: Card, me: Me) => Move[]> = {
  cutting: (c) => [
    { label: "Approve the cutting", run: say(() => api.post(`/components/${c.component_id}/cfa`, { approve: true }), "Approved. They can ship it.") },
    { label: "Ask for another", ask: { what: "text", label: "What's off about it?" }, run: say((a) => api.post(`/components/${c.component_id}/cfa`, { approve: false, note: a.text }), "They'll see your note on their page") },
  ],
  misses_install: (c, me) => [...vendorMoves(c, me, (code) => `Our install is coming up and ${code} lands after it. Is there any way to get it here sooner?`, "Ask for it sooner"), { label: "See install day", to: `/p/${c.project_id}/install` }],
  damaged: (c, me) => [
    ...vendorMoves(c, me, (code) => `Something on ${code} arrived damaged. Can you tell us how to get a replacement?`, "Ask for a replacement"),
    ...(c.component_id ? [{ label: "The new one is here", run: say(() => api.post("/receive", { component_ids: [c.component_id], damaged: false, note: "Replacement" }), "Received in good shape") }] : []),
  ],
  late: (c, me) => [...vendorMoves(c, me, (code) => `Checking on ${code}. When should we expect it?`, "Ask where it is"), ...newDate(c)],
  no_ack: (c, me) => {
    const confirm: Move = { label: "They confirmed it", run: say(() => api.post<PoDetail>(`/pos/${c.po_id}/ack`, {}), "Marked as confirmed") }
    const [first, ...rest] = vendorMoves(c, me, (code) => `Just making sure ${code} reached you. Could you confirm it, with a date?`, "Copy a nudge")
    return me.person.sees_costs ? [first!, confirm, ...rest] : [confirm, first!]
  },
  signed: (c, me) => {
    const see = { label: "See the proposal", to: `/proposal/${c.proposal_id}` }
    if (!me.person.sees_costs) return [see]
    const run = async (a: Answer): Promise<string> => {
      const p = await api.post<Proposal>(`/proposals/${c.proposal_id}/payments`, { note: a.text, ...(a.cents !== null && { amount: a.cents }) })
      return p.paid ? "Paid. Everything on it is ready to order." : "Payment recorded"
    }
    return [{ label: "Record the payment", ask: { what: "payment", label: "How they paid", start: { cents: c.now } }, run }, see]
  },
  ready_to_order: (c, me) => {
    const see = { label: "See what's ready", to: `/p/${c.project_id}/orders` }
    const run = async (): Promise<string> => `${plural((await api.post<Po[]>(`/projects/${c.project_id}/pos`, { component_ids: [] })).length, "order")} drafted. Check them over, then send.`
    return me.person.sees_costs ? [{ label: "Make the orders", run }, see] : [see]
  },
  declined: (c) => [{ label: "Rethink it", to: `/item/${c.item_id}` }, { label: "See the proposal", to: `/proposal/${c.proposal_id}` }].filter((m) => !m.to.endsWith("null")),
  quiet_client: (c, me) => [
    { label: "Copy a gentle nudge", copy: async () => `Hi! No rush, just making sure you saw the latest for ${c.project_name}. You can look through it and approve what you love here: ${await link("client", c.project_id!)}`, run: waiting(c, me, "they") },
    ...(c.proposal_id ? [{ label: "See the proposal", to: `/proposal/${c.proposal_id}` }] : []),
  ],
  onboarding: (c) => [{ label: "Pick up where you left off", to: `/p/${c.project_id}` }],
  freight: (c) => {
    const decide = (freight_decision: "bill" | "absorb") => () => api.patch(`/items/${c.item_id}`, { freight_decision })
    const more = c.now! - c.was!
    if (more < 0) return [{ label: `Give back ${formatMoney(-more)}`, run: say(decide("bill"), "It comes off the next invoice") }, { label: "Leave it", run: say(decide("absorb"), "Left as it was") }]
    return [{ label: `Bill ${formatMoney(more)}`, run: say(decide("bill"), "It goes on the next invoice") }, { label: "Absorb it", run: say(decide("absorb"), "The studio has it covered") }]
  },
  hours_low: (c) => [{ label: "See the hours", to: `/p/${c.project_id}/time` }],
  over_budget: (c) => [{ label: "See the room", to: `/p/${c.project_id}` }],
  long_timer: () => {
    const stop = async (a: Answer): Promise<string> => {
      const entry = await api.post<TimeEntry | null>("/timer/stop", { discard: false })
      if (entry && a.secs !== null) await api.patch(`/time/${entry.id}`, { time: a.secs })
      return a.secs === null ? "Timer stopped and saved" : `Saved ${formatDuration(a.secs)}`
    }
    return [{ label: "Fix the time", ask: { what: "time", label: "How long was it, really?" }, run: stop }, { label: "Throw it away", run: say(() => api.post("/timer/stop", { discard: true }), "Timer thrown away") }]
  },
  task: (c) => {
    const t = c.task!
    return [
      { label: "Mark it done", run: say(() => api.patch<Task>(`/tasks/${t.id}`, { done: true }), "Done") },
      ...(t.link_id ? [{ label: t.link_kind === "po" ? "Open the order" : "Open the item", to: `/${t.link_kind}/${t.link_id}` }] : c.project_id ? [{ label: "Open the project", to: `/p/${c.project_id}` }] : [{ label: "All studio tasks", to: "/tasks" }]),
    ]
  },
}
export const movesFor = (c: Card, me: Me): Move[] => MOVES[c.kind](c, me)
