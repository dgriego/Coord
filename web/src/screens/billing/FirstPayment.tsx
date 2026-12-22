import { useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { refresh } from "../../api/data.ts"
import type { FirstPaymentIn, Hub, Onboarding } from "../../api/types.ts"
import { signedIn } from "../../me.ts"
import { Action, Button, money, MoneyField, niceDay } from "../../ui/index.tsx"
import { when } from "../proposals/words.ts"
import { RecordPayment } from "./Payments.tsx"

type Props = { hub: Hub; o: Onboarding; settle: (o: Onboarding) => void }
export function FirstPayment({ hub, o, settle }: Props) {
  const { today, studio, person } = signedIn.value, name = studio.upfront_name.toLowerCase()
  const [recording, setRecording] = useState(false)
  const [changing, setChanging] = useState(false)
  const left = o.upfront - o.upfront_received
  const save = async (b: FirstPaymentIn): Promise<void> => {
    const next = await api.post<Onboarding>(`/projects/${hub.project.id}/first-payment`, b)
    settle(next)
    if (next.upfront_paid === null && !next.upfront_waived) await refresh()
  }
  return <div class="card first-pay">
    <p class="muted">{o.signed_by || hub.project.client_name} signed {when(o.signed!, today)}. Last step:</p>
    <h2>The {name}</h2><p class="first-pay-sum num">{money(left)}</p>
    {o.payments.map((p) => <p key={p.id} class="muted small">{money(p.amount)} received {niceDay(p.day)}{p.note && `, ${p.note}`}</p>)}
    {person.sees_costs ? <div class="row wrap">
      <Button look="primary" size="lg" onClick={() => setRecording(true)}>It came in</Button>
      <Action size="lg" run={() => save({ waived: true })}>Skip it for this client</Action>
      {!changing && o.payments.length === 0 && <Button look="ghost" size="lg" onClick={() => setChanging(true)}>Change the amount</Button>}</div>
      : <p class="muted">Someone who sees costs can record it when it comes in.</p>}
    {changing && <MoneyField label={`${studio.upfront_name} for this client`} value={o.upfront} onValue={(amount) => { if (amount !== null) void save({ amount }).then(() => setChanging(false)) }} />}
    {recording && <RecordPayment title={`${studio.upfront_name} from ${hub.project.client_name}`} due={left} save={(paid) => save({ paid })} onClose={() => setRecording(false)} />}
  </div>
}
