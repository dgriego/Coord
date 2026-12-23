// The same corner on every page: you, your settings, and the timer if one is running.
import { ChevronDown } from "lucide-preact"
import { signedIn } from "../me.ts"
import { MeMenu } from "../shell/MeMenu.tsx"
import { TimerPill } from "../shell/TimerPill.tsx"
import { Avatar } from "../ui/index.tsx"

export function Corner() {
  const { person } = signedIn.value
  return <div class="corner"><TimerPill /><MeMenu house class="me-button" trigger={<><Avatar person={person} large /><span class="me-name">{person.name.split(" ")[0]}</span><ChevronDown /></>} /></div>
}
