import { Check, Plus } from "lucide-preact"
import { useState } from "preact/hooks"
import { cx } from "../../ui/index.tsx"

const USUAL = ["Living room", "Kitchen", "Dining room", "Primary bedroom", "Primary bath", "Entry", "Office", "Powder room", "Guest bedroom", "Nursery", "Outdoor"]

/** Tap the rooms you're doing. Anything else, type. */
export function RoomChips({ chosen, onToggle }: { chosen: string[]; onToggle: (name: string) => void }) {
  const [text, setText] = useState("")
  const own = chosen.filter((r) => !USUAL.includes(r))
  const add = (): void => {
    const name = text.trim()
    if (name && !chosen.includes(name)) onToggle(name)
    setText("")
  }
  return <div class="chips">
    {[...USUAL, ...own].map((r) => { const on = chosen.includes(r); return <button key={r} type="button" class={cx("chip", on && "on")} aria-pressed={on} onClick={() => onToggle(r)}>{on ? <Check /> : <Plus />}{r}</button> })}
    <input class="chip-input" value={text} placeholder="Another room" aria-label="Another room" maxLength={100} onInput={(e) => setText(e.currentTarget.value)} onBlur={add} onKeyDown={(e) => { if (e.key === "Enter") { e.preventDefault(); add() } }} />
  </div>
}
