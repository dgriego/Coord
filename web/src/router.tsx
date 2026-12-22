import { computed, signal } from "@preact/signals"
import type { ComponentChildren, CSSProperties } from "preact"

export const path = signal(location.pathname + location.search)
/** How many steps back stay inside Coord. */
const depth = signal(Number(history.state?.depth ?? 0))
export const canGoBack = computed(() => depth.value > 0)

addEventListener("popstate", () => {
  depth.value = Number(history.state?.depth ?? 0)
  path.value = location.pathname + location.search
})

/** `still` when the page moves by itself, like the camera walking into a room. */
export function go(to: string, replace = false, still = false): void {
  if (to === path.value) return
  if (!replace) depth.value++
  history[replace ? "replaceState" : "pushState"]({ depth: depth.value }, "", to)
  const move = (): void => { path.value = to }
  if (!still && document.startViewTransition && !matchMedia("(prefers-reduced-motion: reduce)").matches) void document.startViewTransition(move).ready.catch(() => {}) // Turning the phone skips the fade.
  else move()
}
/** The arrow at the top of every page. */
export function back(): void {
  if (canGoBack.value) history.back()
  else go("/")
}

/** `match("/p/:id/:tab?", "/p/abc")` gives `{ id: "abc" }`, or null. */
export function match(pattern: string, at = path.value): Record<string, string> | null {
  const want = pattern.split("/"), have = at.split("?")[0]!.replace(/\/$/, "").split("/")
  if (have.length > want.length) return null
  const out: Record<string, string> = {}
  for (const [i, w] of want.entries()) {
    const h = have[i]
    if (w.startsWith(":")) {
      if (h) out[w.replace(/[:?]/g, "")] = decodeURIComponent(h)
      else if (!w.endsWith("?")) return null
    } else if (w !== (h ?? "")) return null
  }
  return out
}
export const query = computed(() => new URLSearchParams(path.value.split("?")[1] ?? ""))

type LinkProps = { to: string; children?: ComponentChildren; class?: string; title?: string; style?: CSSProperties; "aria-label"?: string; onMouseEnter?: () => void }
export function Link({ to, ...rest }: LinkProps) {
  const here = path.value.split("?")[0] === to
  return <a href={to} {...(here ? { "aria-current": "page" as const } : {})} {...rest} onClick={(e) => {
    if (e.metaKey || e.ctrlKey || e.shiftKey || e.button !== 0) return
    e.preventDefault()
    go(to)
  }} />
}

/** Where an activity, search result or card leads. `item:abc` opens the item over its project. */
export function goTo(target: string): void {
  const [kind, id] = target.split(":") as [string, string]
  const to: Record<string, string> = { project: `/p/${id}`, item: `/item/${id}`, po: `/po/${id}`, proposal: `/proposal/${id}`, schedule: `/schedule/${id}`, invoice: `/invoice/${id}`, vendor: `/settings/vendors?open=${id}` }
  go(to[kind] ?? "/")
}
