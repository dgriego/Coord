// The strip above the demo: who you are, and starting over. Each person gets a page of their own
// that stays open, so you can sign as the client and see it arrive in the studio.
import "@fontsource-variable/inter"
import "./stage.css"
import type { FromServer, ToServer } from "./server.ts"
import { caller } from "./wire.ts"

const PASSWORD = "demo studio 2026"
const $ = <T extends HTMLElement>(id: string): T => document.getElementById(id) as T
const server = new Worker(new URL("./server.ts", import.meta.url), { type: "module" })
const tell = (m: ToServer, move: Transferable[] = []): void => server.postMessage(m, move)

function connect(who: string): MessagePort {
  const { port1, port2 } = new MessageChannel()
  tell({ open: port1, who }, [port1])
  return port2
}
const text = new TextEncoder(), words = new TextDecoder()
const callers = new Map<string, ReturnType<typeof caller>>()
async function api<T>(who: string, method: string, path: string, body?: unknown): Promise<T> {
  const call = callers.get(who) ?? callers.set(who, caller(connect(who))).get(who)!
  const a = await call(method, `/api${path}`, body === undefined ? null : "application/json", body === undefined ? null : text.encode(JSON.stringify(body)))
  if (a.status >= 400) throw new Error(`${path} ${a.status}`)
  return (a.body.length ? JSON.parse(words.decode(a.body)) : undefined) as T
}

const signIn = (who: string) => async (): Promise<string> => { await api(who, "POST", "/login", { email: `${who}@example.com`, password: PASSWORD }); return "/" }
/** A private link, made by the studio, opened by someone outside it. */
async function link(kind: string, target: (hill: string) => Promise<string> | string): Promise<string> {
  await signIn("sam")()
  const all = await api<{ id: string; code: string }[]>("sam", "GET", "/projects"), hill = (all.find((p) => p.code === "HILL") ?? all[0]!).id
  const { url } = await api<{ url: string }>("sam", "POST", `/links/${kind}/${await target(hill)}`, {})
  return url.slice(url.indexOf("/open"))
}
const order = async (hill: string): Promise<string> => {
  const all = await api<{ id: string; status: string }[]>("sam", "GET", `/projects/${hill}/pos`)
  return (all.find((p) => p.status === "sent") ?? all.find((p) => p.status !== "draft") ?? all[0]!).id
}
const PEOPLE: { who: string; label: string; title: string; open: () => Promise<string> }[] = [
  { who: "sam", label: "Owner", title: "Sam runs the studio and sees everything", open: signIn("sam") },
  { who: "lee", label: "Assistant", title: "Lee does the work but can't see costs", open: signIn("lee") },
  { who: "client", label: "Client", title: "The Hollis family, on their private link", open: () => link("client", (hill) => hill) },
  { who: "vendor", label: "Vendor", title: "A workroom with one order", open: () => link("vendor", order) },
  { who: "trade", label: "Contractor", title: "The contractor on Hillside, with the current schedules", open: () => link("trade", (hill) => hill) },
  { who: "new", label: "New studio", title: "An empty studio, from the first screen", open: async () => "/?new" },
]

const pages = new Map<string, { frame: HTMLIFrameElement; to: string }>()
async function show(who: string): Promise<void> {
  const person = PEOPLE.find((p) => p.who === who)!
  for (const b of $("who").children) b.setAttribute("aria-current", String((b as HTMLElement).dataset.who === who))
  if (!pages.has(who)) {
    const frame = document.createElement("iframe")
    frame.title = person.title
    frame.allow = "clipboard-write"
    pages.set(who, { frame, to: await person.open() })
    frame.src = new URL("app.html", document.baseURI).href
    $("stage").append(frame)
  }
  for (const [w, { frame }] of pages) frame.hidden = w !== who
  pages.get(who)!.frame.contentWindow?.postMessage("look again", "*")
}

// A page says hello once it's ready for its wire to the server.
addEventListener("message", ({ source, data }: MessageEvent) => {
  const found = [...pages].find(([, p]) => p.frame.contentWindow === source)
  if (data !== "hello" || !found) return
  const [who, { frame, to }] = found, port = connect(who)
  frame.contentWindow!.postMessage({ to }, "*", [port])
})

$("who").append(...PEOPLE.map(({ who, label, title }) => {
  const b = Object.assign(document.createElement("button"), { type: "button", textContent: label, title })
  b.dataset.who = who
  b.onclick = () => void show(who)
  return b
}))
$("phone").onclick = () => $("phone").setAttribute("aria-pressed", String($("stage").classList.toggle("phone")))
$("over").onclick = () => {
  // Asked in place, because this page can't open a dialog of the browser's own.
  const b = $("over")
  if (b.textContent === "Start over") { b.textContent = "Lose my changes?"; setTimeout(() => { b.textContent = "Start over" }, 4000) } else tell("start over")
}

server.onmessage = async ({ data: m }: MessageEvent<FromServer>) => {
  if (m === "cleared") location.reload()
  else if (m === "broken") $("note").textContent = "The demo couldn't start in this browser. Try a current Chrome, Safari or Firefox."
  else if (m === "ready") {
    await show("sam")
    $("bar").hidden = false
    $("wait").hidden = true
  } else {
    $("done").style.width = `${m.loaded * 100}%`
    if (m.loaded === 1) $("note").textContent = "Setting up the sample projects. A few seconds more."
  }
}
