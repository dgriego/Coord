// The client's page. Their house, cut open, what they're asked, and where everything is.
import "@fontsource-variable/bricolage-grotesque"
import "@fontsource-variable/instrument-sans"
import "../house.css"
import "./client.css"
import { useMemo, useRef, useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { patchData, refresh, useData } from "../../api/data.ts"
import type { Decision, PortalHome, PortalProposal } from "../../api/types.ts"
import { cents } from "../../money/index.ts"
import { ContractStep } from "../../outside/client/ContractStep.tsx"
import { Invoices, Pay } from "../../outside/client/Invoices.tsx"
import { headline, longDay } from "../../outside/client/words.ts"
import { Off } from "../../outside/Off.tsx"
import { attempt } from "../../ui/index.tsx"
import { Facade } from "../Facade.tsx"
import { Scene } from "../Scene.tsx"
import { hourNow } from "../sky.ts"
import { Choices } from "./Choices.tsx"
import { pictureOf } from "./picture.ts"
import { Whereabouts } from "./Whereabouts.tsx"

const walkTo = (room: string): void => document.querySelector(`[data-room="${CSS.escape(room)}"]`)?.scrollIntoView({ behavior: "smooth", block: "start" })

export default function ClientHouse({ link }: { link: string }) {
  const base = `/public/${link}`, path = `${base}/home`
  const { data: home, error } = useData<PortalHome>(path)
  const [signed, setSigned] = useState("")
  const last = useRef<Promise<unknown>>(Promise.resolve())
  const file = (id: string): string => `/api${base}/files/${id}`
  const rooms = useMemo(() => (home ? pictureOf(home, file) : []), [home])
  if (!home) return error ? <Off /> : <main class="world day" aria-busy="true" />

  const { contract, studio } = home, unsigned = contract !== null && contract.signed === null
  const show = (h: PortalHome): void => patchData<PortalHome>(path, () => h)
  const sign = (at: string, seen: string) => async (name: string): Promise<void> => {
    show(await api.post<PortalHome>(`${base}/${at}/sign`, { name, seen }))
    setSigned(name); scrollTo({ top: 0, behavior: "smooth" })
  }
  const answer = (p: PortalProposal) => (line: string, decision: Decision, comment: string): void => {
    patchData<PortalHome>(path, (h) => ({ ...h, proposals: h.proposals.map((x) => (x.id === p.id ? { ...x, lines: x.lines.map((l) => (l.id === line ? { ...l, decision, comment } : l)) } : x)) }))
    // One at a time and in order, so the last thing they pressed is what's kept, and an earlier reply never undoes it on screen.
    const send = (): Promise<unknown> => attempt(async () => {
      const next = await api.post<PortalHome>(`${base}/lines/${line}`, { decision, comment })
      if (last.current === mine) show(next)
    }).then((ok) => { if (!ok) void refresh() })
    const mine = last.current.then(send, send)
    last.current = mine
  }

  const asking = unsigned ? [] : home.proposals.filter((p) => p.status === "sent")
  const due = home.proposals.filter((p) => p.status === "signed" && p.total > 0)
  const upfront = contract?.signed && !contract.upfront_paid && contract.upfront > 0 ? contract : null

  return <div class={`coord visit`}><div class={`world ${hourNow()}${unsigned ? " reading-it" : ""}`}>
    <div class="band beside"><header class="title"><p class="visit-studio">{studio.name}</p><h1>{home.project_name}</h1><p class="sub">{headline(home)}</p></header>
    <div class="picture">{rooms.length > 0
      ? <Scene rooms={rooms} house={home.house} color={home.color} name={home.project_name} onRoom={walkTo} />
      : <div class="visit-lot"><Facade house={home.house} color={home.color} lights={0} sketch={unsigned || upfront !== null} /></div>}</div></div>
    <main id="content" class="ground"><div class="ground-in">
      <div class="announce" role="status">{signed && <p class="just-signed"><span aria-hidden>{signed}</span>Signed. Thank you.</p>}</div>
      {unsigned ? <ContractStep home={home} contract={contract} file={file} sign={sign("contract", contract.stamp)} />
        : <>
          {upfront && <Pay title={`Your ${upfront.upfront_name.toLowerCase()}`} amount={upfront.upfront} how={studio.pay_instructions} after={`Once it arrives, ${studio.name} gets started.`} />}
          {asking.map((p) => <Choices key={p.id} p={p} studio={studio.name} file={file} decide={answer(p)} sign={sign(`proposals/${p.id}`, p.stamp)} />)}
          {due.map((p) => <Pay key={p.id} title={p.lines.length === 1 ? p.lines[0]!.name : "The pieces you approved"} amount={cents(p.total - p.received)} received={p.received} how={studio.pay_instructions} after="We place the orders as soon as it arrives." pdf={`/api${base}/pdf/${p.id}`} />)}
          <Invoices home={home} pdf={(id) => `/api${base}/pdf/${id}`} />
          {home.install_date && !headline(home).includes("Install day") && <p>Install day is {longDay(home.install_date)}.</p>}
          <Whereabouts rooms={rooms} />
          <footer class="visit-foot"><p>Something on your mind? Just reply to {studio.name}.</p>{contract?.signed && <p>You signed the agreement, {contract.signed_by}. <a href={`/api${base}/pdf/contract`} target="_blank" rel="noopener">Read it</a></p>}</footer>
        </>}
    </div></main>
  </div></div>
}
