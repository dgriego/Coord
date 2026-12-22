import { useState } from "preact/hooks"
import { api, fileUrl } from "../../api/client.ts"
import { useData } from "../../api/data.ts"
import type { ContractTemplate, Hub, Onboarding, ShareLink } from "../../api/types.ts"
import { signedIn } from "../../me.ts"
import { ContractPages } from "../../outside/ContractPages.tsx"
import { Action, Button, Dialog } from "../../ui/index.tsx"
import { clientMessage } from "../proposals/message.ts"
import { when } from "../proposals/words.ts"
import { PaymentList, RecordPayment } from "./Payments.tsx"
import { ShareDialog } from "./ShareDialog.tsx"

type Props = { hub: Hub; o: Onboarding; settle: (o: Onboarding) => Promise<void> }

/** For a contract signed on paper or in another app. */
export function SignedElsewhere({ hub, settle }: Props) {
  const [asking, setAsking] = useState(false)
  if (!signedIn.value.person.owner) return null
  const signed = async (): Promise<void> => {
    const next = await api.post<Onboarding>(`/projects/${hub.project.id}/contract/signed-elsewhere`)
    await settle(next)
    setAsking(false)
  }
  return <><Button look="ghost" onClick={() => setAsking(true)}>Signed somewhere else</Button>
    {asking && <Dialog title="Already signed?" onClose={() => setAsking(false)}><p class="muted" style={{ marginTop: 6 }}>On paper, or in another app. Keep that copy safe, Coord won't have one.</p>
      <div class="dialog-foot"><Button onClick={() => setAsking(false)}>Not yet</Button><Action look="primary" run={signed}>Yes, it's signed</Action></div></Dialog>}</>
}

export function SignatureStep({ hub, o, settle }: Props) {
  const { today, studio, person } = signedIn.value, { client_name, client_email, id, name } = hub.project
  const { data } = useData<ContractTemplate[]>("/contracts")
  const [link, setLink] = useState<ShareLink | null>(null)
  // Money sometimes beats the signature. The project still waits for both.
  const left = o.upfront - o.upfront_received, early = person.sees_costs && studio.billing !== "plain" && !o.upfront_waived && left > 0
  const [paying, setPaying] = useState(false)
  const t = data?.find((x) => x.id === o.template_id)
  return <div class="fill-grid">
    <div class="wait"><h2>With {client_name}</h2>
      <p>{o.opened ? `Opened ${when(o.opened, today)}, not signed yet.` : `Sent ${when(o.sent!, today)}. Not opened yet.`} You'll see it in your Daybook the moment they sign.</p>
      <Action size="lg" run={async () => setLink(await api.post<ShareLink>(`/links/client/${id}`))}>Send the link again</Action><SignedElsewhere hub={hub} o={o} settle={settle} />
      {early && <Button look="ghost" onClick={() => setPaying(true)}>The {studio.upfront_name.toLowerCase()} came in already</Button>}
      <PaymentList payments={o.payments} />
      {paying && <RecordPayment title={`${studio.upfront_name} from ${client_name}`} due={left} save={async (paid) => settle(await api.post<Onboarding>(`/projects/${id}/first-payment`, { paid }))} onClose={() => setPaying(false)} />}</div>
    {t && <ContractPages url={fileUrl(t.file)} fields={t.fields} values={o.values} />}
    {link && <ShareDialog title="Their page" url={link.url} email={client_email} subject={`Your agreement with ${studio.name}`} message={clientMessage(hub, person.name, `Just making sure this reached you. Our agreement for ${name} is here, ready to sign.`)} onClose={() => setLink(null)} />}
  </div>
}
