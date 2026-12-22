// The Daybook by keyboard, undoing, and setting things aside. Studio tasks feed it.
import { expect, type Page, test } from "@playwright/test"
import { look, saved } from "./bench.ts"
import { daysPass } from "./days.ts"
import { newStudio } from "./studio.ts"

const title = (page: Page) => page.getByRole("article").getByRole("heading")
async function add(page: Page, text: string): Promise<void> {
  await page.getByLabel("Add a task").fill(text)
  await page.keyboard.press("Enter")
  await saved(page)
}

// Starts counting requests before anything loads.
test.beforeEach(({ page }) => saved(page))

test("clearing the desk without touching the mouse", async ({ page }) => {
  const owner = await newStudio(page)
  await page.getByRole("link", { name: "Studio tasks" }).click()
  await expect(page.getByText("Nothing on the list")).toBeVisible()
  await add(page, "Call the electrician today")
  await add(page, "Order brass samples tomorrow")
  await add(page, "Renew the trade account in 2 days")
  await add(page, "File the sales tax in 3 weeks")
  await add(page, "Reorganize the sample library")
  for (const group of ["Today", "In the next week", "Later", "Whenever"]) await expect(page.getByRole("heading", { name: group, exact: true })).toBeVisible()
  await expect(page.getByText("Call the electrician", { exact: true })).toBeVisible()
  await look(page, "tasks")

  await page.goto("/")
  await saved(page)
  await expect(title(page)).toHaveText("Call the electrician")
  await page.keyboard.press("j")
  await expect(title(page)).toHaveText("Order brass samples")
  await page.keyboard.press("j")
  await page.keyboard.press("j")
  await expect(title(page)).toHaveText("Renew the trade account")
  await page.keyboard.press("k")
  await expect(title(page)).toHaveText("Order brass samples")

  await page.keyboard.press("s")
  await expect(page.getByText("Back tomorrow morning")).toBeVisible()
  await expect(title(page)).toHaveText("Renew the trade account")
  await page.keyboard.press("k")
  await expect(title(page)).toHaveText("Call the electrician")
  await page.keyboard.press("Enter")
  await expect(title(page)).toHaveText("Renew the trade account")
  await expect(page.getByRole("img", { name: "1 done today, 1 to go" })).toBeVisible()
  await page.getByRole("button", { name: "Undo" }).last().click()
  await expect(page.getByRole("complementary", { name: "Everything on your desk" }).getByText("Call the electrician")).toBeVisible()
  await page.reload()
  await saved(page)
  await expect(title(page)).toHaveText("Call the electrician")
  await page.keyboard.press("Enter")
  await expect(title(page)).toHaveText("Renew the trade account")
  await page.keyboard.press("Enter")
  // With no projects yet, an empty desk says how to begin.
  await expect(page.getByRole("button", { name: "Start a project" })).toBeVisible()
  await look(page, "daybook-clear")

  daysPass(owner, 1)
  await page.reload()
  await saved(page)
  await expect(title(page)).toHaveText("Order brass samples")
  await expect(page.getByRole("article")).toContainText("Due today")
})

test("setting a card aside can be taken back", async ({ page }) => {
  await newStudio(page)
  await page.goto("/tasks")
  await add(page, "Call the electrician today")
  await page.goto("/")
  await page.getByRole("button", { name: "Remind me tomorrow" }).click()
  await page.getByRole("button", { name: "Undo" }).last().click()
  await expect(title(page)).toHaveText("Call the electrician")
})

test("changing, finishing and deleting a studio task", async ({ page }) => {
  await newStudio(page)
  await page.goto("/tasks")
  await add(page, "Update the website")
  await page.getByRole("button", { name: "Update the website", exact: true }).click()
  await page.getByLabel("Task name").fill("Update the portfolio page")
  await page.keyboard.press("Enter")
  await saved(page)
  await page.getByRole("button", { name: "Change Update the portfolio page" }).click()
  await page.getByRole("button", { name: "Important" }).click()
  await saved(page)
  await page.keyboard.press("Escape")
  await page.reload()
  await saved(page)
  await expect(page.getByText("Important")).toBeVisible()

  await page.getByRole("checkbox", { name: "Update the portfolio page, done" }).click()
  await expect(page.getByText("Nothing on the list")).toBeVisible()
  await page.getByRole("button", { name: "Undo" }).last().click()
  await expect(page.getByRole("button", { name: "Update the portfolio page", exact: true })).toBeVisible()
  await page.getByRole("button", { name: "Change Update the portfolio page" }).click()
  await page.getByRole("button", { name: "Delete" }).click()
  await expect(page.getByText("Nothing on the list")).toBeVisible()
  await page.getByRole("button", { name: "Undo" }).last().click()
  await expect(page.getByRole("button", { name: "Update the portfolio page", exact: true })).toBeVisible()
})
