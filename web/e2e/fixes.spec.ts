// Things QA caught once. Each stays caught.
import { expect, test } from "@playwright/test"
import { addPiece, outsider, projectFor, propose, saved, studioWith } from "./bench.ts"
import { PASSWORD } from "./studio.ts"

test("typing quickly down a piece keeps every field", async ({ page }) => {
  await studioWith(page)
  await projectFor(page, "Hollis House")
  await addPiece(page, "Living room", "Alder sofa", { parts: [{ name: "Alder frame", from: "Oak & Tow", cost: "10" }] })
  // A slow connection, so each save is still on its way when the next one starts.
  await page.route("**/api/items/**", async (route) => { await new Promise((r) => setTimeout(r, 250)); await route.continue() })
  await page.getByRole("link", { name: "Alder sofa" }).click()
  const part = page.locator(".part").first()
  await part.getByLabel("Cost each").fill("4000")
  await part.getByLabel("Quantity", { exact: true }).fill("3")
  await part.getByLabel("Unit", { exact: true }).fill("yd")
  await part.getByLabel("Unit", { exact: true }).blur()
  await saved(page)
  await page.unroute("**/api/items/**")
  await page.reload()
  await expect(part.getByLabel("Cost each")).toHaveValue(/4,?000/)
  await expect(part.getByLabel("Quantity", { exact: true })).toHaveValue("3")
  await expect(part.getByLabel("Unit", { exact: true })).toHaveValue("yd")
})

test("undo works while a piece is open, and Close is never covered", async ({ page }) => {
  await studioWith(page)
  await projectFor(page, "Hollis House")
  await addPiece(page, "Living room", "Alder sofa", { parts: [{ name: "Alder frame", from: "Oak & Tow", cost: "4000" }, { name: "Wren linen", from: "Harbor Mill", cost: "120" }] })
  await page.getByRole("link", { name: "Alder sofa" }).click()
  const sheet = page.getByRole("dialog", { name: "Alder sofa" })
  await sheet.getByLabel("Remove Wren linen").click()
  await expect(sheet.locator(".part")).toHaveCount(1)
  await page.getByRole("button", { name: "Undo" }).click()
  await expect(sheet.locator(".part")).toHaveCount(2)
  await expect(sheet.locator(".part").nth(1).getByLabel("Cost each")).toHaveValue(/120/)
  await sheet.evaluate((d) => { for (const el of [d, ...d.querySelectorAll("*")]) el.scrollTop = 400 })
  await sheet.getByRole("button", { name: "Close", exact: true }).click()
  await expect(sheet).toBeHidden()
})

test("a client who says no to everything has nothing to sign", async ({ page, browser }) => {
  await studioWith(page)
  await projectFor(page, "Hollis House")
  await addPiece(page, "Living room", "Alder sofa", { price: "900", parts: [{ name: "Alder frame", from: "Oak & Tow", cost: "400" }] })
  const client = await outsider(browser, await propose(page))
  await client.getByRole("button", { name: "Not this one" }).click()
  await expect(client.getByText("There's nothing to sign.")).toBeVisible()
  await expect(client.getByLabel("Type your full name to sign")).toHaveCount(0)
})

test("a new password is one menu away", async ({ page }) => {
  const email = await studioWith(page)
  await page.getByRole("button", { name: "You and your studio" }).click()
  await page.getByRole("button", { name: "Change password" }).click()
  await page.getByLabel("Current password").fill(PASSWORD)
  await page.getByLabel("New password").fill("something else entirely")
  await page.getByRole("button", { name: "Change it" }).click()
  await expect(page.getByText("Password changed.")).toBeVisible()
  await page.request.post("/api/logout", { headers: { "x-coord": "1" } })
  expect((await page.request.post("/api/login", { headers: { "x-coord": "1" }, data: { email, password: PASSWORD } })).status()).toBe(422)
  expect((await page.request.post("/api/login", { headers: { "x-coord": "1" }, data: { email, password: "something else entirely" } })).status()).toBe(204)
})
