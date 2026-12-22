// Changes to a project, its rooms and its items. They show at once, then save, then everything on
// screen refreshes, which also puts things right when a save was refused.
import { api } from "../../api/client.ts"
import { patchData, refresh } from "../../api/data.ts"
import type { Cents, Component, ComponentIn, Hub, Id, Item, ItemPatch, ProjectPatch, Room } from "../../api/types.ts"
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
  if (await save(() => api.delete(`/items/${item.id}`))) toast(`${item.name} deleted`, { undo: () => void restore(item.id) })
}
/** The server kept it whole, costs included. */
const restore = (id: Id): Promise<boolean> => save(() => api.post(`/trash/${id}/restore`))

// ---------- What an item is made of ----------
type Part = Pick<Component, "name" | "qty" | "unit" | "com" | "ship_to" | "vendor_id" | "unit_cost"> & { id?: Id }
const asInput = (c: Part): ComponentIn => ({
  name: c.name, qty: c.qty, unit: c.unit, com: c.com, ship_to: c.ship_to,
  ...(c.id && { id: c.id }), ...(c.vendor_id && { vendor_id: c.vendor_id }), ...(c.unit_cost !== null && { unit_cost: c.unit_cost }),
})
const turns = new Map<Id, Promise<unknown>>()
/** Changes to one item's parts go one at a time, each made to what the server has by then. Someone
 *  typing quickly down the fields would otherwise send each field with the old version of the others. */
function changeParts(item: Item, change: (parts: Part[]) => Part[], also: ItemPatch = {}): Promise<boolean> {
  const mine = (turns.get(item.id) ?? Promise.resolve()).catch(() => undefined).then(async () => {
    const now = await api.get<Item>(`/items/${item.id}`)
    put(await api.patch<Item>(`/items/${item.id}`, { ...also, components: change(now.components).map(asInput) }))
  })
  turns.set(item.id, mine)
  return save(() => mine)
}
export function editPart(item: Item, part: Id, change: Partial<Component>, also: ItemPatch = {}): Promise<boolean> {
  const edit = <T extends Part>(parts: T[]): T[] => parts.map((c) => (c.id === part ? { ...c, ...change } : c))
  put({ ...preview(item, also), components: edit(item.components) })
  return changeParts(item, edit, also)
}
export const addPart = (item: Item, name: string, qty = 1000): Promise<boolean> =>
  changeParts(item, (parts) => [...parts, { name, qty: quantity(qty), unit: "ea", com: false, ship_to: "", vendor_id: null, unit_cost: null }])
export async function removePart(item: Item, part: Component): Promise<void> {
  put({ ...item, components: item.components.filter((c) => c.id !== part.id) })
  if (await changeParts(item, (parts) => parts.filter((c) => c.id !== part.id))) toast(`${part.name} removed`, { undo: () => void restore(part.id) })
}
