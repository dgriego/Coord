// The running timer. It shows on every page and can be stopped from any of them.
import { useState } from "preact/hooks"
import { useData } from "../api/data.ts"
import type { ProjectCard, Timer } from "../api/types.ts"
import { me } from "../me.ts"
import { Link } from "../router.tsx"
import { Action, Button, Dot, Field, Input, Popover } from "../ui/index.tsx"
import { clock, elapsed, stopTimer, useTick } from "./state.ts"

export function TimerPill() {
  const timer = me.value?.timer
  return timer ? <Running key={timer.project_id} timer={timer} /> : null
}

function Running({ timer }: { timer: Timer }) {
  useTick(true)
  const [task, setTask] = useState(timer.task)
  const project = useData<ProjectCard[]>("/projects").data?.find((p) => p.id === timer.project_id)
  const time = clock(elapsed(timer))
  const stop = (): void => {
    // A nameless hour is hard to bill, so ask once.
    if (task.trim()) void stopTimer(task.trim())
    else document.getElementById("timer-panel")?.showPopover()
  }
  return <div class="timer-pill" role="group" aria-label={`Timer running${project ? ` on ${project.name}` : ""}`}>
    <Popover id="timer-panel" class="timer-face" label="Timer details" trigger={<><span class="pulse" /><span class="timer-time num">{time}</span><span class="timer-what truncate">{task || project?.name}</span></>}>
      {(close) => <form class="stack gap-12" onSubmit={(e) => { e.preventDefault(); close(); void stopTimer(task.trim()) }}>
        {project && <Link to={`/p/${project.id}`} class="row small"><Dot color={project.color} />{project.name}</Link>}
        <Field label="What are you working on?"><Input value={task} onValue={setTask} placeholder="Drapery drawings" maxLength={200} /></Field>
        <div class="row spread"><Action look="ghost" size="sm" run={async () => { close(); await stopTimer(task, true) }}>Throw away</Action><Button look="primary" size="sm" type="submit">Stop and save</Button></div>
      </form>}
    </Popover>
    <button type="button" class="timer-stop" onClick={stop} aria-label="Stop the timer"><i />Stop</button>
  </div>
}
