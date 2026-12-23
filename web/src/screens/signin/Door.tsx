// The way in: signing in, opening a studio, joining one.
import type { ComponentChildren, TargetedEvent } from "preact"
import { lazy, Suspense } from "preact/compat"
import { useState } from "preact/hooks"
import { Refused } from "../../api/client.ts"
import { Button, Field, Input } from "../../ui/index.tsx"
import "../../outside/fonts.css"
import "../../styles/signin.css"

const desk = import.meta.env.VITE_LOOK === "desk"
const Neighborhood = lazy(() => import("../../house/DoorNeighborhood.tsx"))

export function Door({ title, lead, studio = "", children }: { title: string; lead: string; studio?: string; children: ComponentChildren }) {
  return <main class="door">
    <div class="door-form"><span class="door-mark" aria-hidden /><h1>{title}</h1><p class="door-lead">{lead}</p>{children}</div>
    {!desk ? <Suspense fallback={<div />}><Neighborhood studio={studio} /></Suspense> : <div class="door-board" aria-hidden><i class="linen" /><i class="oak" /><i class="clay" /><i class="stone" /><i class="brass" /><i class="mist" /></div>}
  </main>
}

export function useEntry<T extends Record<string, string>>(start: T) {
  const [values, setValues] = useState(start)
  const [wrong, setWrong] = useState<{ field: string | null; message: string } | null>(null)
  const [busy, setBusy] = useState(false)
  const submit = (run: () => Promise<void>) => async (e: TargetedEvent<HTMLFormElement>): Promise<void> => {
    e.preventDefault()
    const form = e.currentTarget
    setBusy(true)
    setWrong(null)
    try { await run() } catch (err) {
      if (!(err instanceof Refused)) throw err
      setWrong({ field: err.field && err.field in values ? err.field : null, message: err.message })
      if (err.field) form.querySelector<HTMLInputElement>(`[name="${err.field}"]`)?.focus()
    } finally { setBusy(false) }
  }
  return { values, wrong, busy, submit, set: (k: string, v: string): void => { setValues({ ...values, [k]: v }); if (wrong?.field === k) setWrong(null) } }
}
type Entering = ReturnType<typeof useEntry<Record<string, string>>>

type EntryProps = { f: Entering; name: string; label: string; hint?: string; type?: "text" | "email" | "password"; autocomplete: "name" | "email" | "username" | "organization" | "new-password" | "current-password"; autofocus?: boolean }
export const Entry = ({ f, name, label, hint, ...rest }: EntryProps) =>
  <Field label={label} hint={hint} wrong={f.wrong?.field === name ? f.wrong.message : null}><Input name={name} required value={f.values[name] ?? ""} onValue={(v) => f.set(name, v)} {...rest} /></Field>

export const Send = ({ f, children }: { f: Entering; children: ComponentChildren }) =>
  <>{f.wrong && f.wrong.field === null && <p class="door-wrong" role="alert">{f.wrong.message}</p>}<Button type="submit" look="primary" size="lg" disabled={f.busy}>{children}</Button></>
