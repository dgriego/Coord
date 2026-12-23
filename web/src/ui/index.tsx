// The kit. Every screen is made of these; add here before making a one-off.
import { signal } from "@preact/signals"
import { Check, X } from "lucide-preact"
import type { ComponentChildren, JSX, Ref, TargetedEvent, TargetedKeyboardEvent } from "preact"
import { createPortal } from "preact/compat"
import { useEffect, useId, useLayoutEffect, useRef, useState } from "preact/hooks"
import { fileUrl, Refused } from "../api/client.ts"
import type { Cents, Journey, Milli, Person, Ppm, Secs } from "../api/types.ts"
import { formatDuration, formatMoney, formatQuantity, formatRate, type Parsed, parseDuration, parseMoney, parseQuantity, parseRate } from "../money/index.ts"

export const cx = (...c: (string | false | null | undefined)[]): string => c.filter(Boolean).join(" ")

// ---------- Buttons ----------
type Look = "primary" | "accent" | "danger" | "ghost" | "plain"
type ButtonProps = Omit<JSX.IntrinsicElements["button"], "size" | "ref"> & { look?: Look; size?: "sm" | "lg"; icon?: boolean; ref?: Ref<HTMLButtonElement> }
/** Give an icon-only button an `aria-label`. */
export function Button({ look = "plain", size, icon, class: c, type = "button", ...rest }: ButtonProps) {
  return <button type={type} class={cx("btn", look !== "plain" && look, size, icon && "icon", c as string)} {...rest} />
}
/** Runs once however fast it's clicked, and shows a refusal as a toast. */
export function Action({ run, disabled, ...rest }: ButtonProps & { run: () => Promise<unknown> }) {
  const [busy, setBusy] = useState(false)
  return <Button {...rest} disabled={busy || disabled} onClick={async () => { setBusy(true); await attempt(run); setBusy(false) }} />
}
/** Does something that can be refused. Returns whether it worked. */
export async function attempt(run: () => Promise<unknown>): Promise<boolean> {
  try { await run(); return true } catch (e) {
    if (!(e instanceof Refused)) throw e
    toast(e.message, { bad: true })
    return false
  }
}

// ---------- Small things ----------
export const Pill = ({ tone, children }: { tone?: "ok" | "warn" | "bad" | "blue" | "accent" | "outline"; children: ComponentChildren }) => <span class={cx("pill", tone)}>{children}</span>
export const Dot = ({ color }: { color: string }) => <span class="dot" style={{ "--c": color }} />
export const Avatar = ({ person, large }: { person: Person | undefined; large?: boolean }) =>
  person ? <span class={cx("avatar", large && "lg")} style={{ "--c": person.color }} title={person.name}>{person.name.slice(0, 1).toUpperCase()}</span> : null
/** A photo when there is one, otherwise the material's color. */
export function Swatch({ color, image, src, weave, class: c }: { color: string; image?: string | null; src?: string; weave?: boolean; class?: string }) {
  const url = src ?? (image ? fileUrl(image) : null)
  return <div class={cx("swatch", weave && "weave", c)} style={{ "--c": color }}>{url && <img src={url} alt="" loading="lazy" />}</div>
}
export const Empty = ({ title, children }: { title: string; children?: ComponentChildren }) => <div class="empty"><h3>{title}</h3>{children}</div>
export const Ghost = ({ height = 120 }: { height?: number }) => <div class="skeleton" style={{ height }} aria-hidden />

export const STEPS: { id: Journey; label: string }[] = [
  { id: "specified", label: "Specified" }, { id: "proposed", label: "With the client" }, { id: "approved", label: "Approved" }, { id: "paid", label: "Ready to order" }, { id: "ordered", label: "Ordered" },
  { id: "acknowledged", label: "Confirmed" }, { id: "making", label: "In production" }, { id: "shipped", label: "On its way" }, { id: "received", label: "Received" }, { id: "installed", label: "Installed" },
]
export const stepLabel = (j: Journey): string => STEPS.find((s) => s.id === j)!.label
export function Track({ at, stuck }: { at: Journey; stuck?: boolean }) {
  const n = STEPS.findIndex((s) => s.id === at)
  return <div class="track" role="img" aria-label={stepLabel(at)}>{STEPS.map((s, i) => <i key={s.id} class={i < n || at === "installed" ? "on" : i === n ? (stuck ? "stuck" : "now") : ""} />)}</div>
}
export const COLORS = ["#7b8b69", "#9fb0c4", "#c2b7a4", "#a89a86", "#d8cbb3", "#6f6a66", "#b8955a", "#7a5a3f", "#8b5e3c", "#e3d5bd", "#a46a5a", "#ece7dc", "#5f8f8b", "#8a7fa8", "#3f4a3c", "#2f3437"]
export const ColorPicker = ({ value, onPick }: { value: string; onPick: (c: string) => void }) =>
  <div class="colors">{COLORS.map((c) => <button key={c} type="button" style={{ "--c": c }} aria-label={`Color ${c}`} aria-pressed={c === value} onClick={() => onPick(c)} />)}</div>

