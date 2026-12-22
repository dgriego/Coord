// What's on screen is always the last thing the server said. A screen shows what it had
// immediately, then refreshes quietly, so moving around never waits.
import { type Signal, signal } from "@preact/signals"
import { useEffect } from "preact/hooks"
import { api } from "./client.ts"

interface Entry { data: Signal<unknown>; error: Signal<Error | null>; at: number; loading: Promise<void> | null; watchers: number }
const cache = new Map<string, Entry>()

function entry(path: string): Entry {
  let e = cache.get(path)
  if (!e) cache.set(path, (e = { data: signal(undefined), error: signal(null), at: 0, loading: null, watchers: 0 }))
  return e
}

function load(path: string, again = false): Promise<void> {
  const e = entry(path)
  if (e.loading && !again) return e.loading
  const mine: Promise<void> = api.get(path)
    // An answer to an older question can arrive late. The newest one wins.
    .then((d) => { if (e.loading === mine) { e.data.value = d; e.error.value = null; e.at = Date.now() } })
    .catch((err: Error) => { if (e.loading === mine) e.error.value = err })
    .finally(() => { if (e.loading === mine) e.loading = null })
  e.loading = mine
  return mine
}

/** The reply to `GET path`, or undefined until the first one arrives. Pass null to wait. */
export function useData<T>(path: string | null): { data: T | undefined; error: Error | null } {
  useEffect(() => {
    if (path === null) return
    const e = entry(path)
    e.watchers++
    if (Date.now() - e.at > 1000) void load(path)
    return () => { e.watchers-- }
  }, [path])
  if (path === null) return { data: undefined, error: null }
  const e = entry(path)
  return { data: e.data.value as T | undefined, error: e.error.value }
}

/** Starts loading before the click lands. Call on hover or focus. */
export function warm(path: string): void {
  if (Date.now() - entry(path).at > 10_000) void load(path)
}

/** Shows a change at once. Follow with `refresh`, which also puts things right if saving failed. */
export function patchData<T>(path: string, change: (d: T) => T): void {
  const e = cache.get(path)
  if (e?.data.value !== undefined) e.data.value = change(e.data.value as T)
}

/** Reloads everything on screen, and forgets the rest. Simple, and a request takes about a millisecond. */
export async function refresh(): Promise<void> {
  const now: Promise<void>[] = []
  for (const [path, e] of cache) {
    e.at = 0
    if (e.watchers > 0) now.push(load(path, true))
  }
  await Promise.all(now)
}

export function forgetEverything(): void { cache.clear() }

// Coming back to the tab shows what changed while you were away.
addEventListener("focus", () => void refresh())
