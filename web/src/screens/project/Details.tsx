import { Check } from "lucide-preact"
import type { ComponentChildren } from "preact"
import type { Project } from "../../api/types.ts"
import { signedIn, team } from "../../me.ts"
import { Avatar, Button, ColorPicker, cx, Dialog, EditText, Field, MoneyField, RateField, TimeField } from "../../ui/index.tsx"
import { saveProject } from "./save.ts"

/** Each field saves when you leave it. */
export function Details({ project: p, onClose, look }: { project: Project; onClose: () => void; /** Stands in for the color, where a project looks like more than one. */ look?: ComponentChildren }) {
  const set = (change: Parameters<typeof saveProject>[1]) => void saveProject(p.id, change)
  const upfront = signedIn.value.studio.upfront_name.toLowerCase()
  return <Dialog title="Project details" onClose={onClose}>
    <div class="stack gap-16 details">
      <div class="grid-2"><Field label="Name"><EditText value={p.name} aria-label="Name" onSave={(name) => set({ name })} /></Field><Field label="Code" hint="Starts every order number"><EditText value={p.code} aria-label="Code" onSave={(code) => set({ code: code.toUpperCase() })} /></Field></div>
      <div class="grid-2"><Field label="Client"><EditText value={p.client_name} aria-label="Client" onSave={(client_name) => set({ client_name })} /></Field><Field label="Client's phone"><EditText value={p.client_phone} aria-label="Client's phone" onSave={(client_phone) => set({ client_phone })} /></Field></div>
      <Field label="Client's email"><EditText value={p.client_email} aria-label="Client's email" onSave={(client_email) => set({ client_email })} /></Field>
      <Field label="Job site"><EditText value={p.address} aria-label="Job site" onSave={(address) => set({ address })} /></Field>
      {p.status === "pending" ? <p class="small muted">The hourly rate and hours unlock once the contract is signed and the {upfront} is in.</p>
        : <div class="grid-3"><MoneyField label="Hourly rate" value={p.rate} onValue={(rate) => { if (rate !== null) set({ rate }) }} /><TimeField label="Hours budgeted" value={p.budget} placeholder="60h" onValue={(budget) => { if (budget !== null) set({ budget }) }} /><RateField label="Sales tax" value={p.tax} onValue={(tax) => { if (tax !== null) set({ tax }) }} /></div>}
      <div class="field"><span>Team</span><TeamPicker chosen={p.team} onChange={(ids) => set({ team: ids })} /></div>
      {look ?? <div class="field"><span>Color</span><ColorPicker value={p.color} onPick={(color) => set({ color })} /></div>}
    </div>
    <div class="dialog-foot"><Button look="primary" onClick={onClose}>Done</Button></div>
  </Dialog>
}

export const TeamPicker = ({ chosen, onChange }: { chosen: string[]; onChange: (ids: string[]) => void }) => <div class="chips">{team.value.map((p) => {
  const on = chosen.includes(p.id)
  return <button key={p.id} type="button" class={cx("chip person", on && "on")} aria-pressed={on} onClick={() => onChange(on ? chosen.filter((x) => x !== p.id) : [...chosen, p.id])}><Avatar person={p} />{p.name.split(" ")[0]}{on && <Check />}</button>
})}</div>
