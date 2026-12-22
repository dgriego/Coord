// What every story starts with: a fresh studio, made through the screens.
import { expect, type Page } from "@playwright/test"

export const PASSWORD = "a long enough password"
export const newEmail = (): string => `qa-${crypto.randomUUID()}@example.com`

/** Signs up. Returns the owner's email. */
export async function newStudio(page: Page, name = "Rivera & Park"): Promise<string> {
  const email = newEmail()
  await page.goto("/?new")
  await page.getByLabel("Studio name").fill(name)
  await page.getByLabel("Your name").fill("Sam Rivera")
  await page.getByLabel("Email").fill(email)
  await page.getByLabel("Password").fill(PASSWORD)
  await page.keyboard.press("Enter")
  await expect(page.getByRole("heading", { name: /Sam/ })).toBeVisible()
  return email
}
