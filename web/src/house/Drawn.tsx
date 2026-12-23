// A piece as the house draws it, for its card. A sofa looks like a sofa before anyone has found the photo,
// and once there is one the drawing sits in its corner, because the photo is often only the fabric.
import type { Item } from "../api/types.ts"
import { Swatch } from "../ui/index.tsx"
import { shapeFor } from "./shapes.tsx"
import { stageOf } from "./stage.ts"

export const Picture = ({ item }: { item: Item }) => (item.image ? <div class="photo-of"><Swatch color={item.color} image={item.image} weave /><Drawn item={item} /></div> : <Drawn item={item} />)

function Drawn({ item: i }: { item: Item }) {
  const { w, h, draw } = shapeFor(i.name)
  // Small things stay smaller than sofas, but never too small to make out.
  const tall = Math.max(h + 16, (w + 24) * 0.625, 50), wide = tall * 1.6
  return <svg class="drawn" viewBox={`${w / 2 - wide / 2} ${h - tall + (tall - h) / 2} ${wide} ${tall}`} style={{ "--c": i.color, "--f": i.color }} aria-hidden><g class={`piece ${stageOf(i)}`}>{draw}</g></svg>
}
