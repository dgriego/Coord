// Keeps the demo studio's folder in this browser, so a reload brings back what you changed.
import { Directory, File } from "@bjorn3/browser_wasi_shim"

type Kept = { build: string; files: [string, Uint8Array][] }
type Tree = Map<string, File | Directory>

function open(): Promise<IDBDatabase> {
  return new Promise((done, fail) => {
    const ask = indexedDB.open("coord-demo", 1)
    ask.onupgradeneeded = () => ask.result.createObjectStore("folder")
    ask.onsuccess = () => done(ask.result)
    ask.onerror = () => fail(ask.error)
  })
}
async function run<T>(mode: IDBTransactionMode, work: (s: IDBObjectStore) => IDBRequest<T>): Promise<T> {
  const db = await open()
  return new Promise((done, fail) => {
    const ask = work(db.transaction("folder", mode).objectStore("folder"))
    ask.onsuccess = () => done(ask.result)
    ask.onerror = () => fail(ask.error)
  })
}

const walk = (tree: Tree, at = ""): [string, Uint8Array][] =>
  [...tree].flatMap(([name, x]) => x instanceof Directory ? walk(x.contents, `${at}${name}/`) : [[at + name, x.data] as [string, Uint8Array]])

/** Fills `tree` from last time, unless that was saved by another version of Coord. */
export async function restore(tree: Tree, build: string): Promise<void> {
  const kept = await run<Kept | undefined>("readonly", (s) => s.get("data")).catch(() => undefined)
  if (kept?.build !== build) return
  for (const [path, bytes] of kept.files) {
    const parts = path.split("/"), name = parts.pop()!
    let here = tree
    for (const p of parts) {
      if (!here.has(p)) here.set(p, new Directory(new Map()))
      here = (here.get(p) as Directory).contents
    }
    here.set(name, new File(bytes))
  }
}
/** Without storage, such as in a private window, the demo still works until it's closed. */
export const keep = (tree: Tree, build: string): Promise<unknown> => run("readwrite", (s) => s.put({ build, files: walk(tree) } satisfies Kept, "data")).catch(() => undefined)
export const forget = (): Promise<unknown> => run("readwrite", (s) => s.delete("data")).catch(() => undefined)
