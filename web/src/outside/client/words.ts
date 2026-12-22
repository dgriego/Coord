import type { PortalHome, PortalItem } from "../../api/types.ts"

const NUMBERS = ["No", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine"]
export const countWord = (n: number): string => NUMBERS[n] ?? String(n)
export const longDay = (d: string): string => new Date(`${d}T12:00:00`).toLocaleDateString("en-US", { weekday: "long", month: "long", day: "numeric" })
const around = (d: string): string => new Date(`${d}T12:00:00`).toLocaleDateString("en-US", { month: "long", day: "numeric" })

/** The one sentence at the top. */
export function headline(h: PortalHome): string {
  if (h.contract && h.contract.signed === null) return "Welcome. There's one thing to sign, then we begin."
  if (h.contract && !h.contract.upfront_paid && h.contract.upfront > 0) return "Thank you for signing. One last thing before we begin."
  const open = h.proposals.filter((p) => p.status === "sent").flatMap((p) => p.lines), waiting = open.filter((l) => l.decision === "pending").length
  if (waiting > 0) return `${countWord(waiting)} ${waiting === 1 ? "piece is" : "pieces are"} waiting for your yes.`
  if (open.length > 0) return open.some((l) => l.decision === "approved") ? "That's every piece. Sign once and they're yours." : "Thank you. New ideas are on their way."
  if (h.proposals.some((p) => p.status === "signed" && p.total > 0)) return "Lovely choices. Here's how to get them on order."
  if (h.invoices.some((v) => v.status === "sent")) return "There's an invoice to look at."
  if (h.items.length > 0 && h.items.every((i) => i.step === "installed")) return "Everything is home. Enjoy it."
  return h.install_date ? `Nothing needs you right now. Install day is ${longDay(h.install_date)}.` : "Nothing needs you right now."
}

export function whereIs(i: PortalItem): string {
  const by = i.eta ? `, here around ${around(i.eta)}` : ""
  switch (i.step) {
    case "choosing": return "Still choosing"
    case "approved": return "You said yes"
    case "ordered": return `Ordered${by}`
    case "making": return `Being made${by}`
    case "on_its_way": return `On its way${by}`
    case "arrived": return "Arrived, waiting for install day"
    case "installed": return "In place"
  }
}
/** How far along, out of six. */
export const HOW_FAR: Record<PortalItem["step"], number> = { choosing: 0, approved: 1, ordered: 2, making: 3, on_its_way: 4, arrived: 5, installed: 6 }
