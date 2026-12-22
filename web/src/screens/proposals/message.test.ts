import { expect, test } from "vitest"
import { hello } from "./message.ts"

test("one person is greeted by first name, everyone else plainly", () => {
  expect(hello("Morgan Whitfield")).toBe("Hi Morgan,")
  for (const name of ["The Hollis family", "Hollis family", "R. Delgado", "Fernwood Trust Board", "Aster LLC", ""]) expect(hello(name)).toBe("Hello,")
})
