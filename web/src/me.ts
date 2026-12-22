// Who's signed in, and the studio around them.
import { computed, signal } from "@preact/signals"
import { api, Refused } from "./api/client.ts"
import type { Me, Person } from "./api/types.ts"

/** undefined while finding out, null when signed out. */
export const me = signal<Me | null | undefined>(undefined)
export async function loadMe(): Promise<void> {
  try { me.value = await api.get<Me>("/me") } catch (e) {
    if (e instanceof Refused && e.status === 401) me.value = null
    else throw e
  }
}
/** For screens that only show when someone is signed in. */
export const signedIn = computed((): Me => me.value!)
export const personById = (id: string | null | undefined): Person | undefined => me.value?.people.find((p) => p.id === id)
/** People who can be given work. */
export const team = computed(() => me.value?.people.filter((p) => p.active) ?? [])
