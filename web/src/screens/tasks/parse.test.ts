import { describe, expect, it } from "vitest"
import type { Person } from "../../api/types.ts"
import { parseTask } from "./parse.ts"

const jo: Person = { id: "jo", name: "Jo Okafor", title: "", color: "#000", owner: false, sees_costs: false, active: true }
// A Tuesday.
const read = (t: string) => parseTask(t, "2026-12-22", [jo])

describe("a task typed in one line", () => {
  it.each([
    ["Call the electrician friday", "Call the electrician", "2026-12-25"],
    ["Order samples by Fri", "Order samples", "2026-12-25"],
    ["Send the drawings today", "Send the drawings", "2026-12-22"],
    ["Chase the rug tuesday", "Chase the rug", "2026-12-29"],
    ["Plan the shoot next week", "Plan the shoot", "2026-12-28"],
    ["Check in with Dana in 3 days", "Check in with Dana", "2026-12-25"],
    ["Renew insurance jan 5", "Renew insurance", "2027-01-05"],
    ["Renew insurance 12/30", "Renew insurance", "2026-12-30"],
  ])("%s", (typed, name, due) => expect(read(typed)).toMatchObject({ name, due }))

  it("reads how urgent it is and who it's for, in any order", () => {
    expect(read("Measure the hall @jo high tomorrow")).toEqual({ name: "Measure the hall", due: "2026-12-23", priority: "high", assignee: jo })
  })
  it("leaves ordinary words alone", () => {
    expect(read("File the Friday report")).toMatchObject({ name: "File the Friday report", due: null })
    expect(read("Friday")).toMatchObject({ name: "Friday", due: null })
    expect(read("Order the mont 40")).toMatchObject({ name: "Order the mont 40", due: null })
    expect(read("Fix the lamp 2/31")).toMatchObject({ due: null })
  })
})
