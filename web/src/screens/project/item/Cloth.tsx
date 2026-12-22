import { Plus } from "lucide-preact"
import { api, fileUrl } from "../../../api/client.ts"
import type { Component, Item } from "../../../api/types.ts"
import { Link } from "../../../router.tsx"
import { FileDrop } from "../../../ui/index.tsx"
import { save } from "../save.ts"

const WORDS: Record<Component["cfa"], string> = {
  off: "A cutting is asked for when the order goes out.", waiting: "Waiting for their cutting. If it came by mail, add a photo.", review: "Their cutting is here.",
  approved: "You approved the cutting.", rejected: "You asked for another cutting.",
}
/** The memo you fell for, and the cutting they sent, side by side. */
export function Cloth({ item, part: c }: { item: Item; part: Component }) {
  const upload = (then: (file_id: string) => Promise<unknown>) => (f: File) => save(async () => then((await api.upload(f)).id))
  const mailed = c.cfa === "waiting" || c.cfa === "rejected"
  return <div class="cloth">
    <Photo label="Your memo" file={c.memo_file} onFile={upload((file_id) => api.put(`/items/${item.id}/memo/${c.id}`, { file_id }))} />
    {(c.cutting_file || mailed) && <Photo label={c.cfa_lot && !mailed ? `Lot ${c.cfa_lot}` : "Their cutting"} file={mailed ? null : c.cutting_file} {...(mailed && { onFile: upload((file_id) => api.post(`/components/${c.id}/cutting`, { file_id, lot: "" })) })} />}
    <p class="small muted">{WORDS[c.cfa]}{c.cfa === "review" && c.po_id && <> <Link to={`/po/${c.po_id}`} class="inline-link link-small">Compare them</Link></>}</p>
  </div>
}

function Photo({ label, file, onFile }: { label: string; file: string | null; onFile?: (f: File) => Promise<unknown> }) {
  const face = <>{file ? <img src={fileUrl(file)} alt="" /> : <Plus />}<span class="xs">{label}</span></>
  return onFile ? <FileDrop accept="image/*" onFile={onFile}>{face}</FileDrop> : <a class="drop-zone" href={fileUrl(file!)} target="_blank" rel="noreferrer">{face}</a>
}
