import { Link as LinkIcon, Plus } from "lucide-preact"
import { useState } from "preact/hooks"
import type { Id } from "../../api/types.ts"
import { addFromLink, addNamed, isLink } from "./add.ts"

/** Stays open after each one, because rooms fill up several things at a time. */
export function AddItem({ project, room, roomName, open: start = false }: { project: Id; room: Id; roomName: string; open?: boolean }) {
  const [open, setOpen] = useState(start), [text, setText] = useState("")
  const add = (what: string): void => {
    if (!what.trim()) return
    setText("")
    void (isLink(what) ? addFromLink(project, room, what) : addNamed(project, room, what.trim()))
  }
  if (!open) return <button type="button" class="add-thing" aria-label={`Add something to ${roomName}`} onClick={() => setOpen(true)}><Plus />Add</button>
  return <form class="add-thing open" onSubmit={(e) => { e.preventDefault(); add(text) }}>
    <input autofocus ref={(el) => { if (!start) el?.focus() }} value={text} placeholder="Name it" aria-label={`Name something for ${roomName}, or paste a link`} maxLength={300} enterKeyHint="done"
      onInput={(e) => setText(e.currentTarget.value)} onKeyDown={(e) => { if (e.key === "Escape") setOpen(false) }} onBlur={() => { if (!text.trim() && !start) setOpen(false) }}
      onPaste={(e) => { const link = e.clipboardData?.getData("text") ?? ""; if (isLink(link)) { e.preventDefault(); add(link) } }} />
    <span class="small faint row gap-4"><LinkIcon />or paste a link</span>
  </form>
}
