// The only place the app talks to the server.
import type { ApiError, FileInfo } from "./types.ts"

/** A refusal, with a message written for the person reading it. */
export class Refused extends Error {
  readonly status: number
  readonly code: string
  readonly field: string | null
  constructor(status: number, e: ApiError) {
    super(e.message)
    this.status = status
    this.code = e.code
    this.field = e.field
  }
}

/** Called when the session has ended, so the app can show the sign-in screen. */
export const session = { ended: (): void => undefined }

async function send<T>(method: string, path: string, body?: unknown): Promise<T> {
  const file = body instanceof Blob
  const headers: Record<string, string> = method === "GET" ? {} : { "x-coord": "1" }
  if (body !== undefined && !file) headers["content-type"] = "application/json"
  let res: Response
  try {
    res = await fetch(`/api${path}`, { method, headers, body: body === undefined ? null : file ? body : JSON.stringify(body) })
  } catch {
    throw new Refused(0, { code: "offline", message: "You're offline. Your change wasn't saved. Try again in a moment.", field: null })
  }
  if (res.ok) return (res.status === 204 ? undefined : await res.json()) as T
  const error = await res.json().catch(() => ({ code: "internal", message: "Something went wrong. Nothing was saved.", field: null }))
  if (res.status === 401 && error.code === "signed_out") session.ended()
  throw new Refused(res.status, error as ApiError)
}

export const api = {
  get: <T>(path: string) => send<T>("GET", path),
  post: <T = void>(path: string, body: unknown = {}) => send<T>("POST", path, body),
  patch: <T = void>(path: string, body: unknown) => send<T>("PATCH", path, body),
  put: <T = void>(path: string, body: unknown) => send<T>("PUT", path, body),
  delete: <T = void>(path: string) => send<T>("DELETE", path),
  /** `hidden` for paperwork that shows what the studio pays. */
  upload: (file: File, hidden = false) => send<FileInfo>("POST", `/files?name=${encodeURIComponent(file.name)}&private=${hidden}`, file),
}
export const fileUrl = (id: string): string => `/api/files/${id}`