// ---------- Fields ----------
export function Field({ label, hint, wrong, children }: { label: string; hint?: ComponentChildren; wrong?: string | null | undefined; children: ComponentChildren }) {
  return <label class="field"><span>{label}</span>{children}{wrong ? <span class="wrong" role="alert">{wrong}</span> : hint ? <span class="hint">{hint}</span> : null}</label>
}
type InputType = "text" | "email" | "password" | "date" | "tel" | "url" | "search" | "number"
type InputProps = Pick<JSX.IntrinsicElements["input"], "placeholder" | "disabled" | "autofocus" | "autocomplete" | "inputMode" | "id" | "name" | "min" | "max" | "required" | "onBlur" | "onFocus" | "onKeyDown" | "aria-label" | "style" | "maxLength"> & { type?: InputType; class?: string; value: string; onValue: (v: string) => void; small?: boolean; bare?: boolean; ref?: Ref<HTMLInputElement> }
export const Input = ({ value, onValue, small, bare, class: c, type = "text", ...rest }: InputProps) =>
  <input class={cx("input", small && "sm", bare && "bare", c)} type={type as "text"} value={value} onInput={(e) => onValue(e.currentTarget.value)} {...rest} />

/** Saves when you leave it or press Enter. Escape puts it back. `wraps` lets one long value run onto a second line. */
export function EditText({ value, onSave, multiline, wraps, class: c, ...rest }: { value: string; onSave: (v: string) => void; multiline?: boolean; wraps?: boolean; placeholder?: string; class?: string; "aria-label": string; disabled?: boolean }) {
  const [text, setText] = useState(value)
  // Before anyone can type: a plain effect could wipe the first letters.
  useLayoutEffect(() => setText(value), [value])
  const latest = useRef(value)
  latest.current = value
  // An address already has several lines, and a single-line box would run them together.
  const lines = multiline || value.includes("\n")
  // What's in the box, which can be a keystroke ahead of `text`.
  const save = (e: TargetedEvent<HTMLInputElement | HTMLTextAreaElement>): void => {
    const typed = e.currentTarget.value.trim(), now = lines ? typed : typed.replace(/\s*\n\s*/g, " ")
    if (now !== value) onSave(now)
    else setText(value)
    // A name can't be emptied. Whoever refused it still has the old one, so show that again.
    if (!now) setTimeout(() => setText(latest.current))
  }
  const props = { value: text, onBlur: save, ...rest,
    onInput: (e: TargetedEvent<HTMLInputElement | HTMLTextAreaElement>) => setText(e.currentTarget.value),
    onKeyDown: (e: TargetedKeyboardEvent<HTMLInputElement | HTMLTextAreaElement>) => {
      if (e.key === "Enter" && !lines) { e.preventDefault(); e.currentTarget.blur() }
      if (e.key === "Escape" && e.currentTarget.value !== value) { e.stopPropagation(); e.preventDefault(); e.currentTarget.value = value; setText(value) }
    } }
  return lines || wraps ? <textarea rows={1} class={cx(multiline ? "textarea" : "input wraps", c)} {...props} /> : <input class={cx("input", c)} {...props} />
}

