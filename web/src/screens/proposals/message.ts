import type { Hub } from "../../api/types.ts"

/** "Hi Morgan," for one person. A family or a company gets a plain hello. */
export const hello = (name: string): string => { const words = name.trim().split(/\s+/); return words.length === 2 && words[0]!.replace(".", "").length > 1 && !/^the$/i.test(words[0]!) && !/^(family|llc|inc\.?|co\.?|group|studio)$/i.test(words[1]!) ? `Hi ${words[0]},` : "Hello," }
export const clientMessage = (hub: Hub | undefined, me: string, what: string): string => `${hello(hub?.project.client_name ?? "")}\n\n${what}\n\nThank you,\n${me}`
