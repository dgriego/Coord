// An item, open over the wall. Every field saves when you leave it.
import "../../../styles/item.css"
import { Copy, ExternalLink, Palette, Trash2 } from "lucide-preact"
import type { ComponentChildren } from "preact"
import { useState } from "preact/hooks"
import { api, fileUrl } from "../../../api/client.ts"
import type { Hub, Item } from "../../../api/types.ts"
import { Button, ColorPicker, EditText, FileDrop, Pill, Popover, Sheet, stepLabel, Swatch, toast, Track } from "../../../ui/index.tsx"
import { ReceiveDialog } from "../../orders/Receive.tsx"
import { QuickAdd } from "../../tasks/QuickAdd.tsx"
import { TaskRow } from "../../tasks/TaskRow.tsx"
import { removeItem, save, saveItem } from "../save.ts"
import { Basics } from "./Basics.tsx"
import { Journey } from "./Journey.tsx"
import { Parts } from "./Parts.tsx"
import { Freight, Price } from "./Price.tsx"

export function ItemSheet({ item: i, hub, onClose, next }: { item: Item; hub: Hub; onClose: () => void; /** The move to make now, above everything else. */ next?: ComponentChildren }) {
  const room = hub.rooms.find((r) => r.id === i.room_id), tasks = hub.tasks.filter((t) => t.link_kind === "item" && t.link_id === i.id)
  const copyIt = async (): Promise<void> => { if (await save(() => api.post<Item>(`/items/${i.id}/copy`, { room_id: i.room_id }))) { onClose(); toast(`Another ${i.name} is in ${room?.name}`) } }
  return <Sheet label={i.name} onClose={onClose}>
    <div class="sheet-body item-sheet">
      <Looks item={i} />
      <div class="item-top"><EditText wraps class="item-name" value={i.name} aria-label="Item name" onSave={(name) => { if (name) void saveItem(i, { name }) }} /></div>
      <div class="item-title">
        <div class="row small muted"><span>{stepLabel(i.journey)}</span>{i.flag && <Pill tone="warn">{i.flag}</Pill>}</div>
        <Track at={i.journey} stuck={i.flag === "Damaged"} />
        {i.client_note && <blockquote class="client-note">“{i.client_note}”<span class="xs muted">{hub.project.client_name}</span></blockquote>}
      </div>
      {next}
      {i.flag === "Damaged" && <Broken item={i} />}
      <Basics item={i} rooms={hub.rooms} />
      <Section title="Made of"><Parts item={i} /></Section>
      <Section title="Price"><Price item={i} /></Section>
      <Section title="Freight"><Freight item={i} /></Section>
      <Section title="Where it is"><Journey item={i} activity={hub.activity} active={hub.project.status === "active"} /></Section>
      <Section title="To do">
        {tasks.map((t) => <TaskRow key={t.id} task={t} hideLink />)}
        <QuickAdd about={{ project_id: i.project_id, link_kind: "item", link_id: i.id }} placeholder="Add a to-do about this" />
      </Section>
      <Section title="Notes">
        <EditText multiline value={i.notes} aria-label="Notes" placeholder="Anything to remember about it" onSave={(notes) => void saveItem(i, { notes })} />
        <div class="row"><EditText value={i.source_url} aria-label="Web page" placeholder="Where you found it (a link)" onSave={(source_url) => void saveItem(i, { source_url })} />{i.source_url && <a class="btn icon" href={i.source_url} target="_blank" rel="noreferrer" aria-label="Open the page"><ExternalLink /></a>}</div>
      </Section>
      <div class="row spread item-foot"><Button look="ghost" size="sm" onClick={() => void copyIt()}><Copy />Make a copy</Button><Button look="ghost" size="sm" class="danger-text" onClick={() => { onClose(); void removeItem(i) }}><Trash2 />Delete</Button></div>
    </div>
  </Sheet>
}

/** The photo to claim with, and the way to put it right. */
function Broken({ item: i }: { item: Item }) {
  const [replacing, setReplacing] = useState(false)
  const here = i.components.filter((c) => c.stage === "received"), photo = here.find((c) => c.receive_photo)?.receive_photo
  return <section class="item-section" aria-label="Damage">
    <div class="card pad cut-small damage">{photo && <a href={fileUrl(photo)} target="_blank" rel="noopener" aria-label="Photo of the damage"><img src={fileUrl(photo)} alt="" /></a>}
      <span class="grow"><b>Arrived damaged</b><span class="muted small">It won't count as ready until a good one is here.</span></span><Button onClick={() => setReplacing(true)}>The new one is here</Button></div>
    {replacing && <ReceiveDialog parts={here} items={[i]} onClose={() => setReplacing(false)} />}
  </section>
}

const Section = ({ title, children }: { title: string; children: ComponentChildren }) => <section class="item-section" aria-label={title}><h3>{title}</h3>{children}</section>

/** The whole photo over a soft blur of itself, or its main material until there is one. */
function Looks({ item: i }: { item: Item }) {
  return <div class="item-looks">
    {i.image && <img class="behind" src={fileUrl(i.image)} alt="" />}
    <Swatch color={i.color} image={i.image} weave class={i.image ? "photo" : ""} />
    <Popover label="Change the photo or color" class="btn sm" trigger={<><Palette />{i.image ? "Change" : "Photo or color"}</>}>
      {(close) => <div class="stack gap-12">
        <FileDrop accept="image/*" onFile={async (f) => { const { id } = await api.upload(f); close(); await saveItem(i, { image: id }) }}><span class="small">Drop a photo, or choose one</span></FileDrop>
        <ColorPicker value={i.color} onPick={(color) => void saveItem(i, { color })} />
        {i.image && <Button look="ghost" size="sm" onClick={() => { close(); void saveItem(i, { image: "" }) }}>Take the photo off</Button>}
      </div>}
    </Popover>
  </div>
}