/** Text that means a number. Says what's wrong in words, and only passes on numbers that are right. */
function numberField<N extends number>(parse: (t: string) => Parsed<N>, format: (n: N) => string, mode: "decimal" | "text") {
  return function NumberField({ value, onValue, label, hint, small, optional, disabled, placeholder }: { value: N | null; onValue: (n: N | null) => void; label: string; hint?: ComponentChildren; small?: boolean; optional?: boolean; disabled?: boolean; placeholder?: string }) {
    const show = value === null ? "" : format(value)
    const [text, setText] = useState(show)
    const [wrong, setWrong] = useState<string | null>(null)
    useLayoutEffect(() => { setText(show); setWrong(null) }, [show])
    // Reads the box itself, which can be a keystroke ahead of `text`: a figure typed and entered fast still counts.
    const save = (e: TargetedEvent<HTMLInputElement>): void => {
      const typed = e.currentTarget.value
      if (typed.trim() === "" && optional) { setWrong(null); if (value !== null) onValue(null); return }
      const p = parse(typed)
      if (!p.ok) { setWrong(p.reason); return }
      setWrong(null)
      setText(format(p.value))
      if (p.value !== value) onValue(p.value)
    }
    return <Field label={label} hint={hint} wrong={wrong}>
      <input class={cx("input num", small && "sm")} inputMode={mode} value={text} disabled={disabled} placeholder={placeholder} onInput={(e) => setText(e.currentTarget.value)} onFocus={(e) => e.currentTarget.select()} onBlur={save} onKeyDown={(e) => { if (e.key === "Enter") save(e); if (e.key === "Escape" && e.currentTarget.value !== show) { e.stopPropagation(); e.preventDefault(); e.currentTarget.value = show; setText(show); setWrong(null) } }} />
    </Field>
  }
}
export const MoneyField = numberField<Cents>(parseMoney, formatMoney, "decimal")
export const RateField = numberField<Ppm>(parseRate, formatRate, "decimal")
export const QtyField = numberField<Milli>(parseQuantity, formatQuantity, "decimal")
export const TimeField = numberField<Secs>(parseDuration, formatDuration, "text")

export interface Option { value: string; label: string; group?: string }
export function Select({ value, options, onPick, small, ...rest }: { value: string; options: Option[]; onPick: (v: string) => void; small?: boolean; "aria-label"?: string; disabled?: boolean }) {
  const groups = [...new Set(options.map((o) => o.group ?? ""))]
  const list = (g: string) => options.filter((o) => (o.group ?? "") === g).map((o) => <option key={o.value} value={o.value}>{o.label}</option>)
  return <select class={cx("input", small && "sm")} value={value} onChange={(e) => onPick(e.currentTarget.value)} {...rest}>{groups.map((g) => (g ? <optgroup key={g} label={g}>{list(g)}</optgroup> : list(g)))}</select>
}
export const CheckMark = ({ on, onToggle, square, ...rest }: { on: boolean; onToggle: () => void; square?: boolean; "aria-label": string }) =>
  <button type="button" role="checkbox" aria-checked={on} class={cx("check", square && "square")} onClick={(e) => { e.stopPropagation(); onToggle() }} {...rest}><Check /></button>
export const Switch = ({ on, onToggle, ...rest }: { on: boolean; onToggle: () => void; "aria-label": string; disabled?: boolean }) =>
  <button type="button" role="switch" aria-checked={on} class="switch" onClick={onToggle} {...rest} />
export const Segmented = <T extends string>({ value, options, onPick, label }: { value: T; options: { value: T; label: ComponentChildren }[]; onPick: (v: T) => void; label: string }) =>
  <div class="segmented" role="group" aria-label={label}>{options.map((o) => <button key={o.value} type="button" aria-pressed={o.value === value} onClick={() => onPick(o.value)}>{o.label}</button>)}</div>

/** Drop a file, click to choose one, or take a photo on a phone. */
export function FileDrop({ accept = "image/*,application/pdf", onFile, children }: { accept?: string; onFile: (f: File) => Promise<unknown>; children: ComponentChildren }) {
  const [over, setOver] = useState(false)
  const take = (f: File | undefined): void => { if (f) void attempt(() => onFile(f)) }
  return <label class={cx("drop-zone", over && "over")} onDragOver={(e) => { e.preventDefault(); setOver(true) }} onDragLeave={() => setOver(false)} onDrop={(e) => { e.preventDefault(); setOver(false); take(e.dataTransfer?.files[0]) }}>
    <input type="file" class="sr" accept={accept} onChange={(e) => { take(e.currentTarget.files?.[0]); e.currentTarget.value = "" }} />{children}
  </label>
}

