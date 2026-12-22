import { api } from "../../api/client.ts"
import type { Studio, StudioPatch } from "../../api/types.ts"
import { loadMe, me } from "../../me.ts"
import { attempt } from "../../ui/index.tsx"

/** Shows at once, saves behind it, and puts itself right if the server says no. */
export async function saveStudio(p: StudioPatch): Promise<void> {
  if (me.value) me.value = { ...me.value, studio: { ...me.value.studio, ...p } }
  await attempt(() => api.patch<Studio>("/studio", p))
  await loadMe()
}
