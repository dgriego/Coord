// Bringing a client on: the contract, their signature, the first payment. One at a time.
import { Check } from "lucide-preact"
import { useState } from "preact/hooks"
import { useData } from "../../api/data.ts"
import type { Hub, Onboarding as Data } from "../../api/types.ts"
import { signedIn } from "../../me.ts"
import { cx, money } from "../../ui/index.tsx"
import { when } from "../proposals/words.ts"
import { ContractStep } from "./ContractStep.tsx"
import { FirstPayment } from "./FirstPayment.tsx"
import { SignatureStep } from "./SignatureStep.tsx"
import { Welcome } from "./Welcome.tsx"
import "../../styles/onboarding.css"

const isDone = (o: Data): boolean => o.contract === "signed" && (o.upfront_waived || o.upfront === 0 || o.upfront_paid !== null)

export default function Onboarding({ hub }: { hub: Hub }) {
  const { data } = useData<Data>(`/projects/${hub.project.id}/onboarding`)
  // Held here, not refreshed away, so the moment it goes active gets seen.
  const [active, setActive] = useState(false)
  const { today, studio } = signedIn.value
  const o = data ?? hub.onboarding
  if (!o) return null
  const settle = (next: Data): void => { if (isDone(next)) setActive(true) }
  const at = o.contract === "none" || o.contract === "draft" ? 0 : o.contract === "sent" ? 1 : 2
  const paid = o.upfront_waived ? "Skipped" : o.upfront_paid ? "Received" : money(o.upfront)
  const steps = [
    { label: "Contract", detail: at > 0 ? (o.sent ? `Sent ${when(o.sent, today)}` : "Signed elsewhere") : "Fill it in and send it" },
    { label: "Signature", detail: o.signed ? `Signed ${when(o.signed, today)}` : at === 1 ? (o.opened ? `Opened ${when(o.opened, today)}` : "Not opened yet") : "" },
    ...(studio.billing === "plain" ? [] : [{ label: studio.upfront_name, detail: paid }]),
  ]
  return <section class="onboard" aria-label="Bringing the client on">
    <ol class="onboard-steps">{steps.map((s, i) => { const done = i < at || (i === 2 && (o.upfront_waived || o.upfront_paid !== null)); return <li key={i} class={cx(done && "done", i === at && !done && "now")} aria-current={i === at ? "step" : undefined}><i>{done ? <Check /> : i + 1}</i><span><b>{s.label}</b>{s.detail && <span>{s.detail}</span>}</span></li> })}</ol>
    {at === 0 && <ContractStep hub={hub} o={o} settle={settle} />}
    {at === 1 && <SignatureStep hub={hub} o={o} settle={settle} />}
    {at === 2 && !isDone(o) && <FirstPayment hub={hub} o={o} settle={settle} />}
    {active && <Welcome project={hub.project} onClose={() => setActive(false)} />}
  </section>
}
