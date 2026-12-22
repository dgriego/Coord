import { useEffect, useState } from "preact/hooks"
import { api, Refused } from "../../api/client.ts"
import type { InviteInfo } from "../../api/types.ts"
import { loadMe } from "../../me.ts"
import { go } from "../../router.tsx"
import { Button } from "../../ui/index.tsx"
import { Door, Entry, Send, useEntry } from "./Door.tsx"

function JoinForm({ token, info }: { token: string; info: InviteInfo }) {
  const f = useEntry({ name: info.name, email: "", password: "" })
  return <Door title={`${info.studio_name} saved you a seat`} lead="Pick how you'll sign in, and you're part of it.">
    <form onSubmit={f.submit(async () => { await api.post("/join", { token, ...f.values }); await loadMe(); go("/", true) })}>
      <Entry f={f} name="name" label="Your name" autocomplete="name" />
      <Entry f={f} name="email" label="Email" type="email" autocomplete="email" autofocus />
      <Entry f={f} name="password" label="Password" type="password" autocomplete="new-password" hint="Ten characters or more. A short sentence works well." />
      <Send f={f}>Join the studio</Send>
    </form>
  </Door>
}

export default function Join() {
  const [token] = useState(location.hash.slice(1))
  const [info, setInfo] = useState<InviteInfo | null>(null)
  const [off, setOff] = useState<string | null>(null)
  useEffect(() => { api.post<InviteInfo>("/invite/look", { token }).then(setInfo, (e: unknown) => setOff(e instanceof Refused ? e.message : "This invite didn't open.")) }, [])
  if (off) return <div class="door-wrap house-look"><Door title="This invite is used up" lead={off}><Button size="lg" onClick={() => go("/", true)}>Go to sign in</Button></Door></div>
  return <div class="door-wrap house-look">{info && <JoinForm token={token} info={info} />}</div>
}
