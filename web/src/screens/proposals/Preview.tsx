import type { Proposal } from "../../api/types.ts"
import { ProposalSheet } from "../../outside/client/ProposalSheet.tsx"
import { fileUrl } from "../../api/client.ts"
import "../../outside/fonts.css"
import "../../styles/outside.css"
import "../../styles/docs.css"

/** The client's own page, drawn by the same code, with its buttons asleep. */
export function Preview({ p, studio }: { p: Proposal; studio: string }) {
  return <div class="prop-preview outside" inert><ProposalSheet p={{ ...p, stamp: "" }} studio={studio} file={fileUrl} decide={() => undefined} sign={async () => undefined} /></div>
}
