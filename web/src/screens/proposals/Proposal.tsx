// One proposal: write it, send it, then read what the client said.
import { Download, Link2, MoreHorizontal, PencilLine, Send, Trash2 } from "lucide-preact"
import { useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { refresh, useData } from "../../api/data.ts"
import type { Hub, Proposal, ShareLink } from "../../api/types.ts"
import { signedIn } from "../../me.ts"
import { back, go, Link } from "../../router.tsx"
import { Action, attempt, confirm, Dot, Empty, Ghost, Menu, Segmented, toast } from "../../ui/index.tsx"
import { Payments } from "../billing/Payments.tsx"
import { ShareDialog } from "../billing/ShareDialog.tsx"
import { Answers } from "./Answers.tsx"
import { Draft } from "./Draft.tsx"
import { clientMessage } from "./message.ts"
import { Preview } from "./Preview.tsx"
import { Totals } from "./Totals.tsx"
import { midSentence, proposalStory } from "./words.ts"
import "../../styles/docs.css"

export default function ProposalPage({ params }: { params: Record<string, string> }) {
  const path = `/proposals/${params.id}`
  const { data: p, error } = useData<Proposal>(path)
  const { data: hub } = useData<Hub>(p ? `/projects/${p.project_id}` : null)
  const [view, setView] = useState<"write" | "client">("write")
  const [link, setLink] = useState<ShareLink | null>(null)
  if (error && !p) return <div class="page"><Empty title="This proposal isn't here">{error.message}</Empty></div>
  if (!p) return <div class="page"><Ghost height={420} /></div>
  const me = signedIn.value, draft = p.status === "draft", closed = p.status === "replaced"
  const send = async (): Promise<void> => { setLink((await api.post<{ link: ShareLink }>(`${path}/send`)).link); await refresh() }
  const share = async (): Promise<void> => setLink(await api.post<ShareLink>(`/links/client/${p.project_id}`))
  const remove = async (): Promise<void> => { if (await attempt(() => api.delete(path))) { toast("Draft deleted"); back(); await refresh() } }
  const revise = async (): Promise<void> => {
    if (p.signed && !await confirm("Take back what they signed?", `Proposal ${p.version} leaves the client's page. You get a new draft with the same pieces to change and send again.`, "Take it back")) return
    await attempt(async () => { const next = await api.post<Proposal>(`${path}/revise`); await refresh(); go(`/proposal/${next.id}`) })
  }
  const menu = [{ label: "Download PDF", icon: <Download />, run: () => { window.open(`/api${path}/pdf`, "_blank", "noopener") } }, (p.status === "sent" || (p.status === "signed" && p.received === 0)) ? { label: "Make changes", icon: <PencilLine />, run: () => void revise() } : null, draft ? { label: "Delete draft", icon: <Trash2 />, danger: true, run: () => void remove() } : null].filter((i) => i !== null)
  return <div class="page">
    <header class="doc-head">
      <div class="grow">
        <Link to={`/p/${p.project_id}/proposals`} class="doc-from">{hub && <><Dot color={hub.project.color} />{hub.project.name}</>}</Link>
        <h1>Proposal {p.version}</h1>
        <p class="doc-story">{proposalStory(p, hub?.project.client_name ?? "the client", me.today)}</p>
      </div>
      <div class="row">
        <Menu label="More" trigger={<MoreHorizontal />} items={menu} />
        {draft ? <Action look="primary" size="lg" disabled={p.lines.length === 0} run={send}><Send />Send to {midSentence(hub?.project.client_name ?? "the client")}</Action> : !closed && <Action size="lg" run={share}><Link2 />Client link</Action>}
      </div>
    </header>
    {draft && <div class="prop-view"><Segmented label="View" value={view} onPick={setView} options={[{ value: "write", label: "Write" }, { value: "client", label: "What they'll see" }]} /></div>}
    {draft && view === "client" ? <Preview p={p} studio={me.studio.name} />
      : <div class="prop-grid"><div class="prop-main">{draft ? <Draft p={p} hub={hub} /> : <Answers p={p} />}</div>
        <aside class="prop-side"><Totals p={p} />
          {p.signed && !closed && <Payments primary={p.received < p.total} total={p.total} received={p.received} payments={p.payments} what={`proposal ${p.version}`} save={(b) => api.post(`${path}/payments`, b)} />}</aside></div>}
    {link && <ShareDialog title={`Proposal ${p.version} is ready to send`} url={link.url} email={hub?.project.client_email ?? ""} subject={`${hub?.project.name ?? "Your project"}: pieces to look over`} onClose={() => setLink(null)}
      message={clientMessage(hub, me.person.name, `The next pieces for ${hub?.project.name ?? "your home"} are ready for you. You can say yes or no to each one, and leave me a note on anything you're unsure about.`)} />}
  </div>
}
