import { useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { refresh } from "../../api/data.ts"
import type { Schedule } from "../../api/types.ts"
import { signedIn } from "../../me.ts"
import { Action, Button, Dialog, Field, Input } from "../../ui/index.tsx"

/** Every change goes out with a reason and a date, so nobody has to guess later. */
export function IssueDialog({ s, number, onClose, onDone }: { s: Schedule; number: number; onClose: () => void; onDone: () => Promise<void> }) {
  const [note, setNote] = useState("")
  const [why, setWhy] = useState(() => s.changes.map((c) => ({ row_id: c.row_id, reason: c.reason, day: c.day ?? signedIn.value.today })))
  const set = (i: number, p: { reason?: string; day?: string }): void => setWhy(why.map((w, n) => (n === i ? { ...w, ...p } : w)))
  const missing = why.some((w) => !w.reason.trim() || !w.day)
  return <Dialog title={`Issue revision ${number}`} onClose={onClose}>
    {s.changes.length > 0 && <>
      <p class="muted" style={{ marginTop: 4 }}>Tell the contractor why each one changed.</p>
      <ol class="issue">{s.changes.map((c, i) => <li key={c.row_id}>
        <p><b class="mono">{c.tag}</b> {c.name}<span class="grid-change">{c.what}</span></p>
        <div><Input value={why[i]!.reason} autofocus={i === 0} onValue={(reason) => set(i, { reason })} placeholder={i === 0 ? "Client asked for two more" : "Why?"} aria-label={`Why ${c.tag} changed`} /><Input type="date" value={why[i]!.day} onValue={(day) => set(i, { day })} aria-label={`When ${c.tag} changed`} /></div>
      </li>)}</ol></>}
    <div style={{ marginTop: 16 }}><Field label="A note for everyone, if you like"><textarea class="textarea" value={note} onInput={(e) => setNote(e.currentTarget.value)} /></Field></div>
    <div class="dialog-foot"><Button onClick={onClose}>Not yet</Button><Action look="primary" disabled={missing} run={async () => { await api.post(`/schedules/${s.id}/issue`, { note, reasons: why }); await refresh(); await onDone() }}>Issue it</Action></div>
  </Dialog>
}
