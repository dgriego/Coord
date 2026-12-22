// Where a proposal, order or invoice is, the way you'd say it across the desk.
import type { Invoice, Po, Proposal, Schedule } from "../../api/types.ts"
import { dayOf, money, plural } from "../../ui/index.tsx"

const DAY = 86_400_000
/** "today", "yesterday", "Tuesday", then "Dec 3". */
export function when(at: number, today: string): string {
  const day = dayOf(at), then = new Date(`${day}T12:00:00`)
  const n = Math.round((new Date(`${today}T12:00:00`).getTime() - then.getTime()) / DAY)
  if (n <= 0) return "today"
  if (n === 1) return "yesterday"
  if (n < 7) return then.toLocaleDateString("en-US", { weekday: "long" })
  return shortDay(day)
}

/** "Jan 9". The year only when it could be mistaken. */
export function shortDay(day: string): string {
  const d = new Date(`${day}T12:00:00`), far = Math.abs(d.getTime() - Date.now()) > 300 * DAY
  return d.toLocaleDateString("en-US", far ? { month: "short", day: "numeric", year: "numeric" } : { month: "short", day: "numeric" })
}

/** "The Hollis family" inside a sentence is "the Hollis family". */
export const midSentence = (name: string): string => name.replace(/^The /, "the ")

type Said = { text: string; tone: "ok" | "warn" | "bad" | "blue" | "outline" }
export function proposalSays(p: Proposal, today: string): Said {
  const left = p.total - p.received
  switch (p.status) {
    case "draft": return { text: "Draft", tone: "outline" }
    case "replaced": return { text: "Replaced by a newer one", tone: "outline" }
    case "paid": return { text: left < 0 ? `Paid, with a ${money(-left)} credit` : `Paid ${when(p.paid ?? p.signed!, today)}`, tone: "ok" }
    case "signed": return { text: p.received > 0 ? `Signed, ${money(left)} still to come` : `Signed ${when(p.signed!, today)}, not paid yet`, tone: "warn" }
    case "sent": {
      if (!p.opened) return { text: `Sent ${when(p.sent!, today)}, not opened yet`, tone: "blue" }
      const answered = p.lines.filter((l) => l.decision !== "pending").length
      return { text: `Opened ${when(p.opened, today)}, ${answered ? `${answered} of ${p.lines.length} answered` : "no answer yet"}`, tone: "blue" }
    }
  }
}

export function invoiceSays(v: Invoice, today: string): Said {
  const left = v.total - v.received
  if (v.status === "draft") return { text: "Draft", tone: "outline" }
  if (left < 0) return { text: v.total < 0 ? `${money(-left)} credit` : `Paid, with a ${money(-left)} credit`, tone: "ok" }
  if (v.status === "paid") return { text: v.paid ? `Paid ${when(v.paid, today)}` : "Paid", tone: "ok" }
  if (v.received > 0) return { text: `${money(left)} still to come`, tone: "warn" }
  return { text: `Sent ${when(v.sent!, today)}, not paid yet`, tone: "blue" }
}

export function orderSays(p: Po, today: string): Said {
  if (p.flag) return { text: p.flag, tone: /damaged|late/i.test(p.flag) ? "bad" : "warn" }
  switch (p.status) {
    case "draft": return { text: "Not sent yet", tone: "outline" }
    case "sent": return { text: `Sent ${when(p.sent!, today)}, not confirmed yet`, tone: "blue" }
    case "acknowledged": return { text: p.eta ? `Confirmed for ${shortDay(p.eta)}` : "Confirmed", tone: "blue" }
    case "shipped": return { text: p.eta ? `On its way, due ${shortDay(p.eta)}` : "On its way", tone: "blue" }
    case "received": return { text: "All here", tone: "ok" }
    case "cancelled": return { text: "Cancelled", tone: "outline" }
  }
}

export function scheduleSays(s: Schedule, today: string): Said {
  const last = s.revisions[0]
  if (!last) return { text: "Not issued yet", tone: "outline" }
  if (s.changes.length) return { text: `${plural(s.changes.length, "change")} since revision ${last.number}`, tone: "warn" }
  return { text: `Revision ${last.number}, issued ${when(last.issued, today)}`, tone: "ok" }
}

/** The line under a proposal's title. */
export function proposalStory(p: Proposal, clientName: string, today: string): string {
  const client = midSentence(clientName)
  const yes = p.lines.filter((l) => l.decision === "approved").length, no = p.lines.filter((l) => l.decision === "declined").length
  switch (p.status) {
    case "draft": return p.lines.length ? `${plural(p.lines.length, "piece")} for ${client}. Nothing goes out until you send it.` : "Add a piece to get going."
    case "replaced": return "A newer proposal took its place."
    case "sent": {
      if (!p.opened) return `Sent ${when(p.sent!, today)}. ${clientName} hasn't opened it yet.`
      const said = [yes && `yes to ${yes}`, no && `no to ${no}`].filter(Boolean).join(", ")
      return `Opened ${when(p.opened, today)}. ${said ? `So far: ${said}. Not signed yet.` : "No answer yet."}`
    }
    case "signed": return `${p.signed_by} signed ${when(p.signed!, today)}. ${p.received > 0 ? "Part of the payment is in." : "Next, the payment."}`
    case "paid": return `${p.signed_by} signed and paid. ${yes === 1 ? "It's" : "They're"} ready to order.`
  }
}
