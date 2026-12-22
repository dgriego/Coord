import { ArrowLeftRight, CalendarDays } from "lucide-preact"
import type { OrderLine } from "../../api/types.ts"
import { warm } from "../../api/data.ts"
import { Link } from "../../router.tsx"
import { Button, cx, Dot, Pill } from "../../ui/index.tsx"
import { shortDay } from "../proposals/words.ts"
import { known, landed, openLine } from "./data.ts"

export const flagTone = (flag: string): "bad" | "warn" => (/damaged|late|acknowledg/i.test(flag) ? "bad" : "warn")

export function Card({ line, onMove }: { line: OrderLine; onMove: (l: OrderLine) => void }) {
  known.set(line.id, line)
  return <article class={cx("ocard", landed.value === line.id && "landed")} data-line={line.id} style={{ "--c": line.color }}>
    <Link to={openLine(line)} class="ocard-link" aria-label={`${line.name}, ${line.vendor_name ?? "no vendor yet"}`} onMouseEnter={() => { if (line.po_id) warm(`/pos/${line.po_id}`) }}>
      <span class="ocard-top"><Dot color={line.project_color} />{line.project_code}<span class="grow" />{line.po_code ? <span class="mono">{line.po_code}</span> : null}</span>
      <b class="ocard-name">{line.name}</b>
      <span class="ocard-foot"><span class="truncate grow">{line.vendor_name ?? "No vendor yet"}</span>{line.eta && <span class="ocard-eta"><CalendarDays />{shortDay(line.eta)}</span>}</span>
      {(line.flag || line.com) && <span class="ocard-tags">{line.flag && <Pill tone={flagTone(line.flag)}>{line.flag}</Pill>}{line.com && <Pill>COM</Pill>}</span>}
    </Link>
    <Button look="ghost" size="sm" icon class="card-move" aria-label={`Move ${line.name}`} onClick={() => onMove(line)}><ArrowLeftRight /></Button>
  </article>
}
