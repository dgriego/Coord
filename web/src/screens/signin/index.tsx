import { useState } from "preact/hooks"
import { api } from "../../api/client.ts"
import { loadMe } from "../../me.ts"
import { Button } from "../../ui/index.tsx"
import { Door, Entry, Send, useEntry } from "./Door.tsx"

function SignUp() {
  const f = useEntry({ studio_name: "", name: "", email: "", password: "" })
  return <Door title="Let's open your studio" lead="Under a minute. You can change all of it later." studio={f.values.studio_name}>
    <form onSubmit={f.submit(async () => { await api.post("/signup", { ...f.values, tz: Intl.DateTimeFormat().resolvedOptions().timeZone }); await loadMe() })}>
      <Entry f={f} name="studio_name" label="Studio name" autocomplete="organization" autofocus />
      <Entry f={f} name="name" label="Your name" autocomplete="name" />
      <Entry f={f} name="email" label="Email" type="email" autocomplete="email" />
      <Entry f={f} name="password" label="Password" type="password" autocomplete="new-password" hint="Ten characters or more. A short sentence works well." />
      <Send f={f}>Open the studio</Send>
    </form>
  </Door>
}

function LogIn() {
  const f = useEntry({ email: "", password: "" })
  return <Door title="Welcome back" lead="Your projects are where you left them.">
    <form onSubmit={f.submit(async () => { await api.post("/login", f.values); await loadMe() })}>
      <Entry f={f} name="email" label="Email" type="email" autocomplete="username" autofocus />
      <Entry f={f} name="password" label="Password" type="password" autocomplete="current-password" />
      <Send f={f}>Sign in</Send>
    </form>
  </Door>
}

export default function SignIn() {
  const [fresh, setFresh] = useState(location.search.includes("new"))
  return <div class="door-wrap house-look">{fresh ? <SignUp /> : <LogIn />}
    <p class="door-other">{fresh ? "Already have a studio here?" : "New to Coord?"} <Button look="ghost" size="sm" onClick={() => setFresh(!fresh)}>{fresh ? "Sign in" : "Open a studio"}</Button></p></div>
}