// ---------- Layers ----------
/** Open dialogs, the newest last. */
const front = signal<HTMLDialogElement[]>([])
function Layer({ kind, wide, onClose, children, label }: { kind: "dialog" | "sheet"; wide?: boolean; onClose: () => void; children: ComponentChildren; label: string }) {
  const ref = useRef<HTMLDialogElement>(null)
  useEffect(() => {
    const own = ref.current!
    front.value = [...front.value, own]
    return () => { front.value = front.value.filter((d) => d !== own) }
  }, [])
  useEffect(() => {
    ref.current?.showModal()
    // The panel takes the focus, not its close button, unless a field asked for it.
    if (!ref.current?.querySelector("[autofocus]")) ref.current?.focus()
    return () => ref.current?.close()
  }, [])
  return <dialog ref={ref} tabIndex={-1} class={cx(kind, wide && "wide")} aria-label={label} onCancel={(e) => { if (e.target === ref.current) { e.preventDefault(); onClose() } }} onMouseDown={(e) => { if (ref.current && e.target === ref.current && outside(e, ref.current)) onClose() }}>
    <Button look="ghost" size="sm" icon class="close" aria-label="Close" onClick={onClose}><X /></Button>{children}
  </dialog>
}
const outside = (e: MouseEvent, el: Element): boolean => { const r = el.getBoundingClientRect(); return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom }
export function Dialog({ title, wide, onClose, children }: { title: string; wide?: boolean; onClose: () => void; children: ComponentChildren }) {
  return <Layer kind="dialog" wide={wide ?? false} onClose={onClose} label={title}><h2>{title}</h2>{children}</Layer>
}
/** Slides in from the right; from the bottom on a phone. Use `.sheet-head`, `.sheet-body`, `.sheet-foot` inside. */
export const Sheet = ({ label, onClose, children }: { label: string; onClose: () => void; children: ComponentChildren }) => <Layer kind="sheet" onClose={onClose} label={label}>{children}</Layer>

export interface MenuItem { label: string; icon?: ComponentChildren; danger?: boolean; run: () => void }
/** Puts a popover just under its button, kept on screen. */
function place(btn: HTMLElement, pop: HTMLElement): void {
  const r = btn.getBoundingClientRect(), below = r.bottom + 6, tall = pop.offsetHeight
  pop.style.top = `${Math.max(8, below + tall > innerHeight - 8 && r.top - tall - 6 > 8 ? r.top - tall - 6 : Math.min(below, innerHeight - tall - 8))}px`
  pop.style.left = `${Math.max(8, Math.min(r.right - pop.offsetWidth, innerWidth - pop.offsetWidth - 8))}px`
}
/** A small panel under a button, for one or two fields. `Menu` is for a list of actions. */
export function Popover({ trigger, label, class: c = "btn", panel = "popover", id, children }: { trigger: ComponentChildren; label: string; class?: string; panel?: string; id?: string; children: (close: () => void) => ComponentChildren }) {
  const own = useId(), name = id ?? own, ref = useRef<HTMLDivElement>(null), btn = useRef<HTMLButtonElement>(null)
  const [open, setOpen] = useState(false)
  useLayoutEffect(() => {
    if (!open) return
    // It has a size only once the browser has shown it, which is just before the next frame.
    const frame = requestAnimationFrame(() => {
      place(btn.current!, ref.current!)
      ref.current!.querySelector<HTMLElement>("input, textarea, select, button")?.focus()
    })
    return () => cancelAnimationFrame(frame)
  }, [open])
  return <>
    <button ref={btn} type="button" class={c} aria-label={label} popovertarget={name}>{trigger}</button>
    <div ref={ref} id={name} popover="auto" class={panel} role="group" aria-label={label} onBeforeToggle={(e) => setOpen(e.newState === "open")}>{open && children(() => ref.current?.hidePopover())}</div>
  </>
}
export function Menu({ trigger, items, label }: { trigger: ComponentChildren; items: (MenuItem | null)[]; label: string }) {
  const id = useId(), ref = useRef<HTMLDivElement>(null), btn = useRef<HTMLButtonElement>(null)
  return <>
    <Button ref={btn} look="ghost" size="sm" icon aria-label={label} popovertarget={id} onClick={(e) => e.stopPropagation()}>{trigger}</Button>
    <div ref={ref} id={id} popover="auto" class="menu" role="menu" onToggle={(e) => { if (e.newState === "open") { place(btn.current!, ref.current!); ref.current?.querySelector("button")?.focus() } }}>
      {items.map((it, i) => it ? <button key={it.label} type="button" role="menuitem" class={cx(it.danger && "danger")} onClick={(e) => { e.stopPropagation(); ref.current?.hidePopover(); it.run() }}>{it.icon}{it.label}</button> : <hr key={i} />)}
    </div>
  </>
}

