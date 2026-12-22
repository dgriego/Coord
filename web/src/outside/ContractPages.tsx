// A studio's own contract with its blanks filled in, as the client will read it.
import { useLayoutEffect, useRef } from "preact/hooks"
import type { ContractField } from "../api/types.ts"
import { cx, dayOf } from "../ui/index.tsx"
import { PdfPages } from "./PdfPages.tsx"
import "./fonts.css"

const THEIRS: Record<Exclude<ContractField["kind"], "text">, string> = { signature: "Client signs here", initials: "Initials", signed_date: "Date" }
export const initialsOf = (name: string): string => name.trim().split(/\s+/).map((w) => w[0]?.toUpperCase() ?? "").join("")
const longDay = (at: number): string => new Date(`${dayOf(at)}T12:00:00`).toLocaleDateString("en-US", { month: "long", day: "numeric", year: "numeric" })

/** The same rule the signed PDF follows: as large as reads well, smaller when the words need it. */
function Filled({ f, text, look }: { f: ContractField; text: string; look: string }) {
  const box = useRef<HTMLDivElement>(null), words = useRef<HTMLSpanElement>(null)
  useLayoutEffect(() => {
    const b = box.current!, w = words.current!
    for (let k = 1; k > 0.4; k -= 0.05) {
      b.style.setProperty("--fit", String(k))
      if (w.offsetHeight <= b.clientHeight + 1 && w.scrollWidth <= b.clientWidth) return
    }
  }, [text, look, f.w, f.h])
  return <div ref={box} data-field={f.id} class={cx("fill", look)} style={{ left: `${f.x * 100}%`, top: `${f.y * 100}%`, width: `${f.w * 100}%`, height: `${f.h * 100}%`, "--tall": `${f.h * 74}cqh` }}><span ref={words}>{text}</span></div>
}

type Props = {
  url: string; fields: ContractField[]; values: Record<string, string>
  /** What the client has typed so far, or signed with. */
  name?: string; signed?: number | null
  /** Marks what was filled in and what is still blank, for the studio to check. */
  checking?: boolean; focus?: string | null
}
export function ContractPages({ url, fields, values, name = "", signed = null, checking = false, focus = null }: Props) {
  const inside = (f: ContractField): { text: string; look: string } => {
    if (f.kind === "text") { const v = values[f.id] ?? ""; return v ? { text: v, look: checking ? "" : "plain" } : { text: f.label, look: checking ? "blank" : "plain" } }
    if (!name) return { text: THEIRS[f.kind], look: "theirs" }
    if (f.kind === "signed_date") return { text: longDay(signed ?? Date.now() / 1000), look: "plain" }
    return { text: f.kind === "initials" ? initialsOf(name) : name, look: "signed" }
  }
  return <PdfPages url={url} label="The contract" over={(page) => fields.filter((f) => f.page === page).map((f) => {
    const { text, look } = inside(f)
    return <Filled key={f.id} f={f} text={text} look={cx(look, f.id === focus && "focus")} />
  })} />
}
