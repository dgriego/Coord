// Everything around a page. The page itself scrolls in `.content`.
import "../styles/shell.css"
import { Suspense } from "preact/compat"
import { useEffect, useLayoutEffect, useRef } from "preact/hooks"
import { loadMe } from "../me.ts"
import { go, match, path } from "../router.tsx"
import { screens } from "../screens/index.tsx"
import { Button, Empty } from "../ui/index.tsx"
import { AllProjects } from "./AllProjects.tsx"
import { BottomBar, TopBar } from "./Bars.tsx"
import { Jump } from "./Jump.tsx"
import { ChangePassword, changing } from "./MeMenu.tsx"
import { Sidebar } from "./Sidebar.tsx"
import { WorkedOn } from "./WorkedOn.tsx"
import { jumpOpen, projectsOpen } from "./state.ts"

function Page() {
  for (const { pattern, Screen } of screens) {
    const params = match(pattern)
    // Each screen waits for its own code, so leaving one that's still loading doesn't leave a blank page.
    if (params) return <Suspense key={screens.findIndex((s) => s.Screen === Screen)} fallback={null}><Screen params={params} /></Suspense>
  }
  return <Empty title="There's nothing at this address"><p>It may have been deleted, or the address has a typo.</p><Button look="primary" onClick={() => go("/")}>Open the Daybook</Button></Empty>
}

/** A new page starts at the top. Going back returns to where you were. */
function useScroll() {
  const ref = useRef<HTMLDivElement>(null), spots = useRef(new Map<string, number>()), last = useRef({ page: "", depth: 0 })
  const page = match("/item/:id") ? last.current.page : path.value.split("?")[0]!
  useLayoutEffect(() => {
    const box = ref.current!, depth = Number(history.state?.depth ?? 0)
    if (page !== last.current.page) box.scrollTop = depth < last.current.depth ? spots.current.get(page) ?? 0 : 0
    last.current = { page, depth }
  }, [page])
  return { ref, onScroll: () => { spots.current.set(last.current.page, ref.current!.scrollTop) } }
}

const typing = (t: EventTarget | null): boolean => t instanceof HTMLElement && t.closest("input, textarea, select, [contenteditable]") !== null
function onKey(e: KeyboardEvent): void {
  const k = (e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k"
  if (!k && (e.key !== "/" || typing(e.target))) return
  e.preventDefault()
  jumpOpen.value = !jumpOpen.value
}

export default function Shell() {
  const scroll = useScroll()
  useEffect(() => {
    const again = (): void => void loadMe()
    addEventListener("keydown", onKey)
    addEventListener("focus", again)
    return () => { removeEventListener("keydown", onKey); removeEventListener("focus", again) }
  }, [])
  return <div class="app">
    <a class="skip" href="#content">Skip to the page</a>
    <Sidebar />
    <div class="main">
      <TopBar />
      <main class="content" id="content" tabIndex={-1} {...scroll}><Page /></main>
      <BottomBar />
    </div>
    {jumpOpen.value && <Jump />}
    {projectsOpen.value && <AllProjects />}
    {changing.value && <ChangePassword />}<WorkedOn />
  </div>
}
