// Every page is the same two things: the picture above the ground, and the words below it.
import type { ComponentChildren } from "preact"
import { go } from "../router.tsx"
import { hourNow } from "./sky.ts"
import { Say } from "./Say.tsx"
import type { Hub, Id } from "../api/types.ts"

export interface Step { to: string; label: string }
interface WorldProps { steps: Step[]; title: ComponentChildren; sub?: ComponentChildren; picture: ComponentChildren; children: ComponentChildren; say?: { hub?: Hub | undefined; room?: Id | undefined } | null; deep?: boolean }
export function World({ steps, title, sub, picture, children, say = {}, deep }: WorldProps) {
  const out = steps.at(-1)
  return <div class={`world ${hourNow()}${deep ? " deep" : ""}`}>
    <header class="title">
      {out && <nav class="steps" aria-label="Step back">{steps.map((s) => <a key={s.to} href={s.to} onClick={(e) => { if (e.metaKey || e.ctrlKey) return; e.preventDefault(); go(s.to, false, s.to !== "/") }}>{s === out && <span aria-hidden>←</span>}{s.label}</a>)}</nav>}
      <h1>{title}</h1>{sub && <p class="sub">{sub}</p>}
    </header>
    <main id="content" class="picture">{picture}</main>
    <section class="ground" aria-label="What you can do here">
      {say && <Say {...say} />}
      <div class="ground-in">{children}</div>
    </section>
  </div>
}
