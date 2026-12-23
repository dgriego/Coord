// The same corner on every page: you, your settings, and the timer if one is running.
import { ChevronDown } from "lucide-preact"
import { me, signedIn } from "../me.ts"
import { match } from "../router.tsx"
import { MeMenu } from "../shell/MeMenu.tsx"
import { TimerPill } from "../shell/TimerPill.tsx"
import { Avatar } from "../ui/index.tsx"

export function Corner() {
  const { person } = signedIn.value
  // A house shows its own timer, so the corner has no need to.
  const here = me.value?.timer?.project_id === match("/h/:id/:room?/:item?")?.id
  return <div class="corner">{!here && <TimerPill />}<MeMenu house class="me-button" trigger={<><Avatar person={person} large /><span class="me-name">{person.name.split(" ")[0]}</span><ChevronDown /></>} /></div>
}
