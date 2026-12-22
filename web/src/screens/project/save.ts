// Changes to a project, its rooms and its items. They show at once, then save, then everything on
// screen refreshes, which also puts things right when a save was refused.
import { api } from "../../api/client.ts"
import { patchData, refresh } from "../../api/data.ts"
import type { Cents, Component, ComponentIn, Hub, Id, Item, ItemIn, ItemPatch, ProjectPatch, Room } from "../../api/types.ts"
import { quantity } from "../../money/index.ts"
import { attempt, toast } from "../../ui/index.tsx"

export const hubPath = (id: Id): string => `/projects/${id}`
export const patchHub = (id: Id, change: (h: Hub) => Hub): void => patchData<Hub>(hubPath(id), change)

/** Saves, then refreshes. Returns whether it was saved. */
export async function save(run: () => Promise<unknown>): Promise<boolean> {
  const ok = await attempt(run)
  await refresh()
  return ok
}

export function saveProject(id: Id, change: ProjectPatch): Promise<boolean> {
  const { archived: _, ...plain } = change
  patchHub(id, (h) => ({ ...h, project: { ...h.project, ...plain } }))
  return save(() => api.patch(`/projects/${id}`, change))
}

// ---------- Rooms ----------
export function addRoom(project: Id, name: string): Promise<boolean> {
  const room: Room = { id: `new-${name}`, name, budget: 0, money: { planned: 0, approved: 0, paid: 0 } }
  patchHub(project, (h) => ({ ...h, rooms: [...h.rooms, room] }))
  return save(() => api.post(`/projects/${project}/rooms`, { name }))
}
export function editRoom(project: Id, room: Id, change: { name?: string; budget?: Cents }): Promise<boolean> {
  patchHub(project, (h) => ({ ...h, rooms: h.rooms.map((r) => (r.id === room ? { ...r, ...change } : r)) }))
  return save(() => api.patch(`/rooms/${room}`, change))
}
export function moveRoom(project: Id, room: Room, position: number): Promise<boolean> {
  patchHub(project, (h) => ({ ...h, rooms: h.rooms.filter((r) => r.id !== room.id).toSpliced(position, 0, room) }))
  return save(() => api.patch(`/rooms/${room.id}`, { position }))
}
export async function removeRoom(project: Id, room: Room): Promise<void> {
  patchHub(project, (h) => ({ ...h, rooms: h.rooms.filter((r) => r.id !== room.id) }))
  if (await save(() => api.delete(`/rooms/${room.id}`))) toast(`${room.name} removed`, { undo: () => void save(() => api.post(`/projects/${project}/rooms`, { name: room.name, budget: room.budget })) })
}

// ---------- Items ----------
function put(item: Item): void {
  patchHub(item.project_id, (h) => ({ ...h, items: h.items.map((i) => (i.id === item.id ? item : i)) }))
  patchData<Item>(`/items/${item.id}`, () => item)
}
/** The item as it will be, except for the price, which only the server works out. */
function preview(item: Item, { type_id, image, pricing, components: _parts, position: _at, ...plain }: ItemPatch): Item {
  return {
    ...item, ...plain, type_id: type_id === undefined ? item.type_id : type_id || null, image: image === undefined ? item.image : image || null,
    costs: item.costs && pricing ? { ...item.costs, pricing } : item.costs,
  }
}
export async function saveItem(item: Item, change: ItemPatch): Promise<boolean> {
  put(preview(item, change))
  return save(async () => put(await api.patch<Item>(`/items/${item.id}`, change)))
}
export function moveItem(item: Item, room: Id, position: number): Promise<boolean> {
  patchHub(item.project_id, (h) => {
    const rest = h.items.filter((i) => i.id !== item.id), after = rest.filter((i) => i.room_id === room)[position]
    return { ...h, items: rest.toSpliced(after ? rest.indexOf(after) : rest.length, 0, { ...item, room_id: room }) }
  })
  return save(() => api.patch<Item>(`/items/${item.id}`, room === item.room_id ? { position } : { room_id: room, position }))
}
export async function removeItem(item: Item): Promise<void> {
  patchHub(item.project_id, (h) => ({ ...h, items: h.items.filter((i) => i.id !== item.id) }))
  if (await save(() => api.delete(`/items/${item.id}`))) toast(`${item.name} deleted`, { undo: () => void save(() => api.post(`/projects/${item.project_id}/items`, asNew(item))) })
}
const asNew = (i: Item): ItemIn => ({
  room_id: i.room_id, name: i.name, qty: i.qty, color: i.color, source_url: i.source_url, notes: i.notes, specs: i.specs, freight: i.freight, components: i.components.map(({ id: _, ...c }) => asInput(c)),
  ...(i.type_id && { type_id: i.type_id }), ...(i.image && { image: i.image }), ...(i.costs && { pricing: i.costs.pricing }),
})

// ---------- What an item is made of ----------
type Part = Omit<Component, "id"> & { id?: Id }
const asInput = (c: Part): ComponentIn => ({
  name: c.name, qty: c.qty, unit: c.unit, com: c.com, ship_to: c.ship_to,
  ...(c.id && { id: c.id }), ...(c.vendor_id && { vendor_id: c.vendor_id }), ...(c.unit_cost !== null && { unit_cost: c.unit_cost }),
})
export function saveParts(item: Item, parts: Component[], also: ItemPatch = {}): Promise<boolean> {
  put({ ...preview(item, also), components: parts })
  return save(async () => put(await api.patch<Item>(`/items/${item.id}`, { ...also, components: parts.map(asInput) })))
}
export const addPart = (item: Item, name: string, qty = 1000): Promise<boolean> =>
  save(async () => put(await api.patch<Item>(`/items/${item.id}`, { components: [...item.components.map(asInput), { name, qty: quantity(qty), unit: "ea", com: false, ship_to: "" }] })))
export async function removePart(item: Item, part: Component): Promise<void> {
  const { id: _, ...again } = part
  if (await saveParts(item, item.components.filter((c) => c.id !== part.id))) {
    toast(`${part.name} removed`, { undo: () => void save(async () => {
      const now = await api.get<Item>(`/items/${item.id}`)
      put(await api.patch<Item>(`/items/${item.id}`, { components: [...now.components.map(asInput), asInput(again)] }))
    }) })
  }
}
