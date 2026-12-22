// The client's page. Their house, cut open, and one question at a time underneath it.
import "@fontsource-variable/bricolage-grotesque"
import "@fontsource-variable/instrument-sans"
import "../house.css"
import "./client.css"
import { useMemo, useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { patchData, refresh, useData } from "../../api/data.ts"
import type { Decision, PortalHome, PortalProposal } from "../../api/types.ts"
import { cents } from "../../money/index.ts"
import { ContractStep } from "../../outside/client/ContractStep.tsx"
import { Invoices, Pay } from "../../outside/client/Invoices.tsx"
import { headline, longDay, whereIs } from "../../outside/client/words.ts"
import { Off } from "../../outside/Off.tsx"
import { attempt, Button } from "../../ui/index.tsx"
import { Facade, kindOf } from "../Facade.tsx"
import { Scene } from "../Scene.tsx"
import { hourNow } from "../sky.ts"
import { pictureOf, type Seen } from "./picture.ts"
import { Question } from "./Question.tsx"
import { Tally } from "./Tally.tsx"

export default function ClientHouse({ link }: { link: string }) {
  const base = `/public/${link}`, path = `${base}/home`
  const { data: home, error } = useData<PortalHome>(path)
  const [signed, setSigned] = useState(""), [look, setLook] = useState<{ room?: string; piece?: string } | null>(null)
  const file = (id: string): string => `/api${base}/files/${id}`
  const rooms = useMemo(() => (home ? pictureOf(home, file) : []), [home])
  if (!home) return error ? <Off /> : <main class="world day" aria-busy="true" />

  const { contract, studio } = home, unsigned = contract !== null && contract.signed === null
  const show = (h: PortalHome): void => patchData<PortalHome>(path, () => h)
  const sign = (at: string, seen: string) => async (name: string): Promise<void> => {
    show(await api.post<PortalHome>(`${base}/${at}/sign`, { name, seen }))
    setSigned(name); setLook({})
  }
  const answer = (p: PortalProposal) => (line: string, decision: Decision, comment: string): void => {
    // Stay with the piece they just answered, so they see it change.
    const at = pieceFor(line); if (at) setLook({ room: at.room, piece: at.id })
    patchData<PortalHome>(path, (h) => ({ ...h, proposals: h.proposals.map((x) => (x.id === p.id ? { ...x, lines: x.lines.map((l) => (l.id === line ? { ...l, decision, comment } : l)) } : x)) }))
    void attempt(async () => show(await api.post<PortalHome>(`${base}/lines/${line}`, { decision, comment }))).then((ok) => { if (!ok) void refresh() })
  }

  const pieces = rooms.flatMap((r) => r.pieces), asking = unsigned ? undefined : home.proposals.find((p) => p.status === "sent")
  const lines = asking?.lines ?? [], pieceFor = (id: string): Seen | undefined => pieces.find((p) => p.line?.id === id)
  const picked = look?.piece ? pieces.find((p) => p.id === look.piece) : undefined
  // Whatever is still open comes to the front by itself, until they go looking around.
  const next = look ? undefined : lines.find((l) => l.decision === "pending"), focus = picked ?? (next && pieceFor(next.id)), line = focus?.line ?? null
  const room = focus?.room ?? look?.room, inRoom = rooms.find((r) => r.id === room)
  const due = home.proposals.filter((p) => p.status === "signed" && p.total > 0)
  const upfront = contract?.signed && !contract.upfront_paid && contract.upfront > 0 ? contract : null

  return <div class={`coord visit`}><div class={`world ${hourNow()}${unsigned ? " reading-it" : ""}`}>
    <header class="title"><p class="visit-studio">{studio.name}</p><h1>{home.project_name}</h1><p class="sub">{headline(home)}</p></header>
    <div class="picture">{pieces.length > 0
      ? <Scene rooms={rooms} color={home.color} flat={kindOf({ id: "", name: home.project_name }) === "flat"} name={home.project_name} room={room} piece={focus?.id} onRoom={(r) => setLook({ room: r })} onPiece={(p) => setLook({ room: p.room, piece: p.id })} />
      : <div class="visit-lot"><Facade kind={kindOf({ id: "", name: home.project_name })} color={home.color} lights={0} sketch={unsigned || upfront !== null} /></div>}</div>
    <main id="content" class="ground"><div class="ground-in">
      {!line && (look?.room || look?.piece) && <Button look="ghost" class="visit-back" onClick={() => setLook(lines.some((l) => l.decision === "pending") ? null : {})}>{lines.some((l) => l.decision === "pending") ? "Back to the questions" : "See the whole house"}</Button>}
      <div class="announce" role="status">{signed && !look?.room && <p class="just-signed"><span aria-hidden>{signed}</span>Signed. Thank you.</p>}</div>
      {unsigned ? <ContractStep home={home} contract={contract} file={file} sign={sign("contract", contract.stamp)} />
        : line && asking ? <Question key={line.id} line={line} lines={lines} studio={studio.name} note={asking.note} file={file} decide={answer(asking)} onNext={() => setLook(null)} onPick={(id) => { const p = pieceFor(id); if (p) setLook({ room: p.room, piece: p.id }) }} />
        : focus?.item ? <section class="visit-piece"><h2>{focus.name}{focus.qty > 1 && ` × ${focus.qty}`}</h2><p>{whereIs(focus.item)}.</p>{focus.image && <img src={focus.image} alt="" />}</section>
        : inRoom ? <Pieces rooms={[inRoom]} onPick={(p) => setLook({ room: p.room, piece: p.id })} />
        : <>
          {upfront && <Pay title={`Your ${upfront.upfront_name.toLowerCase()}`} amount={upfront.upfront} how={studio.pay_instructions} after={`Once it arrives, ${studio.name} gets started.`} />}
          {asking && <Tally p={asking} studio={studio.name} sign={sign(`proposals/${asking.id}`, asking.stamp)} onPick={(id) => { const p = pieceFor(id); if (p) setLook({ room: p.room, piece: p.id }) }} />}
          {due.map((p) => <Pay key={p.id} title={p.lines.length === 1 ? p.lines[0]!.name : "The pieces you approved"} amount={cents(p.total - p.received)} received={p.received} how={studio.pay_instructions} after="We place the orders as soon as it arrives." pdf={`/api${base}/pdf/${p.id}`} />)}
          <Invoices home={home} pdf={(id) => `/api${base}/pdf/${id}`} />
          {home.install_date && !headline(home).includes("Install day") && <p>Install day is {longDay(home.install_date)}.</p>}
          <Pieces rooms={rooms} onPick={(p) => setLook({ room: p.room, piece: p.id })} />
          <footer class="visit-foot"><p>Something on your mind? Just reply to {studio.name}.</p>{contract?.signed && <p>You signed the agreement, {contract.signed_by}. <a href={`/api${base}/pdf/contract`} target="_blank" rel="noopener">Read it</a></p>}</footer>
        </>}
    </div></main>
  </div></div>
}

function Pieces({ rooms, onPick }: { rooms: ReturnType<typeof pictureOf>; onPick: (p: Seen) => void }) {
  return <div class="visit-rooms">{rooms.map((r) => <section key={r.id}><h3>{r.name}</h3><ul class="visit-list">{r.pieces.map((p) => <li key={p.id}><button type="button" onClick={() => onPick(p)}>
    <span class={`mark ${p.stage}`} style={{ "--c": p.color }} aria-hidden /><b>{p.name}{p.qty > 1 && ` × ${p.qty}`}</b><span>{p.line ? { pending: "Waiting for your yes", approved: "You said yes", declined: "Not this one" }[p.line.decision] : whereIs(p.item!)}</span></button></li>)}</ul></section>)}</div>
}
