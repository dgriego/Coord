// Story 8 in docs/acceptance.md: my junior runs the orders, not the margins. Also joining and leaving a studio.
import { type Browser, expect, type Page, test } from "@playwright/test"
import { addPiece, clothPhoto, look, outsider, pdfText, projectFor, recordPayment, saved, sign, studioWith, takeLink, type } from "./bench.ts"
import { sendOrder } from "./days.ts"
import { newEmail, newStudio, PASSWORD } from "./studio.ts"

test.setTimeout(120_000)
// Starts counting requests before anything loads.
test.beforeEach(({ page }) => saved(page))

async function invite(page: Page, name: string): Promise<string> {
  await page.goto("/settings/team")
  await page.getByRole("button", { name: "Invite someone" }).click()
  const ask = page.getByRole("dialog", { name: "Who's joining?" })
  await ask.getByLabel("Name").fill(name)
  await ask.getByLabel("What they do").fill("Design assistant")
  await expect(ask.getByRole("switch", { name: "Sees costs" })).not.toBeChecked()
  await ask.getByRole("button", { name: "Make the invite" }).click()
  return takeLink(page)
}
async function join(browser: Browser, link: string): Promise<Page> {
  const page = await outsider(browser, link)
  await page.getByLabel("Email").fill(newEmail())
  await page.getByLabel("Password").fill(PASSWORD)
  await page.getByRole("button", { name: "Join the studio" }).click()
  await expect(page.getByRole("heading", { name: /Lee/ })).toBeVisible()
  return page
}

// What the studio pays and makes: each cost, each line of cost, the item's cost, and what's left over.
const SECRETS = [213_741, 6107, 73_284, 287_025, 100_459, 48_913, 17_120]
const said = (cents: number): string => (cents / 100).toLocaleString("en-US", { minimumFractionDigits: 2 })
const WORDS = new RegExp(["markup", "margin", "you make", "it costs", "cost each", ...SECRETS.map((s) => said(s).replace(".", "\\."))].join("|"), "i")

/** Every hidden thing in an answer from the server, by where it was. */
function leaks(value: unknown, at: string): string[] {
  if (typeof value === "number") return SECRETS.includes(value) ? [`${at} = ${value}`] : []
  if (typeof value === "string") return SECRETS.some((s) => value.includes(said(s))) ? [`${at} = ${value}`] : []
  if (value === null || typeof value !== "object") return []
  return Object.entries(value).flatMap(([k, v]) => /cost|markup|margin|pricing/.test(k) && k !== "sees_costs" && v !== null ? [`${at}.${k} = ${JSON.stringify(v)}`] : leaks(v, `${at}.${k}`))
}
/** Reads everything the server tells this person, as their network panel would show it. */
function listen(page: Page): { found: string[]; heard: () => number } {
  const found: string[] = []
  let heard = 0
  page.on("response", async (r) => {
    if (!r.url().includes("/api/") || !r.headers()["content-type"]?.includes("json")) return
    const body: unknown = await r.json().catch(() => null)
    heard++
    found.push(...leaks(body, new URL(r.url()).pathname))
  })
  return { found, heard: () => heard }
}
/** Opens a page the way an address copied from the owner would. */
async function visit(page: Page, address: string): Promise<void> {
  await page.goto(address)
  await expect(page.locator("main").locator("h1, h2, h3, input").first()).toBeAttached()
  await saved(page)
  await expect(page.locator("body"), address).not.toContainText(WORDS)
  await expect(page.locator("body"), address).not.toContainText(/NaN|undefined|null/)
}
const costEach = (page: Page, part: string) => page.locator(".part").filter({ has: page.getByLabel(`Remove ${part}`) }).getByLabel("Cost each")

