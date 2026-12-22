import { useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { forgetEverything } from "../../api/data.ts"
import { me, signedIn } from "../../me.ts"
import { go } from "../../router.tsx"
import { Action, Button, Dialog, EditText, Field, Input, Select } from "../../ui/index.tsx"
import { saveStudio } from "./save.ts"

const DAYS = [2, 3, 5, 7, 10, 14].map((n) => ({ value: String(n), label: `${n} days` }))
const withNow = (n: number) => (DAYS.some((d) => d.value === String(n)) ? DAYS : [{ value: String(n), label: `${n} days` }, ...DAYS])

function DeleteStudio({ name, onClose }: { name: string; onClose: () => void }) {
  const [typed, setTyped] = useState("")
  return <Dialog title={`Delete ${name}?`} onClose={onClose}>
    <p class="muted" style={{ margin: "6px 0 16px" }}>Every project, photo, order and contract goes, for everyone on the team. Links you've sent stop working. This can't be undone.</p>
    <Field label={`Type ${name} to go ahead`}><Input value={typed} onValue={setTyped} autocomplete="off" /></Field>
    <div class="dialog-foot"><Button onClick={onClose}>Keep it</Button><Action look="danger" disabled={typed.trim() !== name} run={async () => { await api.delete("/studio"); forgetEverything(); go("/", true); me.value = null }}>Delete everything</Action></div>
  </Dialog>
}

export function StudioSettings() {
  const { studio: s } = signedIn.value
  const [deleting, setDeleting] = useState(false)
  const zones = Intl.supportedValuesOf("timeZone").filter((z) => z.startsWith("America/") || z.startsWith("Pacific/") || z === s.tz)
  return <>
    <header class="set-head"><h2>Studio</h2><p>What clients and vendors see on everything you send.</p></header>
    <section class="card pad set-form">
      <Field label="Name"><EditText aria-label="Studio name" value={s.name} onSave={(name) => { if (name) void saveStudio({ name }) }} /></Field>
      <Field label="Address"><EditText multiline aria-label="Address" value={s.address} onSave={(address) => void saveStudio({ address })} /></Field>
      <Field label="Orders ship to" hint="Unless a piece goes somewhere else, like a workroom."><EditText multiline aria-label="Orders ship to" placeholder="Your receiving warehouse" value={s.ship_to} onSave={(ship_to) => void saveStudio({ ship_to })} /></Field>
      <Field label="Time zone"><Select value={s.tz} onPick={(tz) => void saveStudio({ tz })} options={zones.map((z) => ({ value: z, label: z.split("/").slice(1).join(", ").replaceAll("_", " ") }))} /></Field>
    </section>
    <h3 class="set-sub">When to nudge you</h3>
    <section class="card pad set-form">
      <div class="set-line"><span>A vendor hasn't confirmed an order</span><Select small aria-label="Vendor nudge" value={String(s.ack_days)} onPick={(v) => void saveStudio({ ack_days: Number(v) })} options={withNow(s.ack_days)} /></div>
      <div class="set-line"><span>A client has gone quiet on a proposal</span><Select small aria-label="Client nudge" value={String(s.proposal_days)} onPick={(v) => void saveStudio({ proposal_days: Number(v) })} options={withNow(s.proposal_days)} /></div>
    </section>
    <div class="set-end"><Button look="ghost" onClick={() => setDeleting(true)}>Delete this studio</Button></div>
    {deleting && <DeleteStudio name={s.name} onClose={() => setDeleting(false)} />}
  </>
}
