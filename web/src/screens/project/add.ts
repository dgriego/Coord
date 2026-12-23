// Adding things to a room: type a name, or paste a link and watch it fill itself in.
import { signal } from "@preact/signals"
import { api } from "../../api/client.ts"
import type { Clip, ComponentIn, Id, Item, Vendor } from "../../api/types.ts"
import { attempt, toast } from "../../ui/index.tsx"
import { patchHub, save } from "./save.ts"

export interface Reading { key: number; room: Id; host: string }
/** Links being read right now. Each holds a place in its room. */
export const reading = signal<Reading[]>([])
/** The item that just filled itself in, so its card can arrive with a little ceremony. */
export const arrived = signal<Id | null>(null)

const LINK = /^(https?:\/\/|www\.)\S+$/i
export const isLink = (text: string): boolean => LINK.test(text.trim())
const hostOf = (link: string): string => URL.parse(link.startsWith("http") ? link : `https://${link}`)?.hostname.replace(/^www\./, "") ?? link

const post = (project: Id, room_id: Id, name: string, more: Partial<Pick<Item, "color" | "source_url" | "notes" | "specs">> & { image?: Id } = {}, components: ComponentIn[] = []): Promise<Item> =>
  api.post<Item>(`/projects/${project}/items`, { room_id, name, components, ...more })

export async function addNamed(project: Id, room: Id, name: string): Promise<void> {
  const shown: Item = { id: `new-${Date.now()}`, project_id: project, room_id: room, name, type_id: null, schedule: null, qty: 1, color: "#d9d3c7", image: null, source_url: "", notes: "", specs: {}, components: [], costs: null, price: 0, agreed: false, freight: 0, freight_actual: null, freight_decision: null, client: "none", client_note: "", journey: "specified", flag: null, position: 0 }
  patchHub(project, (h) => ({ ...h, items: [...h.items, shown] }))
  await save(() => post(project, room, name))
}

export async function addFromLink(project: Id, room: Id, link: string): Promise<void> {
  const spot: Reading = { key: Date.now(), room, host: hostOf(link) }
  reading.value = [...reading.value, spot]
  await attempt(async () => {
    const clip = await api.post<Clip>("/clip", { url: link.trim() }).catch(() => null)
    const item = clip ? await fromClip(project, room, clip) : await post(project, room, `From ${spot.host}`, { source_url: link.trim() })
    arrived.value = item.id
    if (!clip) toast(`Couldn't read ${spot.host}, but the link is kept`)
  })
  await save(async () => undefined)
  reading.value = reading.value.filter((r) => r !== spot)
}

async function fromClip(project: Id, room: Id, c: Clip): Promise<Item> {
  const vendor = await vendorNamed(c.vendor_name), name = c.name || `From ${hostOf(c.url)}`
  const part: ComponentIn = { name, qty: 1000, unit: "ea", com: false, ship_to: "", ...(vendor && { vendor_id: vendor.id }), ...(c.price !== null && { unit_cost: c.price }) }
  return post(project, room, name, { source_url: c.url, notes: c.description, specs: { ...(c.brand && { Brand: c.brand }), ...(c.model && { Model: c.model }) }, ...(c.image && { image: c.image }), ...(c.color && { color: c.color }) }, [part])
}

/** The vendor by this name, added if it's new. */
export async function vendorNamed(name: string): Promise<Vendor | null> {
  if (!name) return null
  const known = (await api.get<Vendor[]>("/vendors")).find((v) => v.name.toLowerCase() === name.toLowerCase())
  return known ?? api.post<Vendor>("/vendors", { name })
}