// ---------- Saying what happened ----------
interface Toast { id: number; text: string; bad: boolean; undo: (() => void) | undefined }
const toasts = signal<Toast[]>([])
let next = 0
/** Prefer `undo` over asking first. A run of the same words shows as one line, and undoing the last brings back the one before. */
export function toast(text: string, { bad = false, undo }: { bad?: boolean; undo?: () => void } = {}): void {
  const id = next++
  toasts.value = [...toasts.value.slice(-2), { id, text, bad, undo }]
  setTimeout(() => hide(id), undo ? 8000 : 4500)
}
const hide = (id: number): void => { toasts.value = toasts.value.filter((t) => t.id !== id) }
interface Question { title: string; detail: string; yes: string; answer: (ok: boolean) => void }
const question = signal<Question | null>(null)
/** Only for what can't be undone. */
export const confirm = (title: string, detail: string, yes: string): Promise<boolean> =>
  new Promise((done) => { question.value = { title, detail, yes, answer: (ok) => { question.value = null; done(ok) } } })

/** Goes once, at the root. */
export function Layers() {
  const q = question.value, ref = useRef<HTMLDivElement>(null)
  const shown = toasts.value.filter((t, i, all) => !all.slice(i + 1).some((later) => later.text === t.text))
  // A popover sits above open dialogs. Showing it again lifts it over the newest one.
  // One in a dialog that just closed is about to be shown again in the page.
  useEffect(() => {
    const el = ref.current
    if (!el?.isConnected) return
    el.hidePopover()
    if (toasts.value.length) el.showPopover()
  }, [toasts.value, front.value])
  return <>
    {q && <Dialog title={q.title} onClose={() => q.answer(false)}><p class="muted" style={{ marginTop: 6 }}>{q.detail}</p>
      <div class="dialog-foot"><Button onClick={() => q.answer(false)}>Never mind</Button><Button look="danger" onClick={() => q.answer(true)}>{q.yes}</Button></div></Dialog>}
    {/* Nothing behind an open dialog can be clicked, so Undo has to be inside it. */}
    {createPortal(<div ref={ref} class="toasts" popover="manual" role="status">{shown.map((t) => <div key={t.id} class={cx("toast", t.bad && "bad")}><span class="t-icon">{t.bad ? <X /> : <Check />}</span>{t.text}{t.undo && <button type="button" onClick={() => { t.undo!(); hide(t.id) }}>Undo</button>}</div>)}</div>, front.value.at(-1) ?? document.body)}
  </>
}

// ---------- Words ----------
export const money = formatMoney
const asDate = (d: string): Date => new Date(`${d}T12:00:00`)
const HALF_YEAR = 182 * 86_400_000
/** "Dec 21". The year only shows when the day is far enough away to be mistaken. */
export const niceDay = (d: string): string => asDate(d).toLocaleDateString("en-US", { month: "short", day: "numeric", ...(Math.abs(asDate(d).getTime() - Date.now()) < HALF_YEAR ? {} : { year: "numeric" }) })
export const dayOf = (at: number): string => { const d = new Date(at * 1000); return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}` }
/** "Today", "Tomorrow", "3 days ago", then a date. */
export function relativeDay(d: string, today: string): string {
  const n = Math.round((asDate(d).getTime() - asDate(today).getTime()) / 86_400_000)
  if (n === 0) return "Today"
  if (n === 1) return "Tomorrow"
  if (n === -1) return "Yesterday"
  if (n < 0 && n > -7) return `${-n} days ago`
  return niceDay(d)
}
export function ago(at: number): string {
  const s = Date.now() / 1000 - at
  if (s < 60) return "just now"
  if (s < 3600) return `${Math.floor(s / 60)}m ago`
  if (s < 86_400) return `${Math.floor(s / 3600)}h ago`
  return niceDay(dayOf(at))
}
export const plural = (n: number, one: string, many = `${one}s`): string => `${n} ${n === 1 ? one : many}`
export async function copy(text: string, said = "Link copied"): Promise<void> {
  await navigator.clipboard.writeText(text)
  toast(said)
}
