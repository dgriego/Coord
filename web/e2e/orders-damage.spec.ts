// Story 4 in docs/acceptance.md: the table arrived cracked, and nobody gets to think it's ready.
import { expect, type Page, test } from "@playwright/test"
import { addPiece, clothPhoto, look, outsider, projectFor, propose, recordPayment, saved, sign, studioWith, takeLink } from "./bench.ts"

test.setTimeout(90_000)
const PHONE = { width: 390, height: 844 }

/** Makes the one order that's ready and sends it. Returns the vendor's link. */
async function order(page: Page, project: string, vendor: string): Promise<string> {
  await page.goto(`${project}/orders`)
  await page.getByRole("button", { name: "Make 1 order" }).click()
  await page.getByRole("button", { name: `Send to ${vendor}` }).click()
  return takeLink(page)
}

test("the table arrived cracked", async ({ page, browser }) => {
  await studioWith(page)
  const project = await projectFor(page, "Hollis House", { rooms: ["Dining room"] })
  await addPiece(page, "Dining room", "Walnut table", { parts: [{ name: "Walnut table", from: "Grove Joinery", cost: "3000" }] })
  await addPiece(page, "Dining room", "Cane chairs", { parts: [{ name: "Cane chairs", from: "Grove Joinery", cost: "1200" }] })
  const client = await outsider(browser, await propose(page))
  for (const piece of ["Walnut table", "Cane chairs"]) await client.getByRole("article", { name: piece }).getByRole("button", { name: "Yes", exact: true }).click()
  await sign(client)
  await page.reload()
  await recordPayment(page, null, "Wire")
  const vendor = await outsider(browser, await order(page, project, "Grove Joinery")), po = page.url()

  // At the warehouse, on a phone.
  await page.setViewportSize(PHONE)
  await page.reload()
  await look(page, "4-phone-po")
  await page.getByRole("button", { name: "More", exact: true }).click()
  await page.getByRole("menuitem", { name: "It's already here" }).click()
  const arrive = page.getByRole("dialog", { name: "What arrived?" })
  await arrive.getByRole("button", { name: "Something's damaged" }).click()
  await arrive.getByRole("group", { name: "Which one?" }).getByRole("button", { name: "Walnut table" }).click()
  await arrive.getByLabel("What's wrong?").fill("Split along the back left leg")
  await arrive.locator("input[type=file]").setInputFiles(clothPhoto("leg.png", [120, 80, 50]))
  await expect(arrive.getByAltText("The damage")).toBeVisible()
  await look(page, "4-phone-receive")
  await arrive.getByRole("button", { name: "Flag it" }).click()
  await expect(arrive).toBeHidden()
  const damage = page.getByRole("region", { name: "Damage to Walnut table" })
  await expect(damage).toContainText("arrived damaged")
  await look(page, "4-phone-flagged")

  // A week later the photo is still there.
  await page.reload()
  await expect(damage.getByRole("link", { name: "Photo of the damage to Walnut table" })).toBeVisible()
  await expect(page.getByRole("region", { name: "Damage to Cane chairs" })).toHaveCount(0)
  await vendor.reload()
  await look(vendor, "4-vendor")
  await client.reload()
  await look(client, "4-client")

  await page.setViewportSize({ width: 1280, height: 800 })
  await page.goto(`${project}/orders`)
  await expect(page.getByText("Finished")).toHaveCount(0)
  await expect(page.getByText("Damaged")).toBeVisible()
  await page.goto(`${project}/install`)
  await expect(page.getByRole("region", { name: "Might not make it" })).toContainText("Walnut table")
  await look(page, "4-install")
  await page.getByRole("button", { name: "Install what's here" }).click()
  await saved(page)
  await look(page, "4-install-after")
  await page.goto(project)
  await expect(page.locator(".thing", { hasText: "Cane chairs" })).toContainText("Installed")
  await expect(page.locator(".thing", { hasText: "Walnut table" })).toContainText("Damaged")
  await expect(page.locator(".thing", { hasText: "Walnut table" })).not.toContainText("Installed")
  await page.goto("/")
  await look(page, "4-daybook")

  // The replacement clears the flag. What happened stays on the table.
  await page.goto(po)
  await damage.getByRole("button", { name: "The new one is here" }).click()
  await page.getByRole("dialog", { name: "It's here" }).getByRole("button", { name: "Mark as here" }).click()
  await expect(damage).toContainText("is fine now")
  await expect(damage.getByRole("link", { name: "Photo of the damage to Walnut table" })).toBeVisible()
  await look(page, "4-fixed")
  await page.goto(project)
  await expect(page.locator(".thing", { hasText: "Walnut table" })).toContainText("Received")
  await expect(page.locator(".thing").getByText("Damaged", { exact: true })).toHaveCount(0)
  await page.getByRole("link", { name: "Walnut table" }).click()
  await expect(page.getByRole("region", { name: "Where it is" })).toContainText("damaged: Split along the back left leg")
})
