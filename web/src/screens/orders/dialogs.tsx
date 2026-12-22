import { Check } from "lucide-preact"
import { useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { refresh } from "../../api/data.ts"
import type { BoardColumn, OrderLine } from "../../api/types.ts"
import { Action, Button, COLORS, ColorPicker, Dialog, Dot, Field, Input, Select } from "../../ui/index.tsx"

export function MoveDialog({ line, columns, onPick, onClose }: { line: OrderLine; columns: BoardColumn[]; onPick: (id: string) => void; onClose: () => void }) {
  return <Dialog title="Move to" onClose={onClose}>
    <p class="muted">{line.name}</p>
    <div class="move-list">{columns.map((c) => <button key={c.id} type="button" aria-current={c.id === line.column_id} onClick={() => onPick(c.id)}><Dot color={c.color} />{c.name}{c.id === line.column_id && <Check />}</button>)}</div>
  </Dialog>
}

export function ColumnDialog({ column, columns, onClose }: { column: BoardColumn | null; columns: BoardColumn[]; onClose: () => void }) {
  const [name, setName] = useState(column?.name ?? "")
  const [color, setColor] = useState(column?.color ?? COLORS[10]!)
  const [after, setAfter] = useState(columns.find((c) => c.stage === "acknowledged")?.id ?? columns[0]!.id)
  const save = async (): Promise<void> => {
    if (column) await api.patch(`/columns/${column.id}`, { name: name.trim(), color })
    else await api.post("/columns", { name: name.trim(), color, after, stage: columns.find((c) => c.id === after)!.stage })
    await refresh()
    onClose()
  }
  return <Dialog title={column ? "Edit column" : "Add a column"} onClose={onClose}>
    <form class="stack gap-16" style={{ marginTop: 16 }} onSubmit={(e) => { e.preventDefault(); e.currentTarget.querySelector<HTMLButtonElement>(".btn.primary")?.click() }}>
      <Field label="Name"><Input value={name} onValue={setName} autofocus placeholder="At the upholsterer" maxLength={40} /></Field>
      <div class="field"><span>Color</span><ColorPicker value={color} onPick={setColor} /></div>
      {!column && <Field label="Goes after"><Select value={after} onPick={setAfter} options={columns.map((c) => ({ value: c.id, label: c.name }))} /></Field>}
      <div class="dialog-foot" style={{ marginTop: 6 }}><Button onClick={onClose}>Cancel</Button><Action look="primary" disabled={!name.trim()} run={save}>{column ? "Save" : "Add column"}</Action></div>
    </form>
  </Dialog>
}
