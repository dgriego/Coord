import { Trash2 } from "lucide-preact"
import type { ContractField, FieldKind } from "../../../api/types.ts"
import { signedIn } from "../../../me.ts"
import { Button, EditText, Field } from "../../../ui/index.tsx"

type Choice = { kind: FieldKind; fills: string; label: string }
const choices = (first: string): { who: string; options: Choice[] }[] => [
  { who: "Coord fills in", options: [
    { kind: "text", fills: "client.name", label: "Client name" }, { kind: "text", fills: "client.address", label: "Client address" }, { kind: "text", fills: "project.name", label: "Project name" },
    { kind: "text", fills: "today", label: "Date sent" }, { kind: "text", fills: "upfront.amount", label: `${first} amount` }, { kind: "text", fills: "upfront.name", label: `The word “${first.toLowerCase()}”` }] },
  { who: "The client fills in", options: [{ kind: "signature", fills: "", label: "Signature" }, { kind: "signed_date", fills: "", label: "Date signed" }, { kind: "initials", fills: "", label: "Initials" }] },
]
const same = (f: ContractField, c: Choice): boolean => f.kind === c.kind && f.fills === c.fills
const find = (f: ContractField): Choice | undefined => choices(signedIn.value.studio.upfront_name).flatMap((g) => g.options).find((c) => same(f, c))

export const saysWhat = (f: ContractField): string => find(f)?.label ?? (f.label || "What goes here?")

export function FillPanel({ f, set, remove }: { f: ContractField; set: (p: Partial<ContractField>) => void; remove: () => void }) {
  const typed = f.kind === "text" && f.fills === ""
  return <section class="card pad fill-panel">
    <h3>What goes here?</h3>
    {choices(signedIn.value.studio.upfront_name).map((g) => <div key={g.who}><p class="muted small">{g.who}</p><div class="row wrap gap-4">{g.options.map((c) => <button key={c.label} type="button" class="pick-chip" aria-pressed={same(f, c)} onClick={() => set(c)}>{c.label}</button>)}</div></div>)}
    <div><p class="muted small">You type it for each client</p>
      {typed ? <Field label="Call it"><EditText aria-label="Call it" placeholder="Start date" value={f.label} onSave={(label) => set({ label })} /></Field> : <button type="button" class="pick-chip" aria-pressed={false} onClick={() => set({ kind: "text", fills: "", label: "" })}>Something else</button>}</div>
    <Button look="ghost" size="sm" onClick={remove}><Trash2 />Remove box</Button>
  </section>
}
