import { describe, expect, it } from "vitest"
import { cents, seconds } from "../../money/index.ts"
import { codeFrom, daysUntil, prepaidWords, roomWords } from "./words.ts"

const time = (covered: number, used: number) => ({ total: seconds(used), billable: seconds(used), unbilled: seconds(used), budget: null, covered: seconds(covered), used: seconds(used) })
const room = (budget: number, planned: number) => roomWords({ budget: cents(budget), money: { planned: cents(planned), approved: cents(0), paid: cents(0) } })

describe("prepaid hours", () => {
  it("says when billing starts", () => expect(prepaidWords(time(30 * 3600, 22 * 3600))).toBe("22 of 30 prepaid hours used. Billing starts after 8 more."))
  it("never rounds", () => expect(prepaidWords(time(30 * 3600, 22 * 3600 + 900))).toBe("22:15 of 30 prepaid hours used. Billing starts after 7:45 more."))
  it("says when they've run out", () => {
    expect(prepaidWords(time(3600, 3600))).toBe("1 of 1 prepaid hours used. The next one is billed.")
    expect(prepaidWords(time(30 * 3600, 32 * 3600))).toBe("2 past the 30 prepaid hours. They go on the next invoice you make.")
  })
  it("says nothing for studios that don't prepay", () => expect(prepaidWords({ ...time(0, 0), covered: null, used: null })).toBeNull())
})

describe("a room's budget", () => {
  it("is quiet until it's over", () => {
    expect(room(2_500_000, 1_840_050)).toEqual({ text: "$18,400.50 of $25,000.00, $6,599.50 left", over: 0 })
    expect(room(2_500_000, 2_500_000).over).toBe(0)
    expect(room(2_500_000, 2_500_001)).toEqual({ text: "$0.01 over the $25,000.00 budget", over: 1 })
  })
  it("works without one", () => {
    expect(room(0, 100)).toEqual({ text: "$1.00 planned", over: 0 })
    expect(room(0, 0).text).toBe("Set a budget")
  })
})

describe("a project's code", () => {
  it.each([["Hillside Residence", [], "HILL"], ["The Hillside House", ["HILL", "HILL2"], "HILL3"], ["5 Elm", [], "5ELM"], ["", [], ""]])("%s", (name, taken, code) => expect(codeFrom(name, taken)).toBe(code))
})
it("counts days without the clocks changing it", () => {
  expect(daysUntil("2026-03-09", "2026-03-07")).toBe(2)
  expect(daysUntil("2026-12-20", "2026-12-22")).toBe(-2)
})
