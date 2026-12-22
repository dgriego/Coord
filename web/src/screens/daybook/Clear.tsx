// An empty deck is a reward. The same quiet room, in the light of whatever time it is.
import type { ComponentChildren } from "preact"

export type Daypart = "morning" | "midday" | "afternoon" | "evening"
export const daypart = (hour = new Date().getHours()): Daypart => (hour < 5 || hour >= 18 ? "evening" : hour < 11 ? "morning" : hour < 15 ? "midday" : "afternoon")

const WORDS: Record<Daypart, [string, string]> = {
  morning: ["Your desk is clear", "And it's still morning. Go make something beautiful."],
  midday: ["That's everything", "Nothing is waiting on you. Lunch, away from the screen?"],
  afternoon: ["All caught up", "The light is lovely right now. Go stand in a room."],
  evening: ["You're done for today", "It will all be here tomorrow. Go home."],
}
/** Where the window's light lands: how far along the wall, how stretched, how slanted. */
const LIGHT: Record<Daypart, string> = {
  morning: "translate(150 60) skewY(14) scale(1.15 1)", midday: "translate(330 40) skewY(5) scale(.8 .86)",
  afternoon: "translate(330 100) skewY(-15) scale(1.5 .96)", evening: "translate(120 50) skewY(9) scale(.9 .9)",
}

export function Clear({ part = daypart(), children }: { part?: Daypart; children?: ComponentChildren }) {
  const [title, line] = WORDS[part]
  return <section class="clear" data-part={part} aria-live="polite">
    <Room part={part} />
    <div class="clear-words"><h2>{title}</h2><p>{line}</p>{children}</div>
  </section>
}

export function Room({ part }: { part: Daypart }) {
  return <svg class="clear-room" viewBox="0 0 800 380" preserveAspectRatio="xMidYMax slice" aria-hidden>
    <defs><radialGradient id="glow"><stop stop-color="var(--glow)" stop-opacity=".95" /><stop offset="1" stop-color="var(--glow)" stop-opacity="0" /></radialGradient></defs>
    <rect width="800" height="380" fill="var(--wall)" />
    <g class="clear-light" transform={LIGHT[part]}>{[0, 1, 2].flatMap((x) => [0, 1].map((y) => <rect key={`${x}${y}`} x={x * 58} y={y * 88} width="51" height="80" rx="2" />))}</g>
    <circle class="clear-glow" cx="648" cy="118" r="250" fill="url(#glow)" />
    <rect y="308" width="800" height="72" fill="var(--floor)" /><rect y="304" width="800" height="4" fill="#0000000f" />
    <ellipse cx="440" cy="342" rx="250" ry="19" fill="#0000001a" />
    <g class="clear-frame"><rect x="372" y="86" width="84" height="106" rx="2" fill="var(--paper-2)" /><circle cx="414" cy="128" r="20" fill="#b4532a" opacity=".75" /><path d="M386 170q28-24 56 0" stroke="#7b8b69" stroke-width="7" fill="none" stroke-linecap="round" /></g>
    <g fill="var(--chair)"><path d="M352 232q0-34 34-34h96q34 0 34 34v52H352z" /><rect x="334" y="244" width="38" height="62" rx="18" /><rect x="496" y="244" width="38" height="62" rx="18" /></g>
    <rect x="368" y="258" width="132" height="34" rx="14" fill="var(--cushion)" /><path d="M356 304l-7 34M512 304l7 34" stroke="var(--wood)" stroke-width="7" stroke-linecap="round" />
    <path d="M556 272h64M588 272v64M570 337h36" stroke="var(--wood)" stroke-width="6" stroke-linecap="round" />
    <path d="M576 270q-9-24 5-32h12q14 8 5 32z" fill="#8f9f86" /><path d="M586 240c-4-34-22-44-28-62M588 240c2-30 14-40 22-56M587 214c-10-6-16-6-24-4" stroke="#6f7f5e" stroke-width="3" fill="none" stroke-linecap="round" />
    <g fill="#7b8b69"><ellipse cx="556" cy="174" rx="6" ry="11" transform="rotate(-24 556 174)" /><ellipse cx="612" cy="180" rx="6" ry="11" transform="rotate(28 612 180)" /><ellipse cx="560" cy="208" rx="5" ry="9" transform="rotate(-70 560 208)" /><ellipse cx="573" cy="194" rx="5" ry="9" transform="rotate(-38 573 194)" /></g>
    <path d="M676 336V120M652 337h48" stroke="var(--wood)" stroke-width="5" stroke-linecap="round" /><path d="M648 84h56l18 52h-92z" fill="var(--shade)" />
  </svg>
}
