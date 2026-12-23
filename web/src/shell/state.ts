// What the shell has open, and the running timer.
import { signal } from "@preact/signals"
import { useEffect, useState } from "preact/hooks"
import { api } from "../api/client.ts"
import { refresh } from "../api/data.ts"
import type { Secs, TimeEntry, Timer } from "../api/types.ts"
import { loadMe, me } from "../me.ts"
import { formatDuration, seconds } from "../money/index.ts"
import { attempt, toast } from "../ui/index.tsx"

export const jumpOpen = signal(false)
export const projectsOpen = signal(false)
export const theme = signal(document.documentElement.dataset.theme ?? "light")
export function setTheme(to: "light" | "dark"): void {
  theme.value = document.documentElement.dataset.theme = to
  localStorage.setItem("theme", to)
}

const nowSecs = (): number => Math.floor(Date.now() / 1000)
export const elapsed = (t: Timer): Secs => seconds(Math.max(0, nowSecs() - t.started))
/** Always shows seconds, so a running clock never changes width. */
export const clock = (s: Secs): string => (s % 60 === 0 ? `${formatDuration(s)}:00` : formatDuration(s))
/** Whole minutes, the way people say it. */
export const minutes = (s: Secs): string => (s < 60 ? "under a minute" : formatDuration(seconds(s - (s % 60))))
/** Redraws every second while `on`. */
export function useTick(on: boolean): void {
  const [, tick] = useState(0)
  useEffect(() => {
    if (!on) return
    const id = setInterval(() => tick((n) => n + 1), 1000)
    return () => clearInterval(id)
  }, [on])
}

function show(timer: Timer | null): void { if (me.value) me.value = { ...me.value, timer } }

/** Only a project's own pages call this. A timer that was running is saved by the server. */
export async function startTimer(project_id: string, task: string): Promise<void> {
  show({ project_id, task, started: nowSecs() })
  await attempt(() => api.post<Timer>("/timer", { project_id, task }))
  await Promise.all([loadMe(), refresh()])
}
/** Time that was just saved with nothing said about it, for `WorkedOn` to ask. */
export const finished = signal<TimeEntry | null>(null)

/** Saves what the timer measured, then asks what it was if nobody has said. The server drops anything under a minute. */
export async function stopTimer(task: string, discard = false): Promise<TimeEntry | null> {
  const timer = me.value?.timer, short = timer ? elapsed(timer) < 60 : false
  show(null)
  let entry: TimeEntry | null = null
  const ok = await attempt(async () => { entry = await api.post<TimeEntry | null>("/timer/stop", { task, discard }) })
  await Promise.all([loadMe(), refresh()])
  const saved = entry as TimeEntry | null
  if (saved && !saved.task) finished.value = saved
  else if (ok) toast(saved ? `Saved ${minutes(saved.time)}` : discard ? "Timer thrown away" : short ? "Under a minute, so nothing was saved" : "The timer was already stopped")
  return saved
}
