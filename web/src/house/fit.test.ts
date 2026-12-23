import { describe, expect, test, vi } from "vitest"

vi.stubGlobal("document", { createElement: () => ({ getContext: () => null }), fonts: { addEventListener: () => undefined } })
const { fitWith } = await import("./fit.ts")
const half = (t: string): number => t.length * 0.5

describe("lettering in a drawing", () => {
  test("keeps its size when there's room", () => expect(fitWith(half, "Kitchen", 100, 12, 10)).toEqual({ text: "Kitchen", size: 12, width: 42 }))
  test("gets a little smaller first", () => expect(fitWith(half, "Primary bedroom", 82.5, 12, 10)).toEqual({ text: "Primary bedroom", size: 11, width: 82.5 }))
  test("then it's cut short, and still fits", () => {
    const f = fitWith(half, "Primary bedroom", 50, 12, 10)
    expect(f).toEqual({ text: "Primary b…", size: 10, width: 50 })
  })
  test("says nothing rather than one letter", () => expect(fitWith(half, "Primary bedroom", 11, 12, 10).text).toBe(""))
})
