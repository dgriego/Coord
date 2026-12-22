import { expect, test } from "@playwright/test"
import { newStudio } from "./studio.ts"

test("a new studio opens on its Daybook", async ({ page }) => {
  await newStudio(page)
  await expect(page.getByText("Rivera & Park").first()).toBeVisible()
})
