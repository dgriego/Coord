import { expect, test } from "vitest"
import { specsOf } from "./words.ts"

test("a piece's details read as a list", () => {
  expect(specsOf("Material: Hand-knotted wool, Pile height: 0.4 in, Size: 9 × 12 ft")).toEqual([["Material", "Hand-knotted wool"], ["Pile height", "0.4 in"], ["Size", "9 × 12 ft"]])
  expect(specsOf("Finish: Oak, oiled, Note: Ships in two boxes: A and B")).toEqual([["Finish", "Oak, oiled"], ["Note", "Ships in two boxes: A and B"]])
  expect(specsOf("Handmade in Portland")).toBeNull()
  expect(specsOf("")).toBeNull()
})
