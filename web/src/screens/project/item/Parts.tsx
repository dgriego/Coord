// What gets ordered to make this item, one vendor each.
import { Lock, Plus, X } from "lucide-preact"
import { useState } from "preact/hooks"
import type { Component, Item } from "../../../api/types.ts"
import { formatQuantity } from "../../../money/index.ts"
import { Link } from "../../../router.tsx"
import { Button, EditText, Field, money, MoneyField, QtyField, Switch } from "../../../ui/index.tsx"
import { addPart, removePart, saveParts } from "../save.ts"
import { Cloth } from "./Cloth.tsx"
import { VendorPick } from "./VendorPick.tsx"

export function Parts({ item }: { item: Item }) {
  const [name, setName] = useState("")
  const none = item.components.length === 0
  const add = (e: Event): void => { e.preventDefault(); if (name.trim()) { void addPart(item, name.trim()); setName("") } }
  return <>
    {item.components.map((c) => c.locked ? <Ordered key={c.id} item={item} part={c} /> : <Part key={c.id} item={item} part={c} />)}
    {none && <div class="one-piece"><p class="muted">Where are you buying it?</p><Button onClick={() => void addPart(item, item.name, item.qty * 1000)}>All from one vendor</Button></div>}
    <form class="add-part" onSubmit={add}><Plus /><input value={name} onInput={(e) => setName(e.currentTarget.value)} placeholder={none ? "Or name each part: frame, fabric" : "Add component"} aria-label="Add component" maxLength={200} enterKeyHint="done" />{name.trim() && <Button size="sm" type="submit">Add</Button>}</form>
  </>
}

function Part({ item, part: c }: { item: Item; part: Component }) {
  const set = (change: Partial<Component>): void => void saveParts(item, item.components.map((x) => (x.id === c.id ? { ...x, ...change } : x)))
  return <div class="part">
    <div class="row"><EditText wraps class="part-name" value={c.name} aria-label="Component name" onSave={(name) => { if (name) set({ name }) }} />
      {c.po_code && c.po_id && <Link to={`/po/${c.po_id}`} class="small muted">On a draft</Link>}
      <Button look="ghost" size="sm" icon aria-label={`Remove ${c.name}`} onClick={() => void removePart(item, c)}><X /></Button></div>
    <div class="part-fields">
      <Field label="From"><VendorPick part={c} onPick={(v) => set({ vendor_id: v?.id ?? null, vendor_name: v?.name ?? null })} /></Field>
      <QtyField label="Quantity" value={c.qty} onValue={(qty) => { if (qty) set({ qty }) }} />
      <Field label="Unit"><EditText value={c.unit} aria-label="Unit" onSave={(unit) => set({ unit: unit || "ea" })} /></Field>
      {item.costs && <MoneyField label="Cost each" value={c.unit_cost} onValue={(unit_cost) => { if (unit_cost !== null) set({ unit_cost }) }} />}
    </div>
    <div class="row com"><Switch on={c.com} onToggle={() => set({ com: !c.com })} aria-label="COM, customer's own material" /><span><b>COM</b> <span class="muted">Fabric you buy, shipped to the workroom.</span></span></div>
    {c.com && <><Field label="Ship to"><EditText multiline value={c.ship_to} aria-label="Ship to" placeholder="The workroom's name and address" onSave={(ship_to) => set({ ship_to })} /></Field><Cloth item={item} part={c} /></>}
  </div>
}

/** Once a purchase order is sent, what's on it is what was agreed. */
function Ordered({ item, part: c }: { item: Item; part: Component }) {
  return <div class="part ordered">
    <div class="row spread"><b>{c.name}</b><Link to={`/po/${c.po_id}`} class="locked" title="It was sent, so it can't change here"><Lock />On {c.po_code}</Link></div>
    <p class="small muted">{[c.vendor_name, `${formatQuantity(c.qty)} ${c.unit}`, c.unit_cost !== null && `${money(c.unit_cost)} each`].filter(Boolean).join(", ")}</p>
    {c.com && <><p class="small muted">Ships to {c.ship_to || "the studio"}</p><Cloth item={item} part={c} /></>}
  </div>
}
