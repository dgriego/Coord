// The real Coord server, compiled for browsers, running in a worker with its files in memory.
import { ConsoleStdout, type Directory, File, OpenFile, PreopenDirectory, WASI } from "@bjorn3/browser_wasi_shim"
import program from "../demo-server/coord_browser.wasm?url"
import { forget, keep, restore } from "./keep.ts"
import type { Answer, Ask } from "./wire.ts"

interface Server { memory: WebAssembly.Memory; room(n: number): number; start(at: number, n: number): void; answer(at: number, n: number): number; done(at: number, n: number): void }
export type ToServer = { open: MessagePort; who: string } | "start over"
export type FromServer = { loaded: number } | "ready" | "cleared" | "broken"

const BUILD: string = import.meta.env.VITE_BUILD ?? "dev", SIZE = Number(import.meta.env.VITE_SIZE ?? 0)
const say = (m: FromServer): void => postMessage(m)
const text = new TextEncoder(), words = new TextDecoder()
const data = new Map<string, File | Directory>()

async function download(): Promise<ArrayBuffer> {
  const res = await fetch(program), reader = res.body!.getReader(), parts: Uint8Array<ArrayBuffer>[] = []
  let got = 0
  for (;;) {
    const { done, value } = await reader.read()
    if (done) return new Blob(parts).arrayBuffer()
    parts.push(value)
    got += value.length
    say({ loaded: Math.min(1, got / SIZE) })
  }
}

async function boot(): Promise<Server> {
  await restore(data, BUILD)
  const log = (line: string): void => console.info(line)
  const folder = new PreopenDirectory("/data", data)
  const wasi = new WASI(["coord"], ["COORD_QUIET=1"], [new OpenFile(new File([])), ConsoleStdout.lineBuffered(log), ConsoleStdout.lineBuffered(log), folder])
  const { instance } = await WebAssembly.instantiate(await download(), { wasi_snapshot_preview1: wasi.wasiImport })
  wasi.initialize(instance)
  const s = instance.exports as unknown as Server
  const url = text.encode("https://coord.example"), at = s.room(url.length)
  new Uint8Array(s.memory.buffer).set(url, at)
  s.start(at, url.length)
  void keep(data, BUILD)
  return s
}

const jars = new Map<string, Map<string, string>>()
function reply(s: Server, who: string, { n, method, path, kind, body }: Ask): Answer {
  const jar = jars.get(who) ?? jars.set(who, new Map()).get(who)!
  const head = text.encode(JSON.stringify({ method, path, kind, cookie: [...jar].map(([k, v]) => `${k}=${v}`).join("; ") }))
  const size = 4 + head.length + (body?.length ?? 0), at = s.room(size), put = new Uint8Array(s.memory.buffer, at, size)
  new DataView(s.memory.buffer).setUint32(at, head.length, true)
  put.set(head, 4)
  if (body) put.set(body, 4 + head.length)
  const out = s.answer(at, size), view = new DataView(s.memory.buffer)
  const whole = view.getUint32(out, true), inner = view.getUint32(out + 4, true), bytes = new Uint8Array(s.memory.buffer).slice(out + 8, out + 4 + whole)
  s.done(out, 4 + whole)
  const { status, headers } = JSON.parse(words.decode(bytes.subarray(0, inner))) as Answer
  for (const [k, v] of headers) {
    const [, name, value] = k === "set-cookie" ? /^([^=]+)=([^;]*)/.exec(v) ?? [] : []
    if (name) { if (value && !/max-age=0/i.test(v)) jar.set(name, value); else jar.delete(name) }
  }
  return { n, status, headers: headers.filter(([k]) => k !== "set-cookie"), body: bytes.slice(inner) }
}

let saving = 0
const running = boot()
running.then(() => say("ready"), (e: unknown) => { console.error(e); say("broken") })
onmessage = async ({ data: m }: MessageEvent<ToServer>) => {
  if (m === "start over") { clearTimeout(saving); await forget(); say("cleared"); return }
  const s = await running
  m.open.onmessage = ({ data: ask }: MessageEvent<Ask>) => {
    const a = reply(s, m.who, ask)
    m.open.postMessage(a, [a.body.buffer])
    if (ask.method === "GET") return
    clearTimeout(saving)
    saving = setTimeout(() => void keep(data, BUILD), 600) as unknown as number
  }
}
