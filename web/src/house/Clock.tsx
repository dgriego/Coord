// The cuckoo clock in the yard. It tells the real time, and the bird comes out while you're being timed here.
import { Play } from "lucide-preact"
import { useState } from "preact/hooks"
import type { Project, Secs, TimeSummary } from "../api/types.ts"
import { me } from "../me.ts"
import { Link } from "../router.tsx"
import { hours, prepaidWords } from "../screens/project/words.ts"
import { clock, elapsed, startTimer, stopTimer, useTick } from "../shell/state.ts"
import { Action, Button, cx, Field, Input, Popover } from "../ui/index.tsx"

/** Whole hours on the sign. The exact time is one tap away. */
const total = (s: Secs): string => (s > 0 && s < 3600 ? `${Math.floor(s / 60)} min` : `${Math.floor(s / 3600)} h`)

interface Props { project: Project; time: TimeSummary }
export function Clock({ project: p, time }: Props) {
  useTick(true)
  const timer = me.value?.timer, here = timer?.project_id === p.id ? timer : null
  return <Popover class={cx("yard-clock", here && "running")} panel="popover clock-panel" label={here ? "The timer is running here. Stop it, or see the hours" : `${hours(time.total)} hours so far. Start the timer, or see the hours`}
    trigger={<Cuckoo color={p.color} sign={here ? clock(elapsed(here)) : total(time.total)} />}>
    {(close) => <Panel key={here ? "on" : "off"} project={p} time={time} close={close} />}
  </Popover>
}

function Panel({ project: p, time: t, close }: Props & { close: () => void }) {
  const timer = me.value?.timer, here = timer?.project_id === p.id ? timer : null
  const [task, setTask] = useState(here?.task ?? ""), prepaid = prepaidWords(t), over = t.budget !== null && t.total > t.budget
  const submit = (e: Event): void => { e.preventDefault(); close(); void (here ? stopTimer(task.trim()) : startTimer(p.id, task.trim())) }
  return <form class="stack gap-12" onSubmit={submit}>
    {here && <p class="clock-time num" role="timer">{clock(elapsed(here))}</p>}
    <Field label="What are you working on?"><Input value={task} onValue={setTask} placeholder="Drapery drawings" maxLength={200} /></Field>
    <Button look="primary" type="submit">{here ? "Stop and save" : <><Play />Start the timer</>}</Button>
    {timer && !here && <p class="small muted">Another house's timer is running. Starting this one saves it first.</p>}
    <div class="clock-hours">
      {t.budget ? <><div class="bar"><i style={{ width: `${Math.min(100, (t.total / t.budget) * 100)}%`, "--c": over ? "var(--warn)" : "var(--ink)" }} /></div><p class="num"><b>{hours(t.total)}</b> of {hours(t.budget)} hours{over && ", past the budget"}</p></> : <p class="num"><b>{hours(t.total)}</b> hours so far</p>}
      {prepaid && <p class="small muted">{prepaid}</p>}
    </div>
    <div class="row spread small"><Link to={`/p/${p.id}/time`} class="pdf-link">All hours</Link>{here && <Action look="ghost" size="sm" run={async () => { close(); await stopTimer(task, true) }}>Throw away</Action>}</div>
  </form>
}

function Cuckoo({ color, sign }: { color: string; sign: string }) {
  const now = new Date(), m = now.getMinutes() + now.getSeconds() / 60, h = (now.getHours() % 12) + m / 60
  const hand = (turn: number, long: number, c: string) => <path class={c} d={`M42 62V${62 - long}`} transform={`rotate(${turn} 42 62)`} />
  return <svg viewBox="0 0 84 156" style={{ "--house": color }} aria-hidden>
    <path class="c-post" d="M42 90V154" /><path class="c-grass" d="M27 156q1 -9 -3 -13q8 2 9 13zM50 156q0 -12 6 -17q-1 10 2 17z" />
    <path class="c-box" d="M17 40L42 14L67 40V92H17Z" /><path class="c-roof" d="M9 44L42 9L75 44" />
    <circle class="c-hole" cx="42" cy="31" r="6" />
    <g class="c-bird"><path d="M36 32q-1 -9 7 -9q6 0 7 6l5 2l-5 2q-1 6 -7 6q-6 0 -7 -7Z" /><circle cx="46" cy="28.5" r="1.3" /></g>
    <circle class="c-dial" cx="42" cy="62" r="20" />
    {[0, 90, 180, 270].map((a) => <path key={a} class="c-mark" d="M42 45.5V49" transform={`rotate(${a} 42 62)`} />)}
    {hand(h * 30, 9.5, "c-hour")}{hand(m * 6, 14, "c-minute")}{hand(now.getSeconds() * 6, 15, "c-second")}<circle class="c-pin" cx="42" cy="62" r="2.2" />
    <rect class="c-sign" x="8" y="102" width="68" height="23" rx="6" /><text class="num" x="42" y="118.2" text-anchor="middle">{sign}</text>
  </svg>
}
