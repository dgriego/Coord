import { useRef, useState } from "preact/hooks"
import type { PortalContract, PortalHome } from "../../api/types.ts"
import { ContractPages } from "../ContractPages.tsx"
import { Signature } from "../Signature.tsx"
import { Button, cx } from "../../ui/index.tsx"

type Props = { home: PortalHome; contract: PortalContract; file: (id: string) => string; sign: (name: string) => Promise<unknown> }
export function ContractStep({ home, contract, file, sign }: Props) {
  const [name, setName] = useState("")
  const [close, setClose] = useState(false)
  const end = useRef<HTMLDivElement>(null)
  return <section class="contract-step" aria-label="Your agreement">
    <div class="contract-tools"><Button look="ghost" size="sm" class="contract-zoom" aria-pressed={close} onClick={() => setClose(!close)}>{close ? "Whole page" : "Larger text"}</Button><Button look="ghost" size="sm" onClick={() => end.current?.scrollIntoView({ behavior: "smooth", block: "center" })}>Skip to signing</Button></div>
    <div class={cx("contract-pages", close && "close")}><ContractPages url={file(contract.file)} fields={contract.fields} values={contract.values} name={name} /></div>
    <div class="tally" ref={end}><Signature button="Sign the agreement" onType={setName} sign={sign} says={`By typing your name, you sign this agreement with ${home.studio.name}. Today's date is filled in for you.`} /></div>
  </section>
}
