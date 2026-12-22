// Story 12 in docs/acceptance.md: the demo studio's hundreds of orders, found and moved with a mouse and without one.
import { type ChildProcess, spawn } from "node:child_process"
import { mkdtempSync, rmSync } from "node:fs"
import { tmpdir } from "node:os"
import { join } from "node:path"
import { expect, type Page, test } from "@playwright/test"
import { look, saved } from "./bench.ts"

test.describe.configure({ mode: "serial" })
test.setTimeout(60_000)

const PORT = String(Number(process.env.E2E_PORT ?? "4300") + 1), HOME = `http://localhost:${PORT}`
let server: ChildProcess, folder: string

test.beforeAll(async () => {
  folder = mkdtempSync(join(tmpdir(), "coord-demo-"))
  const bin = process.env.COORD_BIN ?? join(import.meta.dirname, "../../target/debug/coord")
  server = spawn(bin, ["demo"], { env: { ...process.env, PORT, COORD_DATA: folder, COORD_QUIET: "1" }, stdio: "ignore" })
  await expect.poll(() => fetch(HOME).then((r) => r.ok, () => false), { timeout: 30_000 }).toBe(true)
})
test.afterAll(() => { server.kill(); rmSync(folder, { recursive: true, force: true }) })

test.beforeEach(async ({ page }) => {
  await saved(page)
  await page.goto(`${HOME}/`)
  await page.getByLabel("Email").fill("sam@example.com")
  await page.getByLabel("Password").fill("demo studio 2026")
  await page.getByRole("button", { name: "Sign in" }).click()
  await page.getByRole("link", { name: "Orders", exact: true }).click()
  await expect(page.locator(".col")).not.toHaveCount(0)
})

const chips = async (page: Page): Promise<number> => (await page.locator(".rail-chip .num").allTextContents()).reduce((sum, n) => sum + Number(n), 0)
/** How long the screen takes to change after something is done to it. */
async function timed(act: () => Promise<void>, seen: () => Promise<unknown>): Promise<number> {
  const from = Date.now()
  await act()
  await seen()
  return Date.now() - from
}

test("every order is there once, on the board and in the list", async ({ page }) => {
  const total = await chips(page)
  expect(total).toBeGreaterThan(300)
  await look(page, "10-board")
  for (;;) {
    const more = page.getByRole("button", { name: /^Show \d+ more$/ }).first()
    if (await more.count() === 0) break
    const before = await page.locator(".ocard").count()
    await more.click()
    await expect.poll(() => page.locator(".ocard").count()).toBeGreaterThan(before)
  }
  const cards = await page.locator(".ocard").evaluateAll((all) => all.map((c) => (c as HTMLElement).dataset.line))
  expect(cards.length).toBe(total)
  expect(new Set(cards).size).toBe(total)

  await page.getByRole("radio", { name: "List" }).or(page.getByRole("button", { name: "List" })).click()
  const rows = page.locator(".orders-list tbody tr"), pager = page.locator(".pager .num")
  let listed = 0
  for (let at = 1; ; at += 50) {
    await expect(pager).toHaveText(new RegExp(`^${at}–\\d+ of ${total}$`))
    await saved(page)
    listed += await rows.count()
    const next = page.getByRole("button", { name: "Next" })
    if (await next.isDisabled()) break
    await next.click()
  }
  expect(listed).toBe(total)
  await look(page, "10-list")
})

test("the ones in trouble are one press away, and the count is the number shown", async ({ page }) => {
  const press = page.getByRole("button", { name: /^Needs a look/ })
  const said = Number(await press.locator(".num").textContent())
  expect(said).toBeGreaterThan(0)
  await press.click()
  await expect.poll(() => chips(page)).toBe(said)
  await expect(press.locator(".num")).toHaveText(String(said))
  await look(page, "10-flagged")
  // Opening one and coming back finds the board as it was left.
  await page.locator(".ocard-link").first().click()
  await expect(page).toHaveURL(/\/po\//)
  await expect(page.getByRole("region", { name: "What's on it" })).toBeVisible()
  await page.goBack()
  await expect(press).toHaveAttribute("aria-pressed", "true")
  await expect.poll(() => chips(page)).toBe(said)
})

test("search, filters and moves answer at once", async ({ page }) => {
  const all = await chips(page), find = page.getByRole("searchbox")
  const name = (await page.locator(".ocard-name").first().textContent())!
  await timed(() => find.fill(name), () => expect.poll(() => chips(page), { intervals: [10] }).toBeLessThan(all))
  for (const seen of await page.locator(".ocard").allTextContents()) expect(seen).toContain(name)
  await find.press("Escape")
  await expect.poll(() => chips(page)).toBe(all)
  await find.fill("no such thing")
  await expect(page.getByText("Nothing matches")).toBeVisible()
  await page.getByRole("button", { name: "Show everything" }).click()
  await expect.poll(() => chips(page)).toBe(all)

  const slow = await page.evaluate(async () => {
    const took: Record<string, number> = {}
    for (const ask of ["view=board", "view=board&q=lamp", "view=board&flagged=1", "view=list&page=5"]) { const at = performance.now(); await (await fetch(`/api/board?${ask}`)).json(); took[ask] = performance.now() - at }
    return took
  })
  if (process.env.SHOTS) console.log(slow)
  for (const [ask, ms] of Object.entries(slow)) expect(ms, ask).toBeLessThan(100)

  // A move shows before the server has answered.
  await page.route("**/move", async (route) => { await new Promise((r) => setTimeout(r, 1_000)); await route.continue() })
  const card = page.locator('.col[aria-label^="Sent"] .ocard').first(), line = await card.getAttribute("data-line")
  await card.getByRole("button", { name: /^Move / }).click()
  const took = await timed(() => page.getByRole("dialog").getByRole("button", { name: "Acknowledged" }).click(), () => expect(page.locator(`.col[aria-label^="Acknowledged"] [data-line="${line}"]`)).toBeVisible())
  expect(took).toBeLessThan(700)
  await page.getByRole("button", { name: "Undo" }).click()
  await expect(page.locator(`.col[aria-label^="Sent"] [data-line="${line}"]`)).toBeVisible()
  expect(await chips(page)).toBe(all)
})

test("every column can be reached by wheel, by button and by keyboard", async ({ page }) => {
  const last = page.locator(".col").last(), first = page.locator(".col").first(), board = page.locator(".board")
  await expect(last).not.toBeInViewport({ ratio: 0.5 })
  await page.locator(".col-head").nth(1).hover()
  for (let n = 0; n < 12; n++) await page.mouse.wheel(0, 200)
  await expect(last).toBeInViewport({ ratio: 0.9 })
  await look(page, "10-far")
  await page.getByRole("navigation", { name: "Columns" }).getByRole("button", { name: /^To order/ }).click()
  await expect(first).toBeInViewport({ ratio: 0.9 })
  const right = page.getByRole("button", { name: "Scroll right" })
  for (let n = 0; n < 6 && await right.isEnabled(); n++) { await right.click(); await page.waitForTimeout(500) }
  await expect(last).toBeInViewport({ ratio: 0.9 })
  await page.getByRole("navigation", { name: "Columns" }).getByRole("button", { name: /^To order/ }).focus()
  await page.keyboard.press("Enter")
  await expect(first).toBeInViewport({ ratio: 0.9 })
  await expect(board).toBeVisible()
})
