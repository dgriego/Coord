// Lettering inside a drawing. It gets a little smaller to fit, then it's cut short. Never squeezed.
import { signal } from "@preact/signals"

const DISPLAY = '"Bricolage Grotesque Variable", "Avenir Next", system-ui, sans-serif'
const pen = document.createElement("canvas").getContext("2d")
/** Letters measure differently once the real font is in. */
const fonts = signal(0)
document.fonts.addEventListener("loadingdone", () => { fonts.value++ })

export interface Fitted { text: string; size: number; width: number }
/** `measure` says how wide a text is at 1px. */
export function fitWith(measure: (t: string) => number, text: string, room: number, size: number, least: number): Fitted {
  const wide = measure(text), at = Math.min(size, Math.max(least, room / wide))
  if (wide * at <= room + 0.01) return { text, size: at, width: wide * at }
  let n = text.length - 1
  while (n > 0 && measure(`${text.slice(0, n).trimEnd()}…`) * at > room) n--
  // One letter and three dots tell nobody anything.
  const short = n > 1 ? `${text.slice(0, n).trimEnd()}…` : ""
  return { text: short, size: at, width: measure(short) * at }
}
export function fit(text: string, room: number, size: number, least: number, weight = 620): Fitted {
  void fonts.value
  return fitWith((t) => {
    if (!pen) return t.length * 0.56
    pen.font = `${weight} 100px ${DISPLAY}`
    return pen.measureText(t).width / 100
  }, text, room, size, least)
}
