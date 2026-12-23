// The neighborhood from outside, before you're in. The shop takes the name you're typing.
import "@fontsource-variable/bricolage-grotesque"
import "@fontsource-variable/instrument-sans"
import "./house.css"
import "./around.css"
import { Facade, Shop } from "./Facade.tsx"
import { hourNow } from "./sky.ts"

export default function DoorNeighborhood({ studio }: { studio: string }) {
  return <div class="coord door-neighborhood" aria-hidden><div class={`world ${hourNow()}`}><div class="houses">
    <Facade kind="townhouse" color="#6f86a6" lights={2} sketch={false} /><Shop name={studio.trim() || "Your studio"} lights={1} /><Facade kind="cottage" color="#7b8b69" lights={3} sketch={false} /><Facade kind="bungalow" color="#c08a74" lights={0} sketch />
  </div></div></div>
}
