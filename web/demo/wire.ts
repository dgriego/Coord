// How the app's page, the stage around it and the server in the worker talk. A request is one
// message down a port and its answer is one back.
export interface Ask { n: number; method: string; path: string; kind: string | null; body: Uint8Array | null }
export interface Answer { n: number; status: number; headers: [string, string][]; body: Uint8Array<ArrayBuffer> }

export function caller(port: MessagePort): (method: string, path: string, kind?: string | null, body?: Uint8Array | null) => Promise<Answer> {
  const waiting = new Map<number, (a: Answer) => void>()
  let n = 0
  port.onmessage = ({ data }: MessageEvent<Answer>) => { waiting.get(data.n)?.(data); waiting.delete(data.n) }
  return (method, path, kind = null, body = null) => new Promise((done) => {
    waiting.set(++n, done)
    port.postMessage({ n, method, path, kind, body } satisfies Ask)
  })
}
