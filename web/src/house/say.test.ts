import { describe, expect, it } from "vitest"
import type { ProjectCard, Vendor } from "../api/types.ts"
import { readList, readTime } from "./say.ts"

const project = (id: string, name: string, code: string) => ({ id, name, code }) as ProjectCard
const projects = [project("a", "Hillside Residence", "HILL"), project("b", "Pier 9 Loft", "PIER")]
const vendors = [{ id: "v", name: "Oak & Tow" }] as Vendor[]

describe("time said in one line", () => {
  it.each([
    ["2h Hillside sourcing lamps", 7200, "a", "sourcing lamps"],
    ["45m on Pier call with the client", 2700, "b", "call with the client"],
    ["site visit hill 1h30m", 5400, "a", "site visit"],
    ["1:15 drawings", 4500, null, "drawings"],
    ["2 hours for hillside residence", 7200, "a", ""],
  ])("%s", (text, time, id, task) => {
    const t = readTime(text, projects, null)!
    expect([t.time, t.project?.id ?? null, t.task]).toEqual([time, id, task])
  })
  it("uses the house you're in", () => expect(readTime("30m emails", projects, "b")!.project!.id).toBe("b"))
  it.each(["2 lamps", "call the electrician friday", "sofa, 96 in", "0h nothing"])("leaves %s alone", (text) => expect(readTime(text, projects, null)).toBeNull())
})

describe("a pasted list", () => {
  it("reads columns copied from a spreadsheet, without its heading", () => expect(readList("Item\tQty\tVendor\tCost\nAlder sofa\t1\tOak & Tow\t$4,000.00\nStool\t3\t\t640.00", vendors)).toEqual([
    { name: "Alder sofa", qty: 1, cost: 400_000, vendor: "v" }, { name: "Stool", qty: 3, cost: 64_000, vendor: null },
  ]))
  it("reads a list from an email", () => expect(readList("- Counter stool x3 $640\n2. Rug, 9 × 12\n\n2 x Table lamp", [])).toEqual([
    { name: "Counter stool", qty: 3, cost: 64_000, vendor: null }, { name: "Rug, 9 × 12", qty: 1, cost: null, vendor: null }, { name: "Table lamp", qty: 2, cost: null, vendor: null },
  ]))
})