test("my junior runs the orders, not the margins", async ({ page, browser }) => {
  await studioWith(page)
  const project = await projectFor(page, "Cedar Flat", { first: "1500" })
  await addPiece(page, "Living room", "Alder sofa", { parts: [
    { name: "Alder frame", from: "Oak & Tow Workroom", cost: "2137.41" },
    { name: "Wren linen", from: "Harbor Mill", cost: "61.07", qty: "12", unit: "yd", shipTo: "Oak & Tow Workroom, 8 Mill Road" },
  ] })
  await addPiece(page, "Living room", "Brass floor lamp", { parts: [{ name: "Lamp", from: "Bright Room Lighting", cost: "489.13" }] })
  await page.getByRole("button", { name: "Make a proposal" }).click()
  await page.getByRole("button", { name: "Make the proposal" }).click()
  await page.getByRole("button", { name: /^Send to/ }).click()
  const proposal = page.url(), client = await outsider(browser, await takeLink(page))
  for (const left of [1, 0]) {
    await client.getByRole("button", { name: "Yes", exact: true }).first().click()
    await expect(client.getByRole("button", { name: "Yes", exact: true })).toHaveCount(left)
  }
  await sign(client)
  await page.reload()
  await recordPayment(page, null, "Check 88")
  await page.goto(project)
  await addPiece(page, "Living room", "Wool rug", { parts: [{ name: "Rug", from: "Fieldstone Rugs", cost: "2137.41" }] })
  await page.goto(`${project}/schedules`)
  await page.getByRole("button", { name: "Lighting" }).click()
  await expect(page.getByLabel("Add a line")).toBeVisible()
  const schedule = page.url()

  const orders: string[] = []
  for (const vendor of ["Oak & Tow Workroom", "Harbor Mill", "Bright Room Lighting"]) {
    const link = await sendOrder(page, project, vendor)
    orders.push(page.url())
    if (vendor !== "Harbor Mill") continue
    const mill = await outsider(browser, link)
    await mill.locator(".work-card", { hasText: "cutting" }).locator("input[type=file]").setInputFiles(clothPhoto("cutting.png", [212, 200, 176]))
    await expect(mill.getByText("Cutting sent")).toBeVisible()
  }

  const lee = await join(browser, await invite(page, "Lee Moss")), net = listen(lee)
  await lee.goto("/")
  await look(lee, "8-daybook")
  const places = ["", "/proposals", "/orders", "/schedules", "/time", "/billing", "/install"].map((tab) => project + tab)
  const settings = ["studio", "billing", "team", "contracts", "types", "vendors"].map((s) => `/settings/${s}`)
  for (const address of ["/", "/tasks", "/orders", "/new", ...places, ...settings, ...orders, proposal, schedule]) await visit(lee, address)
  await lee.goto(orders[0]!)
  await look(lee, "8-order")

  // Nothing they could copy, download or search for gives it away either.
  const id = (address: string): string => address.split("/").at(-1)!
  for (const o of orders) expect((await lee.request.get(`/api/pos/${id(o)}/pdf`)).status()).toBe(403)
  expect(await pdfText(lee, `/api/proposals/${id(proposal)}/pdf`)).not.toMatch(WORDS)
  expect(await pdfText(lee, `/api/schedules/${id(schedule)}/pdf`)).not.toMatch(WORDS)
  for (const word of ["Alder", "Bright", "CEDA", "2,137"]) {
    await lee.keyboard.press("Control+k")
    await lee.getByRole("dialog").locator("input").fill(word)
    await saved(lee)
    await expect(lee.getByRole("dialog")).not.toContainText(WORDS)
    await lee.keyboard.press("Escape")
  }

  // And Lee can do the work.
  await lee.goto("/")
  await lee.getByRole("button", { name: "Approve the cutting" }).click()
  await saved(lee)
  await lee.goto(project)
  await lee.getByRole("button", { name: "Add something to Living room" }).click()
  await lee.getByLabel(/^Name something for Living room/).fill("Side table")
  await lee.keyboard.press("Enter")
  await saved(lee)
  await expect(lee.getByRole("link", { name: "Side table" })).toBeVisible()
  await lee.getByRole("link", { name: "Wool rug" }).click()
  const sheet = lee.getByRole("dialog", { name: "Wool rug" })
  await expect(sheet.getByText("The client pays")).toBeVisible()
  await type(sheet, "Component name", "Wool rug, bound")
  await type(sheet, "Unit", "each")
  await type(sheet, "How many", "2")
  await look(lee, "8-item")
  await expect(sheet).not.toContainText(WORDS)
  await saved(lee)

  await lee.goto("/orders")
  await lee.getByRole("button", { name: "Move Brass floor lamp" }).or(lee.getByRole("button", { name: "Move Lamp" })).click()
  await lee.getByRole("dialog", { name: "Move to" }).getByRole("button", { name: "Shipped" }).click()
  await expect(lee.getByText("Moved to Shipped")).toBeVisible()
  await saved(lee)
  await lee.goto(orders[2]!)
  await lee.getByRole("button", { name: "It's here" }).click()
  await lee.getByRole("dialog").getByRole("button", { name: "Mark as here" }).click()
  await expect(lee.getByRole("dialog")).toBeHidden()
  await saved(lee)
  expect(net.heard()).toBeGreaterThan(60)
  expect(net.found).toEqual([])

  // The owner finds every cost as it was.
  await page.goto(project)
  await expect(page.getByRole("link", { name: "Side table" })).toBeVisible()
  await page.getByRole("link", { name: "Wool rug" }).click()
  await expect(costEach(page, "Wool rug, bound")).toHaveValue("$2,137.41")
  await expect(page.locator(".price-how").getByLabel("Markup")).toHaveValue("35%")
  await page.goto(project)
  await page.getByRole("link", { name: "Alder sofa" }).click()
  await expect(page.getByRole("dialog", { name: "Alder sofa" }).locator(".sums")).toContainText("$2,870.25")
  await expect(page.getByRole("dialog", { name: "Alder sofa" })).toContainText("You approved the cutting")
})

test("an invite works once, and someone removed is out at once", async ({ page, browser }) => {
  await newStudio(page)
  const link = await invite(page, "Lee Moss")
  await expect(page.getByText("Lee Moss")).toBeVisible()
  await expect(page.getByRole("button", { name: "Copy link" })).toHaveCount(0)
  const lee = await join(browser, link)
  await expect(lee.getByRole("button", { name: "Invite someone" })).toHaveCount(0)
  await lee.goto("/tasks")
  await lee.getByLabel("Add a task").fill("Order brass samples")
  await lee.keyboard.press("Enter")
  await expect(lee.getByText("Order brass samples")).toBeVisible()

  const second = await outsider(browser, link)
  await expect(second.getByRole("heading", { name: "This invite is used up" })).toBeVisible()
  const cancelled = await invite(page, "Noor Ali")
  await page.getByRole("button", { name: "Cancel Noor Ali's invite" }).click()
  await expect(page.getByText("Invite cancelled")).toBeVisible()
  await expect((await outsider(browser, cancelled)).getByText("Ask for a new one")).toBeVisible()

  await page.getByRole("button", { name: /Lee Moss/ }).click()
  await page.getByRole("button", { name: "Remove from the studio" }).click()
  await page.getByRole("dialog", { name: "Remove Lee Moss?" }).getByRole("button", { name: "Remove" }).click()
  await expect(page.getByText("Lee Moss")).toHaveCount(0)
  await lee.getByRole("link", { name: "Orders" }).click()
  await expect(lee.getByRole("heading", { name: "Welcome back" })).toBeVisible()
  await page.goto("/tasks")
  await expect(page.getByText("Order brass samples")).toBeVisible()
  await look(page, "team-removed")
})
