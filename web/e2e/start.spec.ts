// The first hour: what an empty studio says to do next, item types, and closing a studio for good.
import { expect, type Page, test } from "@playwright/test"
import { addPiece, look, outsider, projectFor, saved, studioWith, type } from "./bench.ts"
import { okToOrder, sendOrder } from "./days.ts"
import { newStudio, PASSWORD } from "./studio.ts"

test.setTimeout(90_000)
// Starts counting requests before anything loads.
test.beforeEach(({ page }) => saved(page))

/** Every empty screen, the words that explain it, and the way on. */
const EMPTY: [string, string | RegExp, string | null][] = [
  ["/", "Every room starts empty", "Start a project"],
  ["/tasks", "Nothing on the list", null],
  ["/orders", /order/i, null],
  ["/settings/contracts", "Drop your contract here", null],
  ["/settings/types", "What do you buy most?", "Lighting"],
  ["/settings/vendors", /vendor/i, "New vendor"],
]
test("a new studio always knows what to do next", async ({ page }) => {
  await newStudio(page)
  await saved(page)
  for (const [address, words, button] of EMPTY) {
    await page.goto(address)
    await saved(page)
    await look(page, `start${address.replaceAll("/", "-")}`)
    await expect(page.locator("main").getByText(words).first(), address).toBeVisible()
    if (button) await expect(page.locator("main").getByRole("button", { name: button }), address).toBeVisible()
  }
  await page.goto("/")
  await page.getByRole("button", { name: "Start a project" }).click()
  await page.getByLabel("Project name").fill("Hollis House")
  await page.getByLabel("Who's it for?").fill("Morgan Hollis")
  await look(page, "start-new")
  await page.getByRole("button", { name: "Start the project" }).click()
  await expect(page.getByRole("heading", { name: "Add your contract once" })).toBeVisible()
  await look(page, "start-project")
  const project = new URL(page.url()).pathname
  for (const tab of ["proposals", "schedules", "time", "orders", "billing", "install"]) {
    await page.goto(`${project}/${tab}`)
    await saved(page)
    await look(page, `start-pending-${tab}`)
    await expect(page.locator("main")).not.toContainText(/NaN|undefined|null/)
  }
  await page.goto("/")
  await expect(page.getByRole("button", { name: "Pick up where you left off" })).toBeVisible()
  await look(page, "start-daybook")
})

const chip = (page: Page, name: string) => page.locator("main .field-chip", { hasText: name })
test("a kind of light asks its own questions, and its parent's first", async ({ page }) => {
  await studioWith(page)
  await page.goto("/settings/types")
  await page.getByRole("button", { name: "Lighting" }).click()
  await expect(chip(page, "Bulb")).toBeVisible()
  await page.getByLabel("Add a detail").fill("Dimmable")
  await page.keyboard.press("Enter")
  await expect(chip(page, "Dimmable")).toBeVisible()
  await page.getByRole("button", { name: "Remove Hang height" }).click()
  await expect(chip(page, "Hang height")).toHaveCount(0)
  await saved(page)

  await page.getByRole("button", { name: "Add a kind of lighting" }).click()
  await page.getByLabel("Add a kind of lighting").fill("Pendant")
  await page.keyboard.press("Enter")
  await expect(page.getByLabel("Type name")).toHaveValue("Pendant")
  await expect(page.getByText("The grey ones come from Lighting.")).toBeVisible()
  await saved(page)
  await page.getByLabel("Add a detail").fill("Drop length")
  await page.keyboard.press("Enter")
  await expect(chip(page, "Drop length")).toBeVisible()
  await expect(page.getByRole("button", { name: "Remove Bulb" })).toHaveCount(0)
  await saved(page)
  await look(page, "types")

  // On a phone, tapping a type brings what it asks for into view.
  await page.setViewportSize({ width: 390, height: 420 })
  await page.getByRole("button", { name: "Lighting", exact: true }).click()
  await expect(page.getByLabel("Type name")).toHaveValue("Lighting")
  await expect(page.getByLabel("Type name")).toBeInViewport()
  await page.setViewportSize({ width: 1280, height: 720 })

  const project = await projectFor(page, "Hollis House")
  await addPiece(page, "Living room", "Glass pendant", { parts: [] })
  await page.getByRole("link", { name: "Glass pendant" }).click()
  const sheet = page.getByRole("dialog", { name: "Glass pendant" })
  await sheet.getByRole("combobox", { name: /^Type/ }).selectOption("Pendant")
  await type(sheet, "Bulb", "E26, warm white")
  await type(sheet, "Drop length", "48 in")
  await look(page, "types-item")

  await page.goto("/settings/types")
  await page.getByRole("button", { name: /^Pendant/ }).click()
  await page.getByRole("button", { name: "Delete Pendant" }).click()
  await expect(page.getByRole("dialog", { name: "Delete Pendant?" })).toContainText("1 piece uses it.")
  await page.getByRole("button", { name: "Delete type" }).click()
  await expect(page.getByRole("button", { name: /^Pendant/ })).toHaveCount(0)
  await page.goto(project)
  await page.getByRole("link", { name: "Glass pendant" }).click()
  await expect(page.getByRole("dialog", { name: "Glass pendant" }).getByLabel("Drop length")).toHaveValue("48 in")
})

test("closing a studio takes everything with it", async ({ page, browser }) => {
  const email = await studioWith(page), project = await projectFor(page, "Cedar Flat")
  await addPiece(page, "Living room", "Walnut credenza", { parts: [{ name: "Credenza", from: "Harbor & Pine", cost: "3100" }] })
  await okToOrder(page, "Walnut credenza")
  const link = await sendOrder(page, project, "Harbor & Pine"), vendor = await outsider(browser, link)
  await expect(vendor.getByRole("heading", { name: "CEDA-01" })).toBeVisible()

  await page.goto("/settings/studio")
  await page.getByRole("button", { name: "Delete this studio" }).click()
  const ask = page.getByRole("dialog", { name: "Delete Rivera & Park?" }), all = ask.getByRole("button", { name: "Delete everything" })
  await expect(all).toBeDisabled()
  await ask.getByLabel("Type Rivera & Park to go ahead").fill("Rivera")
  await expect(all).toBeDisabled()
  await ask.getByLabel("Type Rivera & Park to go ahead").fill("Rivera & Park")
  await look(page, "delete-studio")
  await all.click()

  await expect(page.getByRole("heading", { name: "Welcome back" })).toBeVisible()
  await page.getByLabel("Email").fill(email)
  await page.getByLabel("Password").fill(PASSWORD)
  await page.getByRole("button", { name: "Sign in" }).click()
  await expect(page.getByRole("alert")).toBeVisible()
  await look(page, "deleted-signin")
  await vendor.reload()
  await expect(vendor.getByText("CEDA-01")).toHaveCount(0)
  await look(vendor, "deleted-vendor")
})
