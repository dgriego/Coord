import { FileText, Upload } from "lucide-preact"
import { api } from "../../../api/client.ts"
import { refresh, useData } from "../../../api/data.ts"
import type { ContractTemplate } from "../../../api/types.ts"
import { signedIn } from "../../../me.ts"
import { go, Link, query } from "../../../router.tsx"
import { FileDrop, Ghost, plural } from "../../../ui/index.tsx"
import { Editor } from "./Editor.tsx"
import "../../../styles/contracts.css"

export function Contracts() {
  const { data } = useData<ContractTemplate[]>("/contracts")
  const open = data?.find((t) => t.id === query.value.get("open"))
  if (!data) return <Ghost height={220} />
  const owner = signedIn.value.person.owner
  if (open && owner) return <Editor key={open.id} t={open} />
  const take = async (f: File): Promise<void> => {
    const { id } = await api.upload(f)
    const t = await api.post<ContractTemplate>("/contracts", { name: f.name.replace(/\.pdf$/i, "").replace(/[_-]+/g, " ").replace(/^./, (c) => c.toUpperCase()), file: id })
    await refresh()
    go(`/settings/contracts?open=${t.id}`)
  }
  return <>
    <header class="set-head"><h2>Contracts</h2><p>Your own agreement, word for word. Mark the blanks once, and Coord fills them for every client.</p></header>
    {data.length > 0 && <div class="card doc-list" style={{ marginBottom: 16 }}>{data.map((t) => { const row = <><FileText /><span class="grow"><b>{t.name}</b><span class="muted small">{t.fields.length ? `${plural(t.fields.length, "blank")} marked` : "No blanks marked yet"}</span></span></>; return owner ? <Link key={t.id} to={`/settings/contracts?open=${t.id}`} class="doc-row">{row}</Link> : <div key={t.id} class="doc-row">{row}</div> })}</div>}
    {owner && <FileDrop accept="application/pdf" onFile={take}><Upload /><b class="small">{data.length ? "Add another contract" : "Drop your contract here"}</b><span class="xs">PDF</span></FileDrop>}
  </>
}
