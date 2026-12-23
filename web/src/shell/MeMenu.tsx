import { signal } from "@preact/signals"
import { KeyRound, LogOut, Moon, Settings, Sun, UserRound, Users } from "lucide-preact"
import type { ComponentChildren } from "preact"
import { useState } from "preact/hooks"
import { api } from "../api/client.ts"
import { forgetEverything } from "../api/data.ts"
import { me } from "../me.ts"
import { go } from "../router.tsx"
import { Action, attempt, Button, Dialog, Field, Input, Popover, toast } from "../ui/index.tsx"
import { setTheme, theme } from "./state.ts"

async function signOut(): Promise<void> {
  if (!(await attempt(() => api.post("/logout")))) return
  go("/", true)
  forgetEverything()
  me.value = null
}

export const changing = signal(false)
/** Also signs out everywhere else, for a lost laptop. */
export function ChangePassword() {
  const [current, setCurrent] = useState(""), [password, setPassword] = useState("")
  const close = (): void => { changing.value = false }
  const run = async (): Promise<void> => { await api.post("/password", { current, password }); close(); toast("Password changed. You're signed out everywhere else.") }
  return <Dialog title="Change your password" onClose={close}>
    <div class="stack gap-12" style={{ marginTop: 16 }}>
      <Field label="Current password"><Input type="password" autocomplete="current-password" value={current} onValue={setCurrent} /></Field>
      <Field label="New password" hint="Ten characters or more. A short sentence works well."><Input type="password" autocomplete="new-password" value={password} onValue={setPassword} /></Field>
    </div>
    <div class="dialog-foot"><Button onClick={close}>Cancel</Button><Action look="primary" disabled={!current || !password} run={run}>Change it</Action></div>
  </Dialog>
}

export function MeMenu({ trigger, class: c, house }: { trigger: ComponentChildren; class: string; /** The house look has one set of colors, and more room to name things. */ house?: boolean }) {
  const dark = theme.value === "dark"
  return <Popover class={c} panel="menu" label="You and your studio" trigger={trigger}>
    {(close) => <>
      {house ? <button type="button" onClick={() => { close(); go("/settings/team?you") }}><UserRound />Your name and color</button> : <button type="button" onClick={() => { close(); setTheme(dark ? "light" : "dark") }}>{dark ? <Sun /> : <Moon />}{dark ? "Light" : "Dark"} mode</button>}
      <button type="button" onClick={() => { close(); go("/settings") }}><Settings />{house ? "Studio settings" : "Settings"}</button>
      {house && <button type="button" onClick={() => { close(); go("/settings/team") }}><Users />Your team</button>}
      <button type="button" onClick={() => { close(); changing.value = true }}><KeyRound />Change password</button>
      <hr />
      <button type="button" onClick={() => { close(); void signOut() }}><LogOut />Sign out</button>
    </>}
  </Popover>
}
