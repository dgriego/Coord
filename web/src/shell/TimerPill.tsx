// The running timer. It shows on every page and can be stopped from any of them.
import { useData } from "../api/data.ts"
import type { ProjectCard, Timer } from "../api/types.ts"
import { me } from "../me.ts"
import { Link } from "../router.tsx"
import { Action, Button, Dot, Popover } from "../ui/index.tsx"
import { clock, elapsed, stopTimer, useTick } from "./state.ts"

export function TimerPill() {
  const timer = me.value?.timer
  return timer ? <Running key={timer.project_id} timer={timer} /> : null
}

function Running({ timer }: { timer: Timer }) {
  useTick(true)
  const project = useData<ProjectCard[]>("/projects").data?.find((p) => p.id === timer.project_id)
  const time = clock(elapsed(timer))
  return <div class="timer-pill" role="group" aria-label={`Timer running${project ? ` on ${project.name}` : ""}`}>
    <Popover class="timer-face" label="Timer details" trigger={<><span class="pulse" /><span class="timer-time num">{time}</span><span class="timer-what truncate">{timer.task || project?.name}</span></>}>
      {(close) => <div class="stack gap-12">
        {project && <Link to={`/p/${project.id}`} class="row small"><Dot color={project.color} />{project.name}</Link>}
        <div class="row spread"><Action look="ghost" size="sm" run={async () => { close(); await stopTimer("", true) }}>Throw away</Action><Button look="primary" size="sm" onClick={() => { close(); void stopTimer(timer.task) }}>Stop and save</Button></div>
      </div>}
    </Popover>
    <button type="button" class="timer-stop" onClick={() => void stopTimer(timer.task)} aria-label="Stop the timer"><i />Stop</button>
  </div>
}
