// Runs the unchanged Coord app with its server in this page instead of across the network.
import { caller } from "./wire.ts"

type Call = ReturnType<typeof caller>
const API = "/api/"
const here = document.baseURI, file = (name: string): string => new URL(name, here).href
const local = (url: string): string | null => { const u = new URL(url, location.href); return u.origin === location.origin && u.pathname.startsWith(API) ? u.pathname + u.search : null }

function answerFetch(call: Call): void {
  const real = window.fetch.bind(window)
  window.fetch = async (input, init) => {
    const path = local(input instanceof Request ? input.url : String(input))
    // The page's rules allow no requests, not even to what it already holds.
    const held = /^data:([^;,]*);base64,(.*)$/s.exec(String(input))
    if (held) return new Response(Uint8Array.from(atob(held[2]!), (c) => c.charCodeAt(0)), { headers: { "content-type": held[1]! } })
    if (!path) return real(input, init)
    const body = init?.body, bytes = body instanceof Blob ? new Uint8Array(await body.arrayBuffer()) : typeof body === "string" ? new TextEncoder().encode(body) : null
    const kind = new Headers(init?.headers).get("content-type") ?? (body instanceof Blob ? body.type : null)
    const a = await call(init?.method ?? "GET", path, kind, bytes)
    return new Response(a.status === 204 ? null : a.body, { status: a.status, headers: a.headers })
  }
}

/** Pictures ask the network by themselves, so hand each one a copy instead. */
function answerPictures(): void {
  const made = new Map<string, Promise<string>>()
  const src = Object.getOwnPropertyDescriptor(HTMLImageElement.prototype, "src")!
  Object.defineProperty(HTMLImageElement.prototype, "src", {
    ...src,
    set(this: HTMLImageElement, to: string) {
      const path = typeof to === "string" && to.startsWith(API) ? to : null
      this.dataset.src = path ?? ""
      if (!path) { src.set!.call(this, to); return }
      const copy = made.get(path) ?? made.set(path, fetch(path).then((r) => r.blob()).then((b) => URL.createObjectURL(b))).get(path)!
      void copy.then((url) => { if (this.dataset.src === path) src.set!.call(this, url) })
    },
  })
}

addEventListener("message", ({ source, data, ports }: MessageEvent) => {
  if (source !== parent) return
  if (data === "look again") { dispatchEvent(new Event("focus")); return }
  answerFetch(caller(ports[0]!))
  answerPictures()
  history.replaceState(null, "", (data as { to: string }).to)
  // Only now, because the app reads its address as it loads.
  document.head.append(Object.assign(document.createElement("link"), { rel: "stylesheet", href: file("coord-style.css") }), Object.assign(document.createElement("script"), { type: "module", src: file("coord.js") }))
})
parent.postMessage("hello", "*")
