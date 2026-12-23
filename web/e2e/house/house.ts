// The parts of a story that the house look does its own way.
import { expect, type Page } from "@playwright/test"
import { saved } from "../bench.ts"

/** Hollis House, signed and with nothing to pay first. Leaves you on its page. */
export async function build(page: Page, rooms = ["Living room"]): Promise<void> {
  await page.getByRole("link", { name: /New house/ }).click()
  await page.getByLabel("What do you call it?").fill("Hollis House")
  await page.getByLabel("Who's it for?").fill("The Hollis family")
  for (const r of rooms) await page.getByRole("button", { name: r, exact: true }).click()
  await page.getByRole("button", { name: "Add it to the neighborhood" }).click()
  await page.getByRole("button", { name: "They signed on paper" }).click()
  await saved(page)
  await page.getByRole("button", { name: "Skip it for them" }).click()
  await expect(page.getByRole("heading", { name: "Still a sketch" })).toBeHidden()
}
