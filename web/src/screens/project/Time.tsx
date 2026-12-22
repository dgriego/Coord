import "../../styles/time.css"
import { Ellipsis, Lock, Play, Trash2 } from "lucide-preact"
import { useState } from "preact/hooks"
import { useData } from "../../api/data.ts"
import type { Hub, Secs, TimeEntry, TimeSummary } from "../../api/types.ts"
import { me, personById, signedIn } from "../../me.ts"
import { formatDuration, parseDuration, seconds } from "../../money/index.ts"
import { clock, elapsed, minutes, startTimer, stopTimer, useTick } from "../../shell/state.ts"
import { Avatar, Button, cx, EditText, Field, Ghost, Popover, relativeDay, Switch, TimeField, toast } from "../../ui/index.tsx"
import { addTime, editTime, type ProjectTime, removeTime, timePath } from "./time.ts"
import { hours, prepaidWords } from "./words.ts"

export default function Time({ hub }: { hub: Hub }) {
  const id = hub.project.id, { data } = useData<ProjectTime>(timePath(id))
  const { today } = signedIn.value, days = [...Map.groupBy(data?.entries ?? [], (e) => e.day)]
  return <div class="time">
    <Stopwatch key={me.value?.timer?.project_id} project={id} />
    <Manual project={id} />
    {data && <Budget summary={data.summary} free={seconds(data.entries.filter((e) => !e.billable).reduce((sum, e) => sum + e.time, 0))} />}
    {!data && <Ghost height={200} />}
    {data && days.length === 0 && <p class="muted time-empty">No time here yet. Start the clock when you sit down, or write it in afterwards.</p>}
    {days.map(([day, entries]) => <section key={day} class="time-day"><h3>{relativeDay(day, today)}</h3>{entries.map((e) => <Entry key={e.id} entry={e} />)}</section>)}
  </div>
}

function Stopwatch({ project }: { project: string }) {
  const timer = me.value?.timer, here = timer?.project_id === project
  const [task, setTask] = useState(here ? timer.task : "")
  useTick(here)
  const submit = (e: Event): void => { e.preventDefault(); void (here ? stopTimer(task.trim()) : startTimer(project, task.trim())) }
  return <form class={cx("stopwatch", here && "running")} onSubmit={submit}>
    <span class="stopwatch-face num" role="timer">{here ? clock(elapsed(timer)) : "0:00:00"}</span>
    <input value={task} onInput={(e) => setTask(e.currentTarget.value)} placeholder="What are you working on?" aria-label="What are you working on?" maxLength={200} />
    <Button look={here ? "plain" : "primary"} size="lg" type="submit">{here ? <><i class="stop-mark" />Stop and save</> : <><Play />Start</>}</Button>
    {timer && !here && <p class="small muted">Another timer is running. Starting this one saves it first.</p>}
  </form>
}

/** "Site visit, 1:30, today", in one line. */
function Manual({ project }: { project: string }) {
  const { today } = signedIn.value
  const [task, setTask] = useState(""), [time, setTime] = useState(""), [day, setDay] = useState(today), [wrong, setWrong] = useState<string | null>(null)
  const add = (e: Event): void => {
    e.preventDefault()
    const read = parseDuration(time)
    if (!read.ok) { setWrong(read.reason); return }
    if (read.value === 0) { setWrong("Add some time first."); return }
    void addTime(project, { task: task.trim(), time: read.value, day, billable: true })
    setTask(""); setTime(""); setWrong(null)
  }
  return <form class="manual" onSubmit={add} aria-label="Write in some time">
    <input value={task} onInput={(e) => setTask(e.currentTarget.value)} placeholder="Or write it in: site visit" aria-label="What you did" maxLength={200} />
    <input class="num manual-time" value={time} onInput={(e) => { setTime(e.currentTarget.value); setWrong(null) }} placeholder="1:30" aria-label="How long" aria-invalid={wrong !== null} />
    <input type="date" value={day} max={today} onInput={(e) => setDay(e.currentTarget.value || today)} aria-label="Which day" />
    <Button type="submit" size="sm" disabled={!time.trim()}>Add</Button>
    {wrong && <p class="small late" role="alert">{wrong}</p>}
  </form>
}

function Budget({ summary: s, free }: { summary: TimeSummary; free: Secs }) {
  const prepaid = prepaidWords(s), { budget, total } = s, over = budget !== null && total > budget, unbilled = free > 0 ? `, ${hours(free)} not billed` : ""
  if (budget === null && !prepaid) return total > 0 ? <p class="time-budget muted num">{formatDuration(total)} so far{unbilled}</p> : null
  return <div class="time-budget">
    {budget !== null && budget > 0 && <><div class="bar"><i style={{ width: `${Math.min(100, (total / budget) * 100)}%`, "--c": over ? "var(--warn)" : "var(--ink)" }} /></div>
      <p class={cx("num", over && "soon")}><b>{hours(total)}</b> of {hours(budget)} hours{over ? ", past the budget" : ""}{unbilled}</p></>}
    {prepaid && <p class="muted num">{prepaid}</p>}
  </div>
}

function Entry({ entry: e }: { entry: TimeEntry }) {
  const { person } = signedIn.value, mine = e.person === person.id || person.owner, open = mine && !e.invoice_id
  return <div class="entry">
    <Avatar person={personById(e.person)} />
    <EditText class="entry-task" value={e.task} aria-label="What you did" placeholder="Something" disabled={!open} onSave={(task) => void editTime(e, { task })} />
    {!e.billable && <span class="small faint">Not billed</span>}
    <span class="num entry-time" title={e.billed === e.time ? "" : `Billed as ${minutes(e.billed)}`}>{minutes(e.time)}</span>
    {open ? <Popover class="task-more" label="Change this entry" trigger={<Ellipsis />}>{(close) => <div class="stack gap-12">
      <TimeField label="How long" value={e.time} onValue={(time) => { if (time) void editTime(e, { time }) }} />
      <Field label="Day"><input type="date" class="input" value={e.day} onChange={(ev) => { if (ev.currentTarget.value) void editTime(e, { day: ev.currentTarget.value }) }} /></Field>
      <div class="row spread small"><span>Bill the client for this</span><Switch on={e.billable} onToggle={() => void editTime(e, { billable: !e.billable })} aria-label="Bill the client for this" /></div>
      <Button look="ghost" size="sm" class="danger-text" onClick={() => { close(); void removeTime(e) }}><Trash2 />Delete</Button>
    </div>}</Popover> : e.invoice_id ? <button type="button" class="task-more" aria-label="On an invoice" onClick={() => toast("It's on an invoice, so it can't change")}><Lock /></button> : <span class="task-more" />}
  </div>
}
