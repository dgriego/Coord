// Every page is the same two things: a little picture under the sky, and the work on the ground below it.
import type { ComponentChildren } from "preact"
import { go } from "../router.tsx"
import { Corner } from "./Corner.tsx"
import { hourNow } from "./sky.ts"
import { Say } from "./Say.tsx"
import type { Hub } from "../api/types.ts"

export interface Step { to: string; label: string }
interface WorldProps { steps: Step[]; title: ComponentChildren; clock?: ComponentChildren; sub?: ComponentChildren; /** What you can do about the thing in the title. */ tools?: ComponentChildren; picture: ComponentChildren; children: ComponentChildren; say?: { hub?: Hub | undefined } | null; /** The picture stands next to the title instead of under it. */ beside?: boolean }
export function World({ steps, title, clock, sub, tools, picture, children, say = {}, beside }: WorldProps) {
  const out = steps.at(-1)
  return <div class={`world ${hourNow()}`}>
    <div class={beside ? "band beside" : "band"}>
      <header class="title">
        {out && <nav class="steps" aria-label="Step back">{steps.map((s) => <a key={s.to} href={s.to} onClick={(e) => { if (e.metaKey || e.ctrlKey) return; e.preventDefault(); go(s.to) }}>{s === out && <span aria-hidden>←</span>}{s.label}</a>)}</nav>}
        <div class="name"><h1>{title}</h1>{clock}</div>{sub && <p class="sub">{sub}</p>}{tools}
      </header>
      <div class="picture">{picture}</div>
      <Corner />
    </div>
    <main id="content" class="ground">
      {say && <Say {...say} />}
      <div class="ground-in">{children}</div>
    </main>
  </div>
}
