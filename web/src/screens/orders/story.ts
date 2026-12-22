// Where an order is, in a sentence.
import type { Po, PoDetail } from "../../api/types.ts"
import { plural } from "../../ui/index.tsx"
import { shortDay, when } from "../proposals/words.ts"

export function poStory(d: PoDetail, today: string): string {
  const { po } = d, on = (day: string | null, words: string): string => (day ? ` ${words} ${shortDay(day)}.` : "")
  const late = po.eta !== null && po.eta < today && po.status !== "received"
  switch (po.status) {
    case "draft": return "Check it over, then send it. It gets its number when it goes."
    case "sent": return `Sent ${when(po.sent!, today)}. They haven't confirmed it yet.`
    case "acknowledged": return `They have it.${late ? on(po.eta, "It was due") : on(po.eta, "Expected")}`
    case "shipped": return `${d.shipments.length > 1 ? `Coming in ${plural(d.shipments.length, "shipment")}.` : "On its way."}${late ? on(po.eta, "It was due") : on(po.eta, "Due")}`
    case "received": return po.flag === "Damaged" ? "It's all here, but not all in one piece. Ask them for a replacement." : "Everything is here."
    case "cancelled": return "Cancelled. Its pieces are back in “To order”."
  }
}

const STEPS = [["sent", "Sent"], ["acknowledged", "Confirmed"], ["shipped", "On its way"], ["received", "Here"]] as const
export function poSteps(po: Po): { label: string; state: "done" | "now" | "next" }[] {
  const at = STEPS.findIndex(([s]) => s === po.status)
  return STEPS.map(([, label], i) => ({ label, state: i < at || po.status === "received" ? "done" : i === at ? "now" : "next" }))
}
