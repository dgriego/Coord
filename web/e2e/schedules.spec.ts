// Story 7 in docs/acceptance.md: the electrician has last month's drawing.
import { expect, type Page, test } from "@playwright/test"
import { addPiece, look, outsider, pdfText, projectFor, saved, studioWith, takeLink } from "./bench.ts"

test.setTimeout(90_000)
const cell = (page: Page, what: string, tag: string) => page.getByLabel(`${what}, ${tag}`, { exact: true })
async function write(page: Page, what: string, tag: string, value: string): Promise<void> {
  await cell(page, what, tag).fill(value)
  await cell(page, what, tag).blur()
  await saved(page)
}
/** Adds a line the quick way: type its name, press Enter. */
async function line(page: Page, name: string, tag: string): Promise<void> {
  await page.getByLabel("Add a line").fill(name)
  await page.keyboard.press("Enter")
  await expect(cell(page, "What it is", tag)).toHaveValue(name)
  await saved(page)
}

// Starts counting requests before anything loads.
test.beforeEach(({ page }) => saved(page))

test("the electrician has last month's drawing", async ({ page, browser }) => {
  await studioWith(page)
  const project = await projectFor(page, "Ridge House", { rooms: ["Kitchen"] })
  await addPiece(page, "Kitchen", "Glass pendant", { parts: [{ name: "Pendant", from: "Bright Room Lighting", cost: "410" }] })
  await page.goto(`${project}/schedules`)
  await page.getByRole("button", { name: "Lighting" }).click()
  await page.getByRole("button", { name: "Add lighting from the rooms, 1 piece" }).click()
  await expect(page.getByRole("dialog")).toContainText("Glass pendant")
  await page.getByRole("dialog").getByRole("button", { name: "Add 1" }).click()
  await expect(cell(page, "What it is", "L-1")).toHaveValue("Glass pendant")
  await expect(cell(page, "Where", "L-1")).toHaveValue("Kitchen")
  await line(page, "Recessed downlight", "L-2")
  await write(page, "Qty", "L-2", "10")
  await line(page, "Wall sconce", "L-3")
  await write(page, "Finish", "L-3", "Polished nickel")
  await write(page, "Brand", "L-3", "Orro")
  await write(page, "Dimensions", "L-3", "5 × 11 in")
  await line(page, "Under-cabinet tape", "L-4")
  await line(page, "Picture light", "L-5")

  await page.getByRole("button", { name: "Issue revision 1" }).click()
  await page.getByRole("dialog").getByRole("button", { name: "Issue it" }).click()
  const link = await takeLink(page), sheet = page.url()
  await look(page, "7-first")

  const contractor = await outsider(browser, link, true)
  await expect(contractor.getByText("Revision 1", { exact: true })).toBeVisible()
  await expect(contractor.getByRole("listitem").filter({ hasText: "L-3" })).toContainText(/Brand\s*Orro.*Dimensions\s*5 × 11 in.*Polished nickel/)
  // At a desk it's the whole sheet, without the columns nobody filled in.
  await contractor.setViewportSize({ width: 1280, height: 800 })
  await expect(contractor.getByRole("row", { name: /L-3 Wall sconce/ })).toContainText("5 × 11 in")
  await expect(contractor.getByRole("columnheader", { name: "Brand" })).toBeVisible()
  await expect(contractor.getByRole("columnheader", { name: "Watts" })).toHaveCount(0)
  await contractor.setViewportSize({ width: 390, height: 800 })
  await expect(contractor.locator("main")).not.toContainText(/\$|410|Bright Room|Hollis/)

  // Three changes. The plan calls the new one L-7, so that is what it's called here.
  await write(page, "Finish", "L-3", "Aged brass")
  await write(page, "Qty", "L-2", "12")
  await line(page, "Bath sconce", "L-6")
  await cell(page, "Tag", "L-6").fill("L-7")
  await cell(page, "Tag", "L-6").blur()
  await write(page, "Qty", "L-7", "2")
  await page.reload()
  for (const tag of ["L-1", "L-2", "L-3", "L-4", "L-5", "L-7"]) await expect(cell(page, "Tag", tag)).toHaveValue(tag)
  await expect(page.getByText("3 changes since revision 1")).toBeVisible()
  await expect(page.getByText("Finish Polished nickel → Aged brass")).toBeVisible()
  await expect(page.getByText("Quantity 10 → 12")).toBeVisible()
  await look(page, "7-changed")

  await contractor.reload()
  await expect(contractor.getByText("Revision 1", { exact: true })).toBeVisible()
  await expect(contractor.getByText("Polished nickel")).toBeVisible()
  await expect(contractor.locator("main")).not.toContainText(/Aged brass|L-7|Bath sconce/)
  const pdf = `/api/schedules/${sheet.split("/").at(-1)}/pdf`
  expect(await pdfText(page, pdf)).not.toContain("Aged brass")

  await page.getByRole("button", { name: "Issue revision 2" }).click()
  const issue = page.getByRole("dialog", { name: "Issue revision 2" }), go = issue.getByRole("button", { name: "Issue it" })
  await expect(go).toBeDisabled()
  await issue.getByLabel("Why L-2 changed").fill("Two more over the island")
  await issue.getByLabel("Why L-3 changed").fill("Client moved to brass")
  await expect(go).toBeDisabled()
  await issue.getByLabel("Why L-7 changed").fill("New vanity in the bath")
  await issue.getByLabel("When L-7 changed").fill("")
  await expect(go).toBeDisabled()
  await issue.getByLabel("When L-7 changed").fill(new Date().toISOString().slice(0, 10))
  await look(page, "7-issue")
  await go.click()
  expect(await takeLink(page)).toBe(link)

  await contractor.reload()
  await expect(contractor.getByText("Revision 2", { exact: true })).toBeVisible()
  await expect(contractor.getByText("3 changes")).toBeVisible()
  const row = (tag: string) => contractor.getByRole("listitem").filter({ has: contractor.getByText(tag, { exact: true }) })
  await expect(row("L-2")).toContainText("Quantity 10 → 12")
  await expect(row("L-2")).toContainText("Two more over the island")
  await expect(row("L-3")).toContainText("Finish Polished nickel → Aged brass")
  await expect(row("L-7")).toContainText("Added")
  await expect(row("L-7")).toContainText("New vanity in the bath")
  await expect(row("L-4")).not.toContainText(/→|Added/)
  await look(contractor, "7-contractor")
  const text = await pdfText(page, pdf)
  for (const said of ["L-7", "Aged brass", "Client moved to brass"]) expect(text).toContain(said)
  expect(text).not.toMatch(/\$|Bright Room/)
  expect(await pdfText(page, `${pdf}?rev=1`)).toContain("Polished nickel")
})
