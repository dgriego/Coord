// The top of a card: the thing itself, whenever there is one to show.
import { ArrowRight } from "lucide-preact"
import { useState } from "preact/hooks"
import { fileUrl } from "../../api/client.ts"
import { useData } from "../../api/data.ts"
import type { Card, Item, Proposal } from "../../api/types.ts"
import { Dialog, money, Swatch } from "../../ui/index.tsx"

export function Visual({ card: c }: { card: Card }) {
  if (c.kind === "cutting") return <Compare card={c} />
  if (c.proposal_id) return <Pieces id={c.proposal_id} />
  if (c.item_id) return <Thing card={c} id={c.item_id} />
  return c.color && c.kind !== "task" ? <Swatch class="card-visual" color={c.color} weave /> : null
}

/** Side by side and touching, so a difference shows at the seam. */
function Compare({ card: c }: { card: Card }) {
  const [large, setLarge] = useState(false)
  const side = (file: string | null, name: string) => <figure><Swatch color={c.color ?? "#c2b7a4"} weave={!file} {...(file && { src: fileUrl(file) })} /><figcaption>{file ? name : `${name} (no photo yet)`}</figcaption></figure>
  const pair = <>{side(c.memo_file, "Your memo")}{side(c.cutting_file, "Their cutting")}</>
  return <>
    <button type="button" class="compare" aria-label="See the memo and the cutting larger" onClick={() => setLarge(true)}>{pair}</button>
    {large && <Dialog wide title="Memo and cutting" onClose={() => setLarge(false)}><div class="compare large">{pair}</div></Dialog>}
  </>
}

function Thing({ card: c, id }: { card: Card; id: string }) {
  const { data: item } = useData<Item>(`/items/${id}`)
  const color = item?.color ?? c.color ?? "#c2b7a4"
  return <div class="card-visual">
    <Swatch color={color} image={item?.image ?? null} weave />
    {c.was !== null && c.now !== null && <div class="was-now num"><s>{money(c.was)}</s><ArrowRight /><b>{money(c.now)}</b></div>}
  </div>
}

function Pieces({ id }: { id: string }) {
  const { data } = useData<Proposal>(`/proposals/${id}`)
  return <div class="card-visual pieces">{data?.lines?.slice(0, 5).map((l) => <Swatch key={l.id} color={l.color} image={l.image} weave />)}</div>
}
