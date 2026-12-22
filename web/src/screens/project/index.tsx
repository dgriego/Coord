// A project: its header, its tabs, and an item open over whichever tab you were on.
import "../../styles/daybook.css"
import "../../styles/project.css"
import { lazy, Suspense } from "preact/compat"
import { useRef } from "preact/hooks"
import { useData } from "../../api/data.ts"
import type { Hub, Item } from "../../api/types.ts"
import { back, go, match } from "../../router.tsx"
import { Button, Empty, Ghost } from "../../ui/index.tsx"
import { Header } from "./Header.tsx"
import { ItemSheet } from "./item/index.tsx"
import { Overview } from "./Overview.tsx"
import { hubPath } from "./save.ts"

const TABS = {
  time: lazy(() => import("./Time.tsx")), install: lazy(() => import("./Install.tsx")),
  proposals: lazy(() => import("../proposals/ProjectTab.tsx")), orders: lazy(() => import("../orders/ProjectTab.tsx")),
  schedules: lazy(() => import("../schedules/ProjectTab.tsx")), billing: lazy(() => import("../billing/ProjectTab.tsx")),
}
const isTab = (t: string): t is keyof typeof TABS => t in TABS

export default function ProjectScreen({ params }: { params: Record<string, string> }) {
  const itemId = match("/item/:id")?.id
  const { data: opened, error: lost } = useData<Item>(itemId ? `/items/${itemId}` : null)
  // While an item is open, the page behind it stays exactly where it was.
  const behind = useRef<{ id?: string; tab: string }>({ tab: "" })
  if (!itemId) behind.current = { id: params.id!, tab: params.tab ?? "" }
  const id = opened?.project_id ?? behind.current.id, tab = id === behind.current.id ? behind.current.tab : ""
  const { data: hub, error } = useData<Hub>(id ? hubPath(id) : null)
  if (error ?? lost) return <Empty title="This isn't here anymore"><p>{(error ?? lost)!.message}</p><Button look="primary" onClick={() => go("/")}>Open the Daybook</Button></Empty>
  if (!hub) return <div class="page"><Ghost height={90} /><Ghost height={400} /></div>

  const Tab = isTab(tab) ? TABS[tab] : null
  const item = hub.items.find((i) => i.id === itemId)
  const close = (): void => { if (behind.current.id === id) back(); else go(`/p/${id}`, true) }
  return <>
    <Header key={hub.project.id} hub={hub} tab={tab} />
    <Suspense fallback={null}>{Tab ? <div class="page tab-page"><Tab hub={hub} /></div> : <Overview hub={hub} />}</Suspense>
    {item && <ItemSheet key={item.id} item={item} hub={hub} onClose={close} />}
  </>
}
