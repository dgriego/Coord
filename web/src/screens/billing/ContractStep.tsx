import { ArrowRight, FileUp } from "lucide-preact"
import { useState } from "preact/hooks"
import { api, fileUrl } from "../../api/client.ts"
import { patchData, refresh, useData } from "../../api/data.ts"
import type { Cents, ContractTemplate, ContractValues, Hub, Onboarding, ShareLink } from "../../api/types.ts"
import { signedIn } from "../../me.ts"
import { ContractPages } from "../../outside/ContractPages.tsx"
import { go } from "../../router.tsx"
import { Action, Button, Empty, Field, Ghost, Input, money, MoneyField, plural, Select, Switch } from "../../ui/index.tsx"
import { clientMessage } from "../proposals/message.ts"
import { midSentence } from "../proposals/words.ts"
import { ShareDialog } from "./ShareDialog.tsx"
import { SignedElsewhere } from "./SignatureStep.tsx"

type Props = { hub: Hub; o: Onboarding; settle: (o: Onboarding) => Promise<void> }

export function ContractStep(props: Props) {
  const { data } = useData<ContractTemplate[]>("/contracts")
  if (!data) return <Ghost height={300} />
  if (data.length === 0) return <div class="card"><Empty title="Add your contract once"><p>Upload the PDF you already use. Coord fills in each client's details, and they sign your own page.</p>
    <div class="row"><Button look="primary" onClick={() => go("/settings/contracts")}><FileUp />Upload it</Button><SignedElsewhere {...props} /></div></Empty></div>
  return <Fill {...props} templates={data} />
}

function Fill({ hub, o, settle, templates }: Props & { templates: ContractTemplate[] }) {
  const { studio, person } = signedIn.value, id = hub.project.id, path = `/projects/${id}`
  const [picked, setPicked] = useState(o.template_id ?? templates[0]!.id)
  const [typed, setTyped] = useState<Record<string, string>>({})
  const [focus, setFocus] = useState<string | null>(null)
  const [link, setLink] = useState<ShareLink | null>(null)
  const t = templates.find((x) => x.id === picked) ?? templates[0]!
  const ours = t.fields.filter((f) => f.kind === "text")
  // The amount and its name follow the studio's settings until someone types over them.
  const known: Record<string, string> = { "upfront.amount": o.upfront_waived ? money(0) : money(o.upfront), "client.name": hub.project.client_name, "client.address": hub.project.address, "project.name": hub.project.name, "upfront.name": studio.upfront_name.toLowerCase() }
  const values = Object.fromEntries(ours.map((f) => [f.id, typed[f.id] ?? (f.fills === "upfront.amount" ? known[f.fills]! : o.values[f.id] || known[f.fills] || "")]))
  const blank = ours.filter((f) => !values[f.id]?.trim())
  const save = (): Promise<Onboarding> => api.put<Onboarding>(`${path}/contract`, { template_id: t.id, values } satisfies ContractValues)
  const pay = async (b: { amount?: Cents; waived?: boolean }): Promise<void> => {
    patchData<Onboarding>(`${path}/onboarding`, (d) => ({ ...d, upfront: b.amount ?? d.upfront, upfront_waived: b.waived ?? d.upfront_waived }))
    await api.post(`${path}/first-payment`, b)
    await refresh()
  }
  const send = async (): Promise<void> => { await save(); setLink((await api.post<{ link: ShareLink }>(`${path}/contract/send`)).link) }
  const find = (f: string): void => { setFocus(f); document.querySelector(`[data-field="${f}"]`)?.scrollIntoView({ block: "center", behavior: "smooth" }) }
  return <div class="fill-grid">
    <form class="fill-form" onSubmit={(e) => e.preventDefault()}>
      {templates.length > 1 && <Field label="Which contract"><Select value={t.id} onPick={setPicked} options={templates.map((x) => ({ value: x.id, label: x.name }))} /></Field>}
      {person.sees_costs && studio.billing !== "plain" && <div class="fill-pay"><label class="row spread"><b>Ask for a {studio.upfront_name.toLowerCase()}</b><Switch on={!o.upfront_waived} onToggle={() => void pay({ waived: !o.upfront_waived })} aria-label={`Ask for a ${studio.upfront_name.toLowerCase()}`} /></label>
        {!o.upfront_waived && <MoneyField label="Amount" value={o.upfront} onValue={(amount) => { if (amount !== null) void pay({ amount }) }} />}</div>}
      {ours.filter((f) => f.fills !== "upfront.amount").map((f) => <Field key={f.id} label={f.label}><Input id={`fill-${f.id}`} value={values[f.id] ?? ""} onFocus={() => find(f.id)} onBlur={() => setFocus(null)} onValue={(v) => setTyped({ ...typed, [f.id]: v })} /></Field>)}
      <div class="fill-go">
        <Action look="primary" size="lg" run={async () => { if (blank[0]) { document.getElementById(`fill-${blank[0].id}`)?.focus(); return } await send() }}>{blank.length > 0 ? `Fill in ${plural(blank.length, "more blank")}` : <>Send to {midSentence(hub.project.client_name)}<ArrowRight /></>}</Action>
        <SignedElsewhere hub={hub} o={o} settle={settle} />
      </div>
    </form>
    <ContractPages url={fileUrl(t.file)} fields={t.fields} values={values} checking focus={focus} />
    {link && <ShareDialog title="The contract is ready to send" url={link.url} email={hub.project.client_email} subject={`Your agreement with ${studio.name}`} onClose={() => { setLink(null); void refresh() }} message={clientMessage(hub, person.name, `I'm so glad we're doing this. Here's our agreement for ${hub.project.name}. You can read it and sign right on the page, it takes a minute.`)} />}
  </div>
}
