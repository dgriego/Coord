import { Plus } from "lucide-preact"
import { useEffect, useId, useState } from "preact/hooks"
import { useData } from "../../../api/data.ts"
import type { Component, Vendor } from "../../../api/types.ts"
import { attempt, cx } from "../../../ui/index.tsx"
import { vendorNamed } from "../add.ts"

const SHOWN = 6
/** Type a name. If you've never bought from them, that's how they're added. */
export function VendorPick({ part, onPick }: { part: Component; onPick: (v: Vendor | null) => void }) {
  const id = useId(), saved = part.vendor_name ?? ""
  const [text, setText] = useState(saved), [open, setOpen] = useState(false), [at, setAt] = useState(0)
  useEffect(() => setText(saved), [saved])
  const vendors = useData<Vendor[]>(open ? "/vendors" : null).data ?? []
  const typed = text.trim(), lower = typed.toLowerCase(), found = vendors.filter((v) => typed === saved || v.name.toLowerCase().includes(lower)).slice(0, SHOWN)
  const isNew = typed !== "" && !vendors.some((v) => v.name.toLowerCase() === lower), count = found.length + (isNew ? 1 : 0)

  const close = (): void => { setOpen(false); setText(saved) }
  const choose = async (n: number): Promise<void> => {
    setOpen(false)
    const known = found[n]
    if (known) { setText(known.name); onPick(known) } else if (isNew) await attempt(async () => onPick(await vendorNamed(typed)))
  }
  const onKeyDown = (e: KeyboardEvent): void => {
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.key]
    if (step && count) { e.preventDefault(); setOpen(true); setAt((at + step + count) % count) }
    if (e.key === "Enter" && open) { e.preventDefault(); void choose(at) }
    if (e.key === "Escape" && open) { e.preventDefault(); e.stopPropagation(); close() }
  }
  const blur = (): void => { if (typed === "" && saved) { setOpen(false); onPick(null) } else close() }
  const row = (n: number, inside: preact.ComponentChildren) => <div key={n} id={`${id}-${n}`} role="option" aria-selected={n === at} class={cx("vendor-row", n === at && "on")} onMouseDown={(e) => { e.preventDefault(); void choose(n) }} onMouseMove={() => setAt(n)}>{inside}</div>
  return <div class="vendor-pick">
    <input class="input" role="combobox" aria-expanded={open} aria-controls={id} aria-activedescendant={open ? `${id}-${at}` : undefined} aria-label="Vendor" autocomplete="off" value={text} placeholder="Vendor" maxLength={200}
      onFocus={(e) => { setOpen(true); setAt(0); e.currentTarget.select() }} onInput={(e) => { setText(e.currentTarget.value); setOpen(true); setAt(0) }} onKeyDown={onKeyDown} onBlur={blur} />
    {open && count > 0 && <div id={id} role="listbox" class="vendor-list">{found.map((v, n) => row(n, v.name))}{isNew && row(found.length, <><Plus />Add “{typed}”</>)}</div>}
  </div>
}
