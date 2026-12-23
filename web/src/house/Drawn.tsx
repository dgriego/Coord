// A piece as the house draws it, for its card. A sofa looks like a sofa before anyone has found the photo,
// and once there is one the drawing sits in its corner, because the photo is often only the fabric.
import type { Item } from "../api/types.ts"
import { Swatch } from "../ui/index.tsx"
import { shapeFor } from "./shapes.tsx"
import { type Stage, stageOf } from "./stage.ts"

interface Look { name: string; color: string; stage: Stage }
export const Picture = ({ item: i }: { item: Item }) => {
  const look = { name: i.name, color: i.color, stage: stageOf(i) }
  return i.image ? <div class="photo-of"><Swatch color={i.color} image={i.image} weave /><Drawn {...look} /></div> : <Drawn {...look} />
}
/** The same picture for someone outside the studio, whose photos have addresses of their own. */
export const Art = ({ image, ...look }: Look & { image: string | null }) => (image ? <div class="photo-of"><img src={image} alt="" loading="lazy" /><Drawn {...look} /></div> : <Drawn {...look} />)

function Drawn({ name, color, stage }: Look) {
  const { w, h, draw } = shapeFor(name)
  // Small things stay smaller than sofas, but never too small to make out.
  const tall = Math.max(h + 16, (w + 24) * 0.625, 50), wide = tall * 1.6
  return <svg class="drawn" viewBox={`${w / 2 - wide / 2} ${h - tall + (tall - h) / 2} ${wide} ${tall}`} style={{ "--c": color, "--f": color }} aria-hidden><g class={`piece ${stage}`}>{draw}</g></svg>
}
