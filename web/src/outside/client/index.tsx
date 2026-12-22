// The client's page: what needs them now, then where everything is.
import { useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { patchData, refresh, useData } from "../../api/data.ts"
import type { PortalHome, PortalProposal } from "../../api/types.ts"
import { cents } from "../../money/index.ts"
import { attempt } from "../../ui/index.tsx"
import { Off } from "../Off.tsx"
import { ContractStep } from "./ContractStep.tsx"
import { Invoices, Pay } from "./Invoices.tsx"
import { ProposalSheet } from "./ProposalSheet.tsx"
import { Whereabouts } from "./Whereabouts.tsx"
import { headline } from "./words.ts"

export default function ClientPage({ link }: { link: string }) {
  const base = `/public/${link}`, path = `${base}/home`
  const { data: home, error } = useData<PortalHome>(path)
  const [justSigned, setJustSigned] = useState("")
  if (!home) return error ? <Off /> : <main class="client" aria-busy="true" />
  const show = (h: PortalHome): void => patchData<PortalHome>(path, () => h)
  const file = (id: string): string => `/api${base}/files/${id}`
  const { contract, studio } = home
  const review = home.proposals.filter((p) => p.status === "sent"), toPay = home.proposals.filter((p) => p.status === "signed")
  const unsigned = contract !== null && contract.signed === null

  const sign = (at: string, seen: string) => async (name: string): Promise<void> => {
    show(await api.post<PortalHome>(`${base}/${at}/sign`, { name, seen }))
    setJustSigned(name)
    scrollTo({ top: 0, behavior: "smooth" })
  }
  const answer = (p: PortalProposal) => (line: string, decision: "pending" | "approved" | "declined", comment: string): void => {
    patchData<PortalHome>(path, (h) => ({ ...h, proposals: h.proposals.map((x) => (x.id === p.id ? { ...x, lines: x.lines.map((l) => (l.id === line ? { ...l, decision, comment } : l)) } : x)) }))
    void attempt(async () => show(await api.post<PortalHome>(`${base}/lines/${line}`, { decision, comment }))).then((ok) => { if (!ok) void refresh() })
  }
  return <main class="client">
    <header class="client-head"><p class="client-studio">{studio.name}</p><h1>{home.project_name}</h1><p class="client-lead">{headline(home)}</p></header>
    <div class="announce" role="status">{justSigned && <p class="just-signed"><span aria-hidden>{justSigned}</span>Signed. Thank you.</p>}</div>
    {unsigned && <ContractStep home={home} contract={contract} file={file} sign={sign("contract", contract.stamp)} />}
    {contract?.signed && !contract.upfront_paid && contract.upfront > 0 && <Pay title={`Your ${contract.upfront_name.toLowerCase()}`} amount={contract.upfront} how={studio.pay_instructions} after={`Once it arrives, ${studio.name} gets started.`} />}
    {!unsigned && review.map((p) => <ProposalSheet key={p.id} p={p} studio={studio.name} file={file} decide={answer(p)} sign={sign(`proposals/${p.id}`, p.stamp)} />)}
    {toPay.map((p) => p.total > 0 && <Pay key={p.id} title={p.lines.length === 1 ? p.lines[0]!.name : `The pieces you approved`} amount={cents(p.total - p.received)} received={p.received} how={studio.pay_instructions} after="We place the orders as soon as it arrives." pdf={`/api${base}/pdf/${p.id}`} />)}
    <Invoices home={home} pdf={(id) => `/api${base}/pdf/${id}`} />
    <Whereabouts home={home} file={file} />
    <footer class="client-foot"><p>Something on your mind? Just reply to {studio.name}.</p>{contract?.signed && <p>You signed the agreement, {contract.signed_by}. <a href={`/api${base}/pdf/contract`} target="_blank" rel="noopener">Read it</a></p>}</footer>
  </main>
}
