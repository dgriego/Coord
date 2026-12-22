import type { Project } from "../../api/types.ts"
import { refresh } from "../../api/data.ts"
import { signedIn } from "../../me.ts"
import { Button, Dialog } from "../../ui/index.tsx"
import { RateFields } from "./RateForm.tsx"

const CLOTH = ["#7b8b69", "#c9a27a", "#9fb0c4", "#a46a5a", "#d8cbb3", "#8a7fa8", "#5f8f8b", "#b8955a"]

/** The project is real now. A small shower of swatches, then the only two numbers it needs. */
export function Welcome({ project, onClose }: { project: Project; onClose: () => void }) {
  const close = (): void => { onClose(); void refresh() }
  return <Dialog title={`${project.name} is a go`} onClose={close}>
    <div class="swatch-rain" aria-hidden>{Array.from({ length: 22 }, (_, i) => <i key={i} style={{ "--c": CLOTH[i % CLOTH.length], left: `${(i * 41) % 100}%`, "--turn": `${(i % 2 ? 1 : -1) * (160 + i * 17)}deg`, animationDelay: `${(i % 7) * 60}ms`, animationDuration: `${1300 + (i % 5) * 170}ms` }} />)}</div>
    {signedIn.value.person.sees_costs ? <><p class="muted" style={{ margin: "4px 0 18px" }}>Signed and settled. Two numbers and you're off.</p>
      <div class="welcome-rate"><RateFields project={project} done="Let's begin" onDone={onClose} /><Button look="ghost" onClick={close}>Later</Button></div></>
      : <div class="dialog-foot"><Button look="primary" onClick={close}>Open the project</Button></div>}
  </Dialog>
}
