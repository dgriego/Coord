import { FileText, Plus } from "lucide-preact"
import { lazy, Suspense } from "preact/compat"
import { useEffect, useRef, useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import type { Hub, Item, Proposal } from "../../api/types.ts"
import { go } from "../../router.tsx"
import { Action, Button, money, plural } from "../../ui/index.tsx"
import { cents } from "../../money/index.ts"
import { Decisions } from "./Decisions.tsx"
import { canPropose, type CardLook, picked } from "./ItemCard.tsx"
import { Rail } from "./Rail.tsx"
import { RoomSection } from "./Room.tsx"
import { RoomChips } from "./Rooms.tsx"
import { addRoom } from "./save.ts"

const Onboarding = lazy(() => import("../billing/Onboarding.tsx"))

export function Overview({ hub }: { hub: Hub }) {
  useEffect(() => () => { picked.value = null }, [])
  // Sending a long contract leaves you at the bottom of it. The next step is at the top.
  const welcome = useRef<HTMLDivElement>(null), sent = hub.onboarding && ["sent", "signed"].includes(hub.onboarding.contract) ? hub.onboarding.contract : "", was = useRef(sent)
  useEffect(() => { if (sent && sent !== was.current) welcome.current?.scrollIntoView({ block: "center" }); was.current = sent }, [sent])
  return <div class="page">
    {hub.onboarding && <Suspense fallback={null}><div ref={welcome} class="welcome"><Onboarding hub={hub} /></div></Suspense>}
    <Decisions cards={hub.onboarding ? hub.cards.filter((c) => c.kind !== "onboarding") : hub.cards} />
    <div class="overview">
      <Wall hub={hub} />
      <Rail hub={hub} />
    </div>
    {picked.value && <PickBar hub={hub} chosen={hub.items.filter((i) => picked.value!.has(i.id))} />}
  </div>
}

/** Every room and what's in it: add, drag, price, and pick what to show the client. */
export function Wall({ hub, look }: { hub: Hub; look?: CardLook }) {
  const { project, rooms, items } = hub
  if (rooms.length === 0) return <section class="first-rooms"><h2>Which rooms are you doing?</h2><RoomChips chosen={[]} onToggle={(name) => void addRoom(project.id, name)} /></section>
  // Everything the client hasn't answered yet is what you'd most likely send next.
  const start = (): void => { picked.value = new Set(items.filter((i) => canPropose(i) && i.journey === "specified").map((i) => i.id)) }
  return <div class="wall">
    <div class="wall-head"><h2>Rooms</h2>{!picked.value && items.some(canPropose) && <Button onClick={start}><FileText />Make a proposal</Button>}</div>
    {rooms.map((r) => <RoomSection key={r.id} hub={hub} room={r} look={look} />)}
    {!picked.value && <NewRoom project={project.id} />}
  </div>
}

function NewRoom({ project }: { project: string }) {
  const [name, setName] = useState<string | null>(null)
  if (name === null) return <button type="button" class="new-room" onClick={() => setName("")}><Plus />Add a room</button>
  const add = (): void => { if (name.trim()) void addRoom(project, name.trim()); setName(null) }
  return <input class="new-room open" ref={(el) => el?.focus()} value={name} placeholder="Sunroom" aria-label="The new room's name" maxLength={100} onInput={(e) => setName(e.currentTarget.value)} onBlur={add} onKeyDown={(e) => { if (e.key === "Enter") add(); if (e.key === "Escape") setName(null) }} />
}

export function PickBar({ hub, chosen }: { hub: Hub; chosen: Item[] }) {
  const total = cents(chosen.reduce((sum, i) => sum + i.price, 0))
  const make = async (): Promise<void> => {
    const { id } = await api.post<Proposal>(`/projects/${hub.project.id}/proposals`, { item_ids: chosen.map((i) => i.id) })
    picked.value = null
    go(`/proposal/${id}`)
  }
  return <div class="pick-bar" role="region" aria-label="New proposal">
    <span>{chosen.length === 0 ? "Pick what to show them" : <>{plural(chosen.length, "thing")}, <b class="num">{money(total)}</b></>}</span>
    <Button look="ghost" onClick={() => { picked.value = null }}>Cancel</Button>
    <Action look="accent" disabled={chosen.length === 0} run={make}>Make the proposal</Action>
  </div>
}
