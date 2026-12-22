// Every proposal for a project, and what the client said.
import { Plus } from "lucide-preact"
import { useState } from "preact/hooks"
import { useData, warm } from "../../api/data.ts"
import type { Hub, Proposal } from "../../api/types.ts"
import { signedIn } from "../../me.ts"
import { Link } from "../../router.tsx"
import { Button, cx, Empty, Ghost, money, Pill, plural, Swatch } from "../../ui/index.tsx"
import { NewProposal } from "./PickItems.tsx"
import { proposalSays } from "./words.ts"
import "../../styles/docs.css"

function Row({ p }: { p: Proposal }) {
  const says = proposalSays(p, signedIn.value.today), comments = p.lines.filter((l) => l.comment).length
  return <Link to={`/proposal/${p.id}`} class={cx("doc-row prop-row", p.status === "replaced" && "faded")} onMouseEnter={() => warm(`/proposals/${p.id}`)}>
    <span class="prop-stack" aria-hidden>{p.lines.slice(0, 3).map((l) => <Swatch key={l.id} color={l.color} image={l.image} />)}</span>
    <span class="grow"><b>Proposal {p.version}</b><span class="muted small">{plural(p.lines.length, "piece")}{comments > 0 && `, ${plural(comments, "comment")}`}</span></span>
    <Pill tone={says.tone}>{says.text}</Pill>
    <span class="num doc-total">{money(p.total)}</span>
  </Link>
}

export default function ProjectTab({ hub }: { hub: Hub }) {
  const { data } = useData<Proposal[]>(`/projects/${hub.project.id}/proposals`)
  const [picking, setPicking] = useState(false)
  if (!data) return <Ghost height={220} />
  const add = <Button look={data.some((p) => p.status === "draft") ? "plain" : "primary"} onClick={() => setPicking(true)}><Plus />New proposal</Button>
  return <div>
    {data.length === 0 ? <Empty title="Show the client what you've chosen">
      <p>Pick the pieces and send one private link. They say yes to each, sign, and you order.</p>
      {hub.items.length > 0 ? add : <p>Add a few pieces to the rooms first.</p>}</Empty>
      : <><div class="tab-head" style={{ marginBottom: 14 }}><span />{add}</div><div class="card doc-list">{data.map((p) => <Row key={p.id} p={p} />)}</div></>}
    {picking && <NewProposal hub={hub} onClose={() => setPicking(false)} />}
  </div>
}
