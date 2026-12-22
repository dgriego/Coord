// What stays true of every screen, whatever changes on it: it fits a phone, everything on it has a
// name, nothing typed is cut off, and whatever opens can be closed from the keyboard.
import { expect, type Locator, type Page, test } from "@playwright/test"
import { newStudio } from "./studio.ts"

const PHONE = { width: 390, height: 844 }

async function post<T>(page: Page, path: string, data: object): Promise<T> {
  const res = await page.request.post(`/api${path}`, { headers: { "x-coord": "1" }, data })
  expect(res.ok(), `${path}: ${res.status()}`).toBe(true)
  return res.status() === 204 ? undefined as T : res.json() as Promise<T>
}
/** A studio with one of most things in it, and the address of every main screen. */
async function studio(page: Page): Promise<{ project: string; item: string; screens: string[] }> {
  await newStudio(page)
  const { id: project } = await post<{ id: string }>(page, "/projects", { name: "The Hillside House", client_name: "The Hollis-Abernathy family", client_email: "", address: "2418 Hillside Drive\nAustin, TX 78704", team: [], rooms: ["Living room", "Primary bedroom"] })
  const hub = await (await page.request.get(`/api/projects/${project}`)).json() as { rooms: { id: string }[] }
  const { id: item } = await post<{ id: string }>(page, `/projects/${project}/items`, {
    room_id: hub.rooms[0]!.id, name: "Tight-back sofa with a very long name, 96 in", specs: { "Frame style": "Tight back, track arm, no welt" }, components: [{ name: "Frame and upholstery labor", qty: 1000, unit: "ea", unit_cost: 541000, com: false, ship_to: "" }],
  })
  const proposal = await post<{ id: string }>(page, `/projects/${project}/proposals`, { item_ids: [item] })
  const schedule = await post<{ id: string }>(page, `/projects/${project}/schedules`, { name: "Lighting", prefix: "L" })
  return { project, item, screens: [
    "/", "/tasks", "/new", "/orders", `/item/${item}`, `/proposal/${proposal.id}`, `/schedule/${schedule.id}`,
    ...["", "/proposals", "/orders", "/schedules", "/time", "/billing", "/install"].map((t) => `/p/${project}${t}`), ...["", "/billing", "/team", "/contracts", "/types", "/vendors"].map((t) => `/settings${t}`),
  ] }
}
async function open(page: Page, to: string): Promise<void> {
  await page.goto(to)
  await expect(page.locator(".content")).not.toBeEmpty()
  await expect(page.locator(".skeleton")).toHaveCount(0)
}

test("no screen scrolls sideways on a phone", async ({ page }) => {
  await page.setViewportSize(PHONE)
  for (const to of (await studio(page)).screens) {
    await open(page, to)
    await expect.poll(() => page.evaluate(() => [document.documentElement, ...document.querySelectorAll(".content, .sheet-body")].filter((e) => e.scrollWidth > e.clientWidth).map((e) => e.className || e.tagName)), { message: to }).toEqual([])
  }
})

test("every button and field has a name", async ({ page }) => {
  for (const to of (await studio(page)).screens) {
    await open(page, to)
    // Asked again for a moment: a link back to the project has no words until the project is here.
    await expect.poll(() => page.evaluate(() => [...document.querySelectorAll<HTMLInputElement>("button, a, input, select, textarea")].filter((e) => e.checkVisibility()).filter((e) => {
      const label = [...(e.labels ?? [])].map((l) => l.firstElementChild === e ? l.innerText : l.textContent).join("")
      return !(e.ariaLabel || e.title || label.trim() || (e.matches("button, a") && e.textContent.trim()))
    }).map((e) => e.outerHTML.slice(0, 160))), { message: to }).toEqual([])
  }
})

test("a long answer wraps instead of being cut off", async ({ page }) => {
  await page.setViewportSize(PHONE)
  await page.goto(`/item/${(await studio(page)).item}`)
  for (const name of ["Item name", "Frame style", "Component name"]) {
    const field = page.getByLabel(name, { exact: true })
    await expect(field).toBeVisible()
    expect(await field.evaluate((e) => e.scrollWidth <= e.clientWidth && e.scrollHeight <= e.clientHeight + 1), name).toBe(true)
  }
})

test("a name can't be emptied by accident", async ({ page }) => {
  await page.goto(`/item/${(await studio(page)).item}`)
  const name = page.getByLabel("Item name")
  await name.fill("")
  await name.press("Enter")
  await expect(name).toHaveValue("Tight-back sofa with a very long name, 96 in")
})

test("taking down two notes says so once, and both can come back", async ({ page }) => {
  const { project } = await studio(page)
  for (const text of ["Gate code 4471", "No chrome anywhere"]) await post(page, `/projects/${project}/notes`, { text })
  await page.goto(`/p/${project}`)
  for (const left of [1, 0]) {
    await page.getByRole("button", { name: "Take this note down" }).first().click()
    await expect(page.getByRole("button", { name: "Take this note down" })).toHaveCount(left)
  }
  const undo = page.getByRole("button", { name: "Undo" })
  await expect(undo).toHaveCount(1)
  await undo.click()
  await undo.click()
  await expect(page.getByText("Gate code 4471")).toBeVisible()
  await expect(page.getByText("No chrome anywhere")).toBeVisible()
})

test("nothing keeps moving for someone who asked for less motion", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" })
  const { project } = await studio(page)
  await page.route("**/api/projects/*", () => {}) // Never answered, so the page stays on its loading blocks.
  await page.goto(`/p/${project}`)
  await expect(page.locator(".skeleton").first()).toBeVisible()
  await expect.poll(() => page.evaluate(() => document.getAnimations().filter((a) => a.playState === "running").length)).toBe(0)
})

test("whatever opens keeps the keyboard inside, and Escape closes it", async ({ page }) => {
  const { project, item } = await studio(page)
  const holds = async (box: Locator): Promise<void> => {
    await expect(box).toBeVisible()
    for (let i = 0; i < 40; i++) {
      await page.keyboard.press("Tab")
      // The browser's own buttons sit between the last thing in a dialog and the first.
      expect(await box.evaluate((e) => e.contains(document.activeElement) || document.activeElement === document.body)).toBe(true)
    }
    await page.keyboard.press("Escape")
    await expect(box).toBeHidden()
  }
  await page.goto(`/p/${project}`)
  await page.getByRole("button", { name: /^Jump to/ }).click()
  await holds(page.getByRole("dialog", { name: "Jump to anything" }))
  await page.getByRole("button", { name: "All projects" }).click()
  await holds(page.getByRole("dialog", { name: "All projects" }))
  await page.getByRole("button", { name: "More about this project" }).click()
  await page.getByRole("menuitem", { name: "Edit details" }).click()
  await holds(page.getByRole("dialog", { name: "Project details" }))
  await page.locator(`a[href="/item/${item}"]`).click()
  await holds(page.getByRole("dialog", { name: /Tight-back sofa/ }))
  await expect(page).toHaveURL(new RegExp(`/p/${project}$`))
})
