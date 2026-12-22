import { Plus, X } from "lucide-preact"
import { useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { patchData, refresh, useData } from "../../api/data.ts"
import type { Cents, Milestone, MilestonePatch } from "../../api/types.ts"
import { Action, attempt, Button, CheckMark, cx, Field, Input, money, MoneyField, toast } from "../../ui/index.tsx"

/** A flat fee, in its named parts. Ticking one puts it on the next invoice. */
export function Milestones({ project }: { project: string }) {
  const path = `/projects/${project}/milestones`
  const { data } = useData<Milestone[]>(path)
  const [adding, setAdding] = useState(false)
  const [name, setName] = useState("")
  const [amount, setAmount] = useState<Cents | null>(null)
  if (!data) return null
  const save = async (m: Milestone, p: MilestonePatch): Promise<void> => {
    patchData<Milestone[]>(path, (l) => l.map((x) => (x.id === m.id ? { ...x, done: p.done ? Date.now() / 1000 : null } : x)))
    await attempt(() => api.patch(`/milestones/${m.id}`, p))
    await refresh()
  }
  const remove = async (m: Milestone): Promise<void> => {
    if (await attempt(() => api.delete(`/milestones/${m.id}`))) toast(`Took out ${m.name}`, { undo: () => void attempt(() => api.post(path, { name: m.name, amount: m.amount })).then(refresh) })
    await refresh()
  }
  const add = async (): Promise<void> => { await api.post(path, { name: name.trim(), amount }); setName(""); setAmount(null); setAdding(false); await refresh() }
  return <section class="doc-group"><div class="tab-head"><h2>The fee</h2><b class="num fee-sum">{money(data.reduce((s, m) => s + m.amount, 0))}</b></div>
    <div class="card doc-list">{data.map((m) => <div key={m.id} class="fee-part">
      <CheckMark on={m.done !== null} onToggle={() => { if (!m.invoice_id) void save(m, { done: m.done === null }) }} aria-label={`${m.name} is done`} />
      <span class="grow"><b>{m.name}</b><span class="muted small">{m.invoice_id ? "Invoiced" : m.done ? "Goes on the next invoice" : ""}</span></span><span class="num">{money(m.amount)}</span>
      {m.invoice_id ? <span class="fee-gap" /> : <Button look="ghost" size="sm" icon aria-label={`Take out ${m.name}`} onClick={() => void remove(m)}><X /></Button>}</div>)}
      <div class={cx("fee-part", adding && "fee-new")}>{adding ? <>
        <Field label="Part"><Input autofocus value={name} onValue={setName} placeholder="Selections" /></Field><MoneyField label="Amount" value={amount} onValue={setAmount} />
        <Action look="primary" disabled={!name.trim() || amount === null} run={add}>Add</Action></> : <Button look="ghost" onClick={() => setAdding(true)}><Plus />Add a part</Button>}</div>
    </div></section>
}
