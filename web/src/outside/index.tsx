// What clients, vendors and contractors open. One private link each, no account.
import { lazy, Suspense } from "preact/compat"
import { useEffect, useState } from "preact/hooks"
import { api, Refused } from "../api/client.ts"
import type { Opened } from "../api/types.ts"
import { cx } from "../ui/index.tsx"
import { Off } from "./Off.tsx"
import "./fonts.css"
import "../styles/outside.css"

const desk = import.meta.env.VITE_LOOK === "desk"

const clothes = (): Promise<unknown> => (desk ? Promise.resolve() : Promise.all([import("@fontsource-variable/bricolage-grotesque"), import("@fontsource-variable/instrument-sans"), import("../house/around.css")]))
/** `VITE_LOOK=desk` builds the first version of the client's page. */
const client = desk ? lazy(() => import("./client/index.tsx")) : lazy(() => import("../house/client/index.tsx"))
const pages = { client, vendor: lazy(async () => { await clothes(); return import("./vendor/index.tsx") }), trade: lazy(async () => { await clothes(); return import("./trade/index.tsx") }) }

const dark = matchMedia("(prefers-color-scheme: dark)")
const followDevice = (): void => { document.documentElement.dataset.theme = dark.matches ? "dark" : "light" }

const KEY = "link"
/** The token leaves the address at once, so it can't be read over a shoulder or sent on by mistake. */
async function openLink(): Promise<Opened | null> {
  const token = location.hash.slice(1)
  if (!token) { const kept = sessionStorage.getItem(KEY); return kept ? JSON.parse(kept) as Opened : null }
  const opened = await api.post<Opened>("/public/open", { token })
  sessionStorage.setItem(KEY, JSON.stringify(opened))
  history.replaceState(null, "", location.pathname)
  return opened
}

export default function Outside() {
  const [link, setLink] = useState<Opened | null | undefined>(undefined)
  const [offline, setOffline] = useState(false)
  useEffect(() => {
    followDevice()
    dark.addEventListener("change", followDevice)
    const open = (): void => void openLink().then(setLink, (e: unknown) => { setOffline(e instanceof Refused && e.status === 0); setLink(null) })
    open()
    // A second link pasted into the same tab only changes the part after the #.
    addEventListener("hashchange", open)
    return () => { dark.removeEventListener("change", followDevice); removeEventListener("hashchange", open) }
  }, [])
  if (link === undefined) return <div class="outside" aria-busy="true" />
  if (link === null) return <Off offline={offline} />
  const Page = pages[link.audience]
  return <div class={cx("outside", !desk && link.audience !== "client" && "house-look")}><Suspense fallback={null}><Page key={link.link_id} link={link.link_id} /></Suspense></div>
}
