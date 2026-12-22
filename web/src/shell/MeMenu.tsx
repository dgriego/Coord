import { LogOut, Moon, Settings, Sun } from "lucide-preact"
import type { ComponentChildren } from "preact"
import { api } from "../api/client.ts"
import { forgetEverything } from "../api/data.ts"
import { me } from "../me.ts"
import { go } from "../router.tsx"
import { attempt, Popover } from "../ui/index.tsx"
import { setTheme, theme } from "./state.ts"

async function signOut(): Promise<void> {
  if (!(await attempt(() => api.post("/logout")))) return
  go("/", true)
  forgetEverything()
  me.value = null
}

export function MeMenu({ trigger, class: c }: { trigger: ComponentChildren; class: string }) {
  const dark = theme.value === "dark"
  return <Popover class={c} panel="menu" label="You and your studio" trigger={trigger}>
    {(close) => <>
      <button type="button" onClick={() => { close(); setTheme(dark ? "light" : "dark") }}>{dark ? <Sun /> : <Moon />}{dark ? "Light" : "Dark"} mode</button>
      <button type="button" onClick={() => { close(); go("/settings") }}><Settings />Settings</button>
      <hr />
      <button type="button" onClick={() => { close(); void signOut() }}><LogOut />Sign out</button>
    </>}
  </Popover>
}
