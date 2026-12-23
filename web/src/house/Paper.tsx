// The papers under a house: agreements, orders, schedules, invoices, hours, and how the studio runs.
// They're read and signed, so they're paper: one plain sheet with the house it belongs to at the top.
import "../styles/shell.css"
import "../styles/daybook.css"
import "../styles/project.css"
import "./paper.css"
import type { ComponentType } from "preact"
import { lazy, Suspense } from "preact/compat"
import { useData } from "../api/data.ts"
import type { Hub } from "../api/types.ts"
import { back, canGoBack, go, match } from "../router.tsx"
import { hubPath } from "../screens/project/save.ts"
import { Button } from "../ui/index.tsx"
import { Corner } from "./Corner.tsx"
import { hourNow } from "./sky.ts"

type Sheet = ComponentType<{ params: Record<string, string> }>
const SHEETS: { pattern: string; Screen: Sheet }[] = [
  { pattern: "/settings/:tab?", Screen: lazy(() => import("../screens/settings/index.tsx")) },
  { pattern: "/orders", Screen: lazy(() => import("../screens/orders/index.tsx")) },
  { pattern: "/po/:id", Screen: lazy(() => import("../screens/orders/Po.tsx")) },
  { pattern: "/proposal/:id", Screen: lazy(() => import("../screens/proposals/Proposal.tsx")) },
  { pattern: "/schedule/:id", Screen: lazy(() => import("../screens/schedules/Schedule.tsx")) },
  { pattern: "/invoice/:id", Screen: lazy(() => import("../screens/billing/Invoice.tsx")) },
]
type OfHouse = ComponentType<{ hub: Hub }>
const TABS: Record<string, { title: string; Tab: OfHouse }> = {
  start: { title: "Bringing them on", Tab: lazy(() => import("../screens/billing/Onboarding.tsx")) },
  time: { title: "Hours", Tab: lazy(() => import("../screens/project/Time.tsx")) },
  install: { title: "Install day", Tab: lazy(() => import("../screens/project/Install.tsx")) },
  proposals: { title: "What they've been asked", Tab: lazy(() => import("../screens/proposals/ProjectTab.tsx")) },
  schedules: { title: "For the contractor", Tab: lazy(() => import("../screens/schedules/ProjectTab.tsx")) },
  billing: { title: "Billing", Tab: lazy(() => import("../screens/billing/ProjectTab.tsx")) },
}

/** The paper at this address, if it's one. */
export function paperAt(): { key: string; Screen: Sheet; params: Record<string, string> } | null {
  for (const { pattern, Screen } of SHEETS) { const params = match(pattern); if (params) return { key: params.id ?? pattern, Screen, params } }
  const p = match("/p/:id/:tab")
  return p && p.tab! in TABS ? { key: `${p.id}/${p.tab}`, Screen: HousePaper, params: p } : null
}

function HousePaper({ params }: { params: Record<string, string> }) {
  const { data: hub, error } = useData<Hub>(hubPath(params.id!)), { title, Tab } = TABS[params.tab!]!
  if (!hub) return error ? <div class="page"><h1>This isn't here anymore</h1><p>{error.message}</p></div> : null
  return <div class="page tab-page"><a class="paper-of" href={`/h/${hub.project.id}`} onClick={(e) => { e.preventDefault(); go(`/h/${hub.project.id}`) }}>{hub.project.name}</a><h1>{title}</h1><Tab hub={hub} /></div>
}

export function Paper({ Screen, params }: { Screen: Sheet; params: Record<string, string> }) {
  return <div class="paper">
    <header class={`world ${hourNow()} paper-sky`}><Button look="ghost" onClick={() => (canGoBack.value ? back() : go("/"))}><span aria-hidden>←</span> Back</Button><Button look="ghost" onClick={() => go("/")}>The neighborhood</Button><Corner /></header>
    <main class="content" id="content" tabIndex={-1}><Suspense fallback={null}><Screen params={params} /></Suspense></main>
  </div>
}
