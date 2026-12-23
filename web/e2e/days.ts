// Letting days pass, and the few steps the everyday stories share.
import { join } from "node:path"
import { DatabaseSync } from "node:sqlite"
import { expect, type Page } from "@playwright/test"
import { saved, takeLink } from "./bench.ts"

const DAY = 86_400
const open = (path: string): DatabaseSync => {
  const db = new DatabaseSync(join(process.env.E2E_DATA!, path))
  db.exec("PRAGMA busy_timeout = 5000")
  return db
}

function studioOf(owner: string): DatabaseSync {
  const control = open("control.db")
  const { studio_id } = control.prepare("SELECT studio_id FROM users WHERE email = ?").get(owner) as { studio_id: string }
  control.close()
  return open(`studios/${studio_id}/studio.db`)
}

/** Makes the timer that's on now one that was started a while ago. */
export function timerRan(owner: string, secs: number): void {
  const db = studioOf(owner)
  db.exec(`UPDATE timers SET started = started - ${secs}`)
  db.close()
}

/** Moves everything that ever happened in this studio, and every date in it, back by some days. */
export function daysPass(owner: string, days: number): void {
  const db = studioOf(owner)
  for (const { name: table } of db.prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'").all() as { name: string }[]) {
    for (const { name, type } of db.prepare(`PRAGMA table_info("${table}")`).all() as { name: string; type: string }[]) {
      // A moment is a number of seconds; nothing else in a test studio is that large.
      if (type === "INTEGER") db.exec(`UPDATE "${table}" SET "${name}" = "${name}" - ${days * DAY} WHERE "${name}" BETWEEN 1600000000 AND 2500000000`)
      if (type === "TEXT") db.exec(`UPDATE "${table}" SET "${name}" = date("${name}", '-${days} days') WHERE "${name}" GLOB '20[0-9][0-9]-[01][0-9]-[0-3][0-9]'`)
    }
  }
  db.close()
}

/** A day next month, the way a date field takes it and the way people say it. */
export function nextMonth(day: number): { day: string; long: string; short: string } {
  const now = new Date(), d = new Date(now.getFullYear(), now.getMonth() + 1, day, 12)
  const iso = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(day).padStart(2, "0")}`
  return { day: iso, long: d.toLocaleDateString("en-US", { month: "long", day: "numeric" }), short: d.toLocaleDateString("en-US", { month: "short", day: "numeric" }) }
}

/** Marks a piece as paid for some other way, so it can be ordered. */
export async function okToOrder(page: Page, name: string): Promise<void> {
  await page.getByRole("link", { name }).click()
  const sheet = page.getByRole("dialog", { name })
  await sheet.getByRole("button", { name: /OK to order/ }).click()
  await saved(page)
  await page.keyboard.press("Escape")
  await expect(sheet).toBeHidden()
}

/** Opens a piece and types what the client pays for it. */
export async function setPrice(page: Page, name: string, price: string): Promise<void> {
  await page.getByRole("link", { name }).click()
  const sheet = page.getByRole("dialog", { name })
  await sheet.getByRole("button", { name: "Set price" }).click()
  await saved(page)
  await sheet.getByRole("textbox", { name: "Price" }).fill(price)
  await page.keyboard.press("Enter")
  await saved(page)
  await page.keyboard.press("Escape")
  await expect(sheet).toBeHidden()
}

/** Writes the orders that are ready, sends the one for this vendor, and returns the vendor's link. */
export async function sendOrder(page: Page, project: string, vendor: string): Promise<string> {
  await page.goto(`${project}/orders`)
  const make = page.getByRole("button", { name: /^Make \d+ order/ }), send = page.getByRole("button", { name: `Send to ${vendor}` })
  const row = page.getByRole("link", { name: new RegExp(vendor) })
  await expect(make.or(row).first()).toBeVisible()
  if (await make.isVisible()) await make.click()
  await expect(send.or(row).first()).toBeVisible()
  if (await row.isVisible()) await row.click()
  await send.click()
  return takeLink(page)
}
