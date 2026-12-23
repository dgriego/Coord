// The timer beside a house's name: a small digital clock, and one button that starts and stops it.
import { Play } from "lucide-preact"
import { useState } from "preact/hooks"
import type { Project, Secs, TimeSummary } from "../api/types.ts"
import { me } from "../me.ts"
import { Link } from "../router.tsx"
import { hours, prepaidWords } from "../screens/project/words.ts"
import { elapsed, startTimer, stopTimer, useTick } from "../shell/state.ts"
import { Action, cx, Field, Input, Popover } from "../ui/index.tsx"

const two = (n: number): string => String(Math.floor(n)).padStart(2, "0")

export function Clock({ project: p, time }: { project: Project; time: TimeSummary }) {
  const timer = me.value?.timer, here = timer?.project_id === p.id ? timer : null
  // A note is never asked for. One typed while the timer runs is kept when it stops.
  const [note, setNote] = useState(here?.task ?? "")
  useTick(here !== null)
  // A double click waits its turn, so a stop never reaches the server before its start.
  const [busy, setBusy] = useState(false)
  const flip = async (): Promise<void> => {
    setBusy(true)
    if (here) await stopTimer(note.trim())
    else { setNote(""); await startTimer(p.id, "") }
    setBusy(false)
  }
  return <div class={cx("clock", here && "running")} role="group" aria-label={`Timer for ${p.name}`}>
    <Popover class="clock-face" panel="popover clock-panel" label={`${hours(time.total)} hours so far. See more`} trigger={<Digits secs={here ? elapsed(here) : null} />}>{(close) => <div class="stack gap-12">
      {here && <Field label="Add a note, if you like"><Input value={note} onValue={setNote} placeholder="Drapery drawings" maxLength={200} /></Field>}
      <Used time={time} />
      <div class="row spread small"><Link to={`/p/${p.id}/time`} class="pdf-link">All hours</Link>{here && <Action look="ghost" size="sm" run={async () => { close(); await stopTimer("", true) }}>Throw away</Action>}</div>
    </div>}</Popover>
    <button type="button" class="clock-go" aria-label={here ? "Stop the timer" : "Start the timer"} disabled={busy} onClick={() => void flip()}>{here ? <i /> : <Play />}</button>
  </div>
}

/** 00:12:45, with the zeros in front kept quiet. */
function Digits({ secs }: { secs: Secs | null }) {
  const s = secs ?? 0, all = `${two(s / 3600)}:${two((s % 3600) / 60)}:${two(s % 60)}`
  const lit = secs === null ? all.length : Math.min(all.search(/[1-9]/) >>> 0, all.length - 1)
  return <span class="num" role="timer"><span class="quiet">{all.slice(0, lit)}</span>{all.slice(lit)}</span>
}

function Used({ time: t }: { time: TimeSummary }) {
  const prepaid = prepaidWords(t), over = t.budget !== null && t.total > t.budget
  return <div class="clock-used">
    {t.budget ? <><div class="bar"><i style={{ width: `${Math.min(100, (t.total / t.budget) * 100)}%`, "--c": over ? "var(--warn)" : "var(--ink)" }} /></div><p class="num"><b>{hours(t.total)}</b> of {hours(t.budget)} hours{over && ", past the budget"}</p></> : <p class="num"><b>{hours(t.total)}</b> hours so far</p>}
    {prepaid && <p class="small muted">{prepaid}</p>}
  </div>
}
