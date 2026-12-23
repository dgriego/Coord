// Finding your own settings, and who's on a project.
import { expect, test } from "@playwright/test"
import { outsider, saved, studioWith, takeLink } from "../bench.ts"
import { newEmail, PASSWORD } from "../studio.ts"
import { build } from "./house.ts"

test("my settings are in the corner of every page", async ({ page }) => {
  await studioWith(page)
  await page.goto("/")
  const corner = page.getByRole("button", { name: "You and your studio" })
  await corner.click()
  await page.getByRole("button", { name: "Your name and color" }).click()
  const you = page.getByRole("dialog", { name: "You" })
  await you.getByLabel("Name").fill("Robin Vale")
  await you.getByLabel("Name").blur()
  await saved(page)
  await you.getByRole("button", { name: "Done" }).click()
  await expect(you).toBeHidden()
  await expect(corner).toContainText("Robin")
  // The same line opens it again from the page it leads to.
  await corner.click()
  await page.getByRole("button", { name: "Your name and color" }).click()
  await expect(you.getByLabel("Name")).toHaveValue("Robin Vale")
  await you.getByRole("button", { name: "Done" }).click()

  await corner.click()
  await page.getByRole("button", { name: "Studio settings" }).click()
  await expect(page.getByLabel("Studio name")).toBeVisible()
  await corner.click()
  await page.getByRole("button", { name: "Change password" }).click()
  await expect(page.getByRole("dialog", { name: "Change your password" })).toBeVisible()
})

test("invite a designer from a project, then put them on it and take them off", async ({ page, browser }) => {
  await studioWith(page)
  await page.goto("/")
  await build(page)
  const project = page.url()
  await page.getByRole("button", { name: "Add a designer" }).click()
  await page.getByRole("button", { name: "Invite someone new" }).click()
  const ask = page.getByRole("dialog", { name: "Who's joining?" })
  await ask.getByLabel("Name").fill("Lee Moss")
  await ask.getByRole("button", { name: "Make the invite" }).click()
  const lee = await outsider(browser, await takeLink(page))
  await lee.getByLabel("Email").fill(newEmail())
  await lee.getByLabel("Password").fill(PASSWORD)
  await lee.getByRole("button", { name: "Join the studio" }).click()
  await expect(lee.getByRole("button", { name: "You and your studio" })).toContainText("Lee")

  await page.goto(project)
  await page.getByRole("button", { name: "Add a designer" }).click()
  const box = page.getByRole("checkbox", { name: "Lee Moss" })
  await expect(box).not.toBeChecked()
  await box.click()
  await saved(page)
  await page.reload()
  await page.getByRole("button", { name: "Add a designer" }).click()
  await expect(box).toBeChecked()

  // Lee sees it, and can't invite people.
  await lee.goto(project)
  await lee.getByRole("button", { name: "Add a designer" }).click()
  await expect(lee.getByRole("checkbox", { name: "Lee Moss" })).toBeChecked()
  await expect(lee.getByRole("button", { name: "Invite someone new" })).toHaveCount(0)

  await box.click()
  await saved(page)
  await expect(box).not.toBeChecked()
})

test("a finished house moves out of the neighborhood and can come back", async ({ page }) => {
  await studioWith(page)
  await page.goto("/")
  await build(page)
  await page.getByRole("button", { name: "More about this project" }).click()
  await page.getByText("Move it out of the neighborhood").click()
  await expect(page.getByText("Hollis House moved out of the neighborhood")).toBeVisible()
  await expect(page.getByRole("link", { name: /Hollis House/ })).toHaveCount(0)
  await page.goto("/studio")
  await page.getByRole("listitem").filter({ hasText: "Hollis House" }).getByRole("button", { name: "Open" }).click()
  await page.getByRole("button", { name: "More about this project" }).click()
  await page.getByText("Bring it back").click()
  await saved(page)
  await page.goto("/")
  await expect(page.getByRole("link", { name: /Hollis House/ })).toBeVisible()
})
