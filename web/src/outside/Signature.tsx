// Typing your name is signing. It turns into a signature as you type.
import { useState } from "preact/hooks"
import { Action } from "../ui/index.tsx"

type Props = { says: string; button: string; onType?: (name: string) => void; sign: (name: string) => Promise<unknown> }
export function Signature({ says, button, onType, sign }: Props) {
  const [name, setName] = useState("")
  return <form class="sign" onSubmit={(e) => { e.preventDefault(); e.currentTarget.querySelector<HTMLButtonElement>(".btn.primary")?.click() }}>
    <label class="sign-line"><span class="sr">Type your full name to sign</span>
      <input class="sign-name" value={name} placeholder="Type your full name" autocomplete="name" autocapitalize="words" spellcheck={false} maxLength={80} onInput={(e) => { setName(e.currentTarget.value); onType?.(e.currentTarget.value) }} /></label>
    <p class="sign-says">{says}</p>
    <Action look="primary" size="lg" disabled={name.trim().length < 2} run={() => sign(name.trim())}>{button}</Action>
  </form>
}
