import { useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import type { FirstPaymentIn, Hub, Onboarding } from "../../api/types.ts"
import { signedIn } from "../../me.ts"
import { Action, attempt, Button, money, MoneyField } from "../../ui/index.tsx"
import { when } from "../proposals/words.ts"
import { PaymentList, RecordPayment } from "./Payments.tsx"

type Props = { hub: Hub; o: Onboarding; settle: (o: Onboarding) => Promise<void> }
export function FirstPayment({ hub, o, settle }: Props) {
  const { today, studio, person } = signedIn.value, name = studio.upfront_name.toLowerCase()
  const [recording, setRecording] = useState(false)
  const unset = o.upfront === 0
  const [changing, setChanging] = useState(unset)
  const left = o.upfront - o.upfront_received
  const save = async (b: FirstPaymentIn): Promise<void> => settle(await api.post<Onboarding>(`/projects/${hub.project.id}/first-payment`, b))
  return <div class="card first-pay">
    <p class="muted">{o.signed_by || hub.project.client_name} signed {when(o.signed!, today)}. Last step:</p>
    <h2>{unset ? `How much is the ${name}?` : `The ${name}`}</h2>
    {!unset && <p class="first-pay-sum num">{money(left)}</p>}
    <PaymentList payments={o.payments} />
    {changing && person.sees_costs && <MoneyField label={`${studio.upfront_name} for this client`} value={o.upfront || null} placeholder="$4,500" onValue={(amount) => { if (amount !== null) void attempt(() => save({ amount })).then((ok) => { if (ok) setChanging(false) }) }} />}
    {person.sees_costs ? <div class="row wrap">
      {!unset && <Button look="primary" size="lg" onClick={() => setRecording(true)}>It came in</Button>}
      <Action size="lg" run={() => save({ waived: true })}>Skip it for this client</Action>
      {!changing && o.payments.length === 0 && <Button look="ghost" size="lg" onClick={() => setChanging(true)}>Change the amount</Button>}</div>
      : <p class="muted">Someone who sees costs can record it when it comes in.</p>}
    {recording && <RecordPayment title={`${studio.upfront_name} from ${hub.project.client_name}`} due={left} save={(paid) => save({ paid })} onClose={() => setRecording(false)} />}
  </div>
}
