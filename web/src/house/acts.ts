// The moves that make a piece more real, one stage at a time.
import { api } from "../api/client.ts"
import type { Component, Hub, Item, Po, PoDetail, Proposal, ShareLink } from "../api/types.ts"
import { clientMessage } from "../screens/proposals/message.ts"
import { save } from "../screens/project/save.ts"
import { plural, toast } from "../ui/index.tsx"

/** Copies when the browser allows it. The words are always on screen too, so nothing depends on it. */
async function tryCopy(text: string): Promise<boolean> {
  try { await navigator.clipboard.writeText(text); return true } catch { return false }
}
export async function hand(text: string, who: string): Promise<void> {
  toast(await tryCopy(text) ? `Copied, ready to paste to ${who}` : `Your browser didn't allow copying. Select the message for ${who} instead.`)
}
export const clientLink = async (h: Hub): Promise<string> => (await api.post<ShareLink>(`/links/client/${h.project.id}`)).url
export const vendorLink = async (po: string): Promise<string> => (await api.post<ShareLink>(`/links/vendor/${po}`)).url

/** Sends these to the client. Returns the message to paste. */
export async function askForYes(h: Hub, items: Item[], me: string): Promise<string | null> {
  let said: string | null = null
  await save(async () => {
    const draft = await api.post<Proposal>(`/projects/${h.project.id}/proposals`, { item_ids: items.map((i) => i.id) })
    const { link } = await api.post<{ link: ShareLink }>(`/proposals/${draft.id}/send`)
    said = clientMessage(h, me, `${plural(items.length, "piece")} for ${h.project.name} ${items.length === 1 ? "is" : "are"} ready for you to see. Say yes to what you love, here: ${link.url}`)
  })
  return said
}

export interface Drafted { po: Po; names: string[] }
/** One order for each vendor, ready to look over. */
export async function writeOrders(h: Hub, parts: Component[]): Promise<Drafted[]> {
  let out: Drafted[] = []
  await save(async () => {
    const all = await api.post<Po[]>(`/projects/${h.project.id}/pos`, { component_ids: parts.map((c) => c.id) })
    const full = await Promise.all(all.map((p) => api.get<PoDetail>(`/pos/${p.id}`)))
    out = full.map((d) => ({ po: d.po, names: d.components.map((c) => c.name) }))
  })
  return out
}
/** Sends one order and returns the message for its vendor. */
export async function sendOrder(po: Po, studio: string): Promise<string | null> {
  let said: string | null = null
  await save(async () => {
    const d = await api.post<PoDetail>(`/pos/${po.id}/send`)
    said = `Hello,\n\n${studio} has an order for you, ${d.po.code}. You can see it, confirm it and add tracking here, no account needed: ${await vendorLink(po.id)}\n\nThank you`
  })
  return said
}
export const waitingParts = (i: Item): Component[] => i.components.filter((c) => c.stage !== null && c.stage !== "to_order" && c.stage !== "received" && c.stage !== "installed")
export const readyParts = (i: Item): Component[] => i.components.filter((c) => c.stage === "to_order")
export const arrived = (items: Item[], damaged = false, note = "", photo?: string): Promise<boolean> =>
  save(() => api.post("/receive", { component_ids: items.flatMap((i) => waitingParts(i).map((c) => c.id)), damaged, note, ...(photo && { photo }) }))
export const setInPlace = (room: string): Promise<boolean> => save(() => api.post(`/rooms/${room}/installed`))
