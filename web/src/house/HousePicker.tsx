// What a project's house looks like: its color, and its style, every one shown in that color.
import { Plus } from "lucide-preact"
import type { HouseStyle } from "../api/types.ts"
import { Facade, HOUSES, STYLES } from "./Facade.tsx"

/** House paints, brighter than the fabrics and finishes that pieces come in. */
export const PAINTS = ["#7b8b69", "#5b86ad", "#c4694f", "#d9a441", "#5f8f8b", "#8a6fa3", "#d08a93", "#3f5f4a", "#2f4a68", "#9c3f3a", "#8b5e3c", "#b3a48c", "#7f8a94", "#33383d"]

interface Picks { house: HouseStyle; color: string; onHouse: (h: HouseStyle) => void; onColor: (c: string) => void }
export function HousePicker({ house, color, onHouse, onColor }: Picks) {
  const own = !PAINTS.includes(color)
  return <>
    <div class="field" role="group" aria-label="Color"><span>What color?</span><div class="colors">
      {PAINTS.map((c) => <button key={c} type="button" style={{ "--c": c }} aria-label={`Color ${c}`} aria-pressed={c === color} onClick={() => onColor(c)} />)}
      <label class="any-color" data-on={own} style={{ "--c": own ? color : "transparent" }}><input type="color" aria-label="Any color" value={color} onChange={(e) => onColor(e.currentTarget.value)} />{!own && <Plus />}</label>
    </div></div>
    <div class="field" role="group" aria-label="Style"><span>What kind of house?</span><div class="styles">{STYLES.map((s) => <button key={s} type="button" class="style" aria-pressed={s === house} onClick={() => onHouse(s)}><span class="style-sky"><Facade house={s} color={color} lights={s === house ? 9 : 0} sketch={false} /></span>{HOUSES[s].label}</button>)}</div></div>
  </>
}
