import type { Proposal } from "../../api/types.ts"
import { money, plural } from "../../ui/index.tsx"

export function Totals({ p }: { p: Proposal }) {
  const count = p.signed ? p.lines.filter((l) => l.decision === "approved").length : p.lines.length
  return <section class="card pad prop-totals" aria-label="Total">
    <dl>
      <div><dt>{p.signed ? `${plural(count, "piece")} approved` : plural(count, "piece")}</dt><dd class="num">{money(p.subtotal)}</dd></div>
      {p.freight > 0 && <div><dt>Freight, estimated</dt><dd class="num">{money(p.freight)}</dd></div>}
      <div><dt>Sales tax</dt><dd class="num">{money(p.tax)}</dd></div>
      {p.status === "draft" && p.tax === 0 && p.total > 0 && <div class="small muted"><dt>No sales tax is set for this project. You can set it in the project’s details.</dt></div>}
      <div class="sum"><dt>Total</dt><dd class="num">{money(p.total)}</dd></div>
    </dl>
  </section>
}
