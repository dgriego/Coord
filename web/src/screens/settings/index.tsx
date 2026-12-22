import { useEffect, useRef } from "preact/hooks"
import { FileSignature, Receipt, Shapes, Store, Users, House } from "lucide-preact"
import { signedIn } from "../../me.ts"
import { Link } from "../../router.tsx"
import { cx } from "../../ui/index.tsx"
import { Billing } from "./Billing.tsx"
import { Contracts } from "./contracts/index.tsx"
import { StudioSettings } from "./Studio.tsx"
import { Team } from "./Team.tsx"
import { Types } from "./Types.tsx"
import { Vendors } from "./Vendors.tsx"
import "../../styles/docs.css"
import "../../styles/settings.css"

const TABS = [
  { id: "studio", label: "Studio", Icon: House, Tab: StudioSettings, owner: true },
  { id: "billing", label: "How you bill", Icon: Receipt, Tab: Billing, owner: true },
  { id: "team", label: "Team", Icon: Users, Tab: Team, owner: false },
  { id: "contracts", label: "Contracts", Icon: FileSignature, Tab: Contracts, owner: false },
  { id: "types", label: "Item types", Icon: Shapes, Tab: Types, owner: false },
  { id: "vendors", label: "Vendors", Icon: Store, Tab: Vendors, owner: false },
]

export default function Settings({ params }: { params: Record<string, string> }) {
  const tabs = TABS.filter((t) => !t.owner || signedIn.value.person.owner)
  const at = tabs.find((t) => t.id === params.tab) ?? tabs[0]!
  const nav = useRef<HTMLElement>(null)
  // On a phone the row of tabs scrolls, so bring the chosen one into it.
  useEffect(() => { const el = nav.current, here = el?.querySelector<HTMLElement>(".here"); if (el && here) el.scrollLeft = here.offsetLeft - (el.clientWidth - here.offsetWidth) / 2 }, [at.id])
  return <div class="page settings">
    <nav ref={nav} class="set-nav" aria-label="Settings">{tabs.map(({ id, label, Icon }) => <Link key={id} to={`/settings/${id}`} class={cx(id === at.id && "here")}><Icon />{label}</Link>)}</nav>
    <div class={cx("set-body", at.id === "contracts" && "wide")}><at.Tab /></div>
  </div>
}
