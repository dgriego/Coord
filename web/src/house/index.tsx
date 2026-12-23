import "@fontsource-variable/bricolage-grotesque"
import "@fontsource-variable/instrument-sans"
import "./house.css"
import { useEffect, useLayoutEffect } from "preact/hooks"
import { go, match, path } from "../router.tsx"
import { ChangePassword, changing } from "../shell/MeMenu.tsx"
import { WorkedOn } from "../shell/WorkedOn.tsx"
import { House } from "./House.tsx"
import { NewHouse } from "./NewHouse.tsx"
import { Paper, paperAt } from "./Paper.tsx"
import { openTarget } from "./Say.tsx"
import { Neighborhood } from "./Neighborhood.tsx"
import { Studio } from "./Studio.tsx"

/** Links people already have, from the first version. */
function Moved() {
  useEffect(() => { const [, kind, id, tab] = path.value.split(/[/?]/); if (id && kind === "p") go(`/h/${id}${tab === "schedules" ? "?see=schedules" : ""}`, true); else if (id && kind === "item") openTarget(`${kind}:${id}`).catch(() => go("/", true)); else go("/", true) }, [path.value])
  return null
}
function Place() {
  const at = path.value.split("?")[0], house = match("/h/:id/:room?/:item?")
  const paper = paperAt()
  // A new place starts at its top. Opening a piece doesn't move the page behind it.
  useLayoutEffect(() => scrollTo(0, 0), [house?.id ?? at])
  if (paper) return <Paper key={paper.key} Screen={paper.Screen} params={paper.params} />
  return <div class="coord">{at === "/" ? <Neighborhood /> : at === "/new" ? <NewHouse /> : at === "/studio" ? <Studio /> : house ? <House key={house.id} params={house} /> : <Moved />}</div>
}
export default function HouseApp() {
  return <><Place /><WorkedOn />{changing.value && <ChangePassword />}</>
}
