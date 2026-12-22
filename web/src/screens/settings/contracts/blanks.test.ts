import { describe, expect, test } from "vitest"
import { type Blank, covered, findBlanks, type Run } from "./blanks.ts"

const line = (text: string, y = 0.2): Run => ({ text, x: 0.1, y, w: text.length * 0.01, h: 0.02 })
const kinds = (b: Blank[]) => b.map((x) => x.fills || (x.kind === "text" ? x.label : x.kind))

describe("finding the blanks in a contract", () => {
  test("reads what a bracketed blank asks for", () => {
    expect(kinds(findBlanks(1, [line("between Studio and [CLIENT NAME] for [PROJECT NAME], a [PAYMENT NAME] of [AMOUNT]")]))).toEqual(["client.name", "project.name", "upfront.name", "upfront.amount"])
  })
  test("reads an underline from the words before it", () => {
    expect(kinds(findBlanks(1, [line("This Agreement is made on ______"), line("residing at ________", 0.3)]))).toEqual(["today", "client.address"])
  })
  test("a date beside a signature is the day they sign", () => {
    expect(kinds(findBlanks(2, [line("Client signature: ________   Date: ______")]))).toEqual(["signature", "signed_date"])
  })
  test("a blank it can't place is typed in for each client", () => {
    expect(findBlanks(1, [line("Rooms: [ROOMS INCLUDED]")])[0]).toMatchObject({ kind: "text", fills: "", label: "Rooms included" })
  })
  test("the box sits on the blank", () => {
    const [b] = findBlanks(1, [line("abcd____")])
    expect(b!.x).toBeCloseTo(0.14, 2)
    expect(b!.w).toBeCloseTo(0.04, 1)
  })
  test("ordinary brackets and short dashes are left alone", () => {
    expect(findBlanks(1, [line("see section [a] and snake_case __ here")])).toEqual([])
  })
  test("a printed dollar sign goes under the box, so it isn't said twice", () => {
    const [b] = findBlanks(1, [line("a retainer of $____ now")])
    expect(b).toMatchObject({ fills: "upfront.amount" })
    expect(b!.x).toBeCloseTo(0.1 + 14 * 0.01, 2)
    expect(b!.w).toBeCloseTo(5 * 0.01, 1)
  })
  test("a blank under a box that's already placed isn't offered again", () => {
    const [b] = findBlanks(1, [line("abcd____")])
    expect(covered(b!, [{ ...b!, id: "1" }])).toBe(true)
    expect(covered(b!, [{ ...b!, id: "1", page: 2 }])).toBe(false)
  })
})
