import { useState } from "preact/hooks"
import { api } from "../../../api/client.ts"
import type { ItemType } from "../../../api/types.ts"
import { Action, Button, Field, Input, Select } from "../../../ui/index.tsx"
import { save } from "../save.ts"

/** Made once, then every item of this type asks the same questions. */
export function NewType({ tops, onClose, onMade }: { tops: ItemType[]; onClose: () => void; onMade: (id: string) => void }) {
  const [name, setName] = useState(""), [parent, setParent] = useState(""), [fields, setFields] = useState("")
  const make = async (): Promise<void> => {
    let made: string | undefined
    const input = { name: name.trim(), fields: fields.split(",").map((f) => f.trim()).filter(Boolean), ...(parent && { parent_id: parent }) }
    await save(async () => { made = (await api.post<ItemType[]>("/types", input)).find((t) => t.name === input.name && (t.parent_id ?? "") === parent)?.id })
    if (made) onMade(made)
  }
  return <div class="new-type">
    <div class="grid-2"><Field label="Name"><Input autofocus value={name} onValue={setName} placeholder="Table lamp" maxLength={100} /></Field>
      <Field label="A kind of"><Select value={parent} onPick={setParent} options={[{ value: "", label: "Its own thing" }, ...tops.map((t) => ({ value: t.id, label: t.name }))]} /></Field></div>
    <Field label="What should it ask?" hint="Separate with commas"><Input value={fields} onValue={setFields} placeholder="Bulb, shade, cord color" /></Field>
    <div class="row"><Action look="primary" size="sm" disabled={!name.trim()} run={make}>Make the type</Action><Button look="ghost" size="sm" onClick={onClose}>Never mind</Button></div>
  </div>
}
