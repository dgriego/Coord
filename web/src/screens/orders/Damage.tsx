// Something arrived broken: the photo to claim with, and the way to put it right.
import { useState } from "preact/hooks"
import { fileUrl } from "../../api/client.ts"
import type { Component, Item, PoDetail } from "../../api/types.ts"
import { Button, cx } from "../../ui/index.tsx"
import { ReceiveDialog } from "./Receive.tsx"

/** What's here from this order, one entry for each piece. */
const arrived = (d: PoDetail, items: Item[]): { item: Item; parts: Component[] }[] =>
  items.map((item) => ({ item, parts: d.components.filter((c) => c.stage === "received" && item.components.some((x) => x.id === c.id)) })).filter((a) => a.parts.length > 0)

export function Damages({ d, items }: { d: PoDetail; items: Item[] }) {
  const [replacing, setReplacing] = useState<Component[] | null>(null)
  return <>
    {arrived(d, items).map(({ item, parts }) => {
      const broken = item.flag === "Damaged", photo = parts.find((p) => p.receive_photo)?.receive_photo
      if (!broken && !photo) return null
      return <section key={item.id} class={cx("card pad cut-small", broken && "damage")} aria-label={`Damage to ${item.name}`}>
        {photo && <a href={fileUrl(photo)} target="_blank" rel="noopener" aria-label={`Photo of the damage to ${item.name}`}><img src={fileUrl(photo)} alt="" /></a>}
        <span class="grow"><b>{item.name} {broken ? "arrived damaged" : "is fine now"}</b><span class="muted small">{broken ? "It won't count as ready until a good one is here." : "The first one came damaged. This is the photo."}</span></span>
        {broken && <Button onClick={() => setReplacing(parts)}>The new one is here</Button>}
      </section>
    })}
    {replacing && <ReceiveDialog parts={replacing} items={items} onClose={() => setReplacing(null)} />}
  </>
}
