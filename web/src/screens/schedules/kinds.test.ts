import { expect, test } from "vitest"
import type { ScheduleRow } from "../../api/types.ts"
import { cell, patchOf } from "./kinds.ts"

const row: ScheduleRow = { id: "r", item_id: null, tag: "L-1", name: "Pendant", location: "Kitchen", qty: 3, finish: "Brass", spec: "", notes: "", details: { bulb: "E26" }, image: null }

test("a column reads the line, or one of its details", () => {
  expect(["qty", "finish", "bulb", "watts"].map((k) => cell(row, k))).toEqual(["3", "Brass", "E26", ""])
})
test("a cell saves only itself", () => {
  expect(patchOf("finish", "Nickel")).toEqual({ finish: "Nickel" })
  expect(patchOf("bulb", "")).toEqual({ details: { bulb: "" } })
  expect(patchOf("qty", "12")).toEqual({ qty: 12 })
  expect(patchOf("qty", "a few")).toBeNull()
})
