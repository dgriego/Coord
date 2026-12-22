import type { Hub } from "../../api/types.ts"
import { midSentence } from "./words.ts"

export const clientMessage = (hub: Hub | undefined, me: string, what: string): string => `Hi${hub ? ` ${midSentence(hub.project.client_name)}` : ""},\n\n${what}\n\nThank you,\n${me}`
