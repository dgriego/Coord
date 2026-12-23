// The parts of a story that most money and order stories share, done through the screens.
import { mkdirSync } from "node:fs"
import { crc32, deflateSync } from "node:zlib"
import { type Browser, devices, expect, type Locator, type Page, type Request } from "@playwright/test"
import { getDocument } from "pdfjs-dist/legacy/build/pdf.mjs"
import { newStudio } from "./studio.ts"

export type Billing = "They buy hours up front" | "You hold a payment to the end" | "You charge a flat fee" | "You just bill your hours"

const busy = new WeakMap<Page, { now: Set<Request>; at: number }>()
/** Knows what's on its way to the server, so `saved` can wait for it. */
function watch(page: Page): void {
  const line = { now: new Set<Request>(), at: 0 }
  const over = (r: Request): void => {
    // Leaving a page drops what it was still asking for, and the browser doesn't always say so.
    if (r.isNavigationRequest()) line.now.clear()
    if (line.now.delete(r)) line.at = Date.now()
  }
  page.on("request", (r) => {
    if (r.url().includes("/api/")) line.now.add(r)
  }).on("requestfinished", over).on("requestfailed", over)
  busy.set(page, line)
}
/** Waits until everything typed so far has been saved and shown again. */
export async function saved(page: Page): Promise<void> {
  if (!busy.has(page)) watch(page)
  const line = busy.get(page)!
  await page.waitForTimeout(40)
  await expect.poll(() => line.now.size > 0 ? [...line.now].map((r) => `${r.method()} ${new URL(r.url()).pathname}`) : Date.now() - line.at > 40, { intervals: [20], message: "still on its way" }).toBe(true)
}

/** A labelled field that saves when you leave it. */
export async function type(box: Page | Locator, label: string | RegExp, value: string): Promise<void> {
  const page = "goto" in box ? box : box.page()
  const field = box.getByLabel(label, { exact: true }).and(box.locator("input, textarea"))
  // A field that just appeared needs a moment, the way it gets one from a person.
  await field.click()
  await page.waitForTimeout(40)
  await field.fill(value)
  await field.blur()
  await saved(page)
}

/** The studio in every story: sales tax 8.25%, markup 35%, time in quarter hours. */
export async function studioWith(page: Page, billing: Billing = "They buy hours up front"): Promise<string> {
  watch(page)
  const email = await newStudio(page)
  await page.goto("/settings/billing")
  await page.getByRole("radio", { name: billing }).click()
  await type(page, "Sales tax", "8.25%")
  await type(page, /^Markup on new pieces/, "35%")
  await page.getByLabel("Round time").selectOption("Up to 15 minutes")
  await type(page, /^How clients pay you/, "Check to Rivera & Park, or Zelle to pay@rivera.example")
  await saved(page)
  return email
}

type Start = { client?: string; rooms?: string[]; first?: string | null; rate?: string }
/** A project that's signed, paid for or waived, and has its rate. Leaves you on its overview. */
export async function projectFor(page: Page, name: string, { client = "The Hollis family", rooms = ["Living room"], first = null, rate = "150" }: Start = {}): Promise<string> {
  await page.goto("/new")
  await page.getByLabel("Project name").fill(name)
  await page.getByLabel("Who's it for?").fill(client)
  for (const room of rooms) await page.getByRole("button", { name: room, exact: true }).click()
  await page.getByRole("button", { name: "Start the project" }).click()
  await page.getByRole("button", { name: "Signed somewhere else" }).click()
  await page.getByRole("button", { name: "Yes, it's signed" }).click()
  const go = page.getByRole("dialog", { name: `${name} is a go` })
  if (first === null) {
    // A studio that never asks for a first payment goes straight on.
    const skip = page.getByRole("button", { name: "Skip it for this client" })
    await expect(skip.or(go)).toBeVisible()
    if (await skip.isVisible()) await skip.click()
  } else {
    await type(page, /for this client$/, first)
    await page.getByRole("button", { name: "It came in" }).click()
    await page.getByRole("dialog").getByRole("button", { name: "Record it" }).click()
  }
  await type(go, "Hourly rate", rate)
  await go.getByRole("button", { name: "Let's begin" }).click()
  await expect(go).toBeHidden()
  await expect(page.getByRole("heading", { name: "Rooms" })).toBeVisible()
  return new URL(page.url()).pathname
}

type Part = { name: string; from: string; cost: string; qty?: string; unit?: string; shipTo?: string }
type Piece = { price?: string; freight?: string; parts: Part[] }
/** Names something in a room, opens it, and fills in what it's made of and what it costs. */
export async function addPiece(page: Page, room: string, name: string, { price, freight, parts }: Piece): Promise<void> {
  await page.getByRole("button", { name: `Add something to ${room}` }).click()
  await page.getByLabel(`Name something for ${room}, or paste a link`).fill(name)
  await page.keyboard.press("Enter")
  await saved(page)
  await page.getByRole("link", { name }).click()
  const sheet = page.getByRole("dialog", { name })
  for (const p of parts) await addPart(sheet, p)
  if (price) {
    await sheet.getByRole("button", { name: "Set price" }).click()
    await saved(page)
    await type(sheet, "Price", price)
  }
  if (freight) await type(sheet, "Estimate", freight)
  await saved(page)
  await page.keyboard.press("Escape")
  await expect(sheet).toBeHidden()
}

async function addPart(sheet: Locator, p: Part): Promise<void> {
  const page = sheet.page(), parts = sheet.locator(".part"), n = await parts.count()
  await sheet.getByLabel("Add component", { exact: true }).fill(p.name)
  await page.keyboard.press("Enter")
  const part = parts.nth(n)
  await expect(part).toBeVisible()
  await part.getByRole("combobox", { name: "Vendor" }).fill(p.from)
  await page.getByRole("option", { name: p.from }).click()
  await expect(part.getByRole("combobox", { name: "Vendor" })).toHaveValue(p.from)
  await saved(page)
  if (p.qty) await type(part, "Quantity", p.qty)
  if (p.unit) await type(part, "Unit", p.unit)
  await type(part, "Cost each", p.cost)
  if (p.shipTo) {
    await part.getByRole("switch", { name: /COM/ }).click()
    await type(part, "Ship to", p.shipTo)
  }
  await saved(page)
}

/** Picks everything the client hasn't seen, sends it, and returns the client's link. */
export async function propose(page: Page): Promise<string> {
  await page.getByRole("button", { name: "Make a proposal" }).click()
  await page.getByRole("button", { name: "Make the proposal" }).click()
  await page.getByRole("button", { name: /^Send to/ }).click()
  return takeLink(page)
}

/** Reads the private link out of the message that's ready to send, and closes it. */
export async function takeLink(page: Page): Promise<string> {
  const message = await page.getByRole("textbox", { name: "Message" }).inputValue()
  await page.getByRole("dialog").getByRole("button", { name: "Close" }).click()
  return /http\S+$/.exec(message)![0]
}

/** Someone outside the studio: their own browser, no cookies, no account. */
export async function outsider(browser: Browser, link: string, phone = false): Promise<Page> {
  const { defaultBrowserType: _, ...iphone } = devices["iPhone 13"]
  const context = await browser.newContext(phone ? iphone : {})
  const page = await context.newPage()
  watch(page)
  await page.goto(link)
  return page
}

export async function sign(client: Page, name = "Morgan Hollis"): Promise<void> {
  await client.getByLabel("Type your full name to sign").fill(name)
  await client.getByRole("button", { name: "Sign and approve" }).click()
  await expect(client.getByText("Signed. Thank you.")).toBeVisible()
}

export async function recordPayment(page: Page, amount: string | null, how: string): Promise<void> {
  await page.getByRole("button", { name: "Record a payment" }).click()
  const ask = page.getByRole("dialog", { name: /^Payment for/ })
  if (amount !== null) await type(ask, "How much came in", amount)
  await ask.getByLabel("How they paid").fill(how)
  await ask.getByRole("button", { name: "Record it" }).click()
  await expect(ask).toBeHidden()
}

/** One line of a small table of totals, such as "Sales tax" and its amount. */
export const amount = (box: Page | Locator, label: string): Locator => box.locator("dl > div").filter({ hasText: label }).locator("dd")

/** Every word on a PDF, the way whoever opens it reads it. */
export async function pdfText(page: Page, address: string): Promise<string> {
  const reply = await page.request.get(address)
  expect(reply.status()).toBe(200)
  const pdf = await getDocument({ data: new Uint8Array(await reply.body()), verbosity: 0 }).promise
  let text = ""
  for (let n = 1; n <= pdf.numPages; n++) text += `${(await (await pdf.getPage(n)).getTextContent()).items.map((i) => ("str" in i ? i.str : "")).join(" ")} `
  return text.replace(/\s+/g, " ")
}

/** Keeps a picture of the screen when SHOTS names a folder. */
export async function look(page: Page, name: string): Promise<void> {
  const folder = process.env.SHOTS
  if (!folder) return
  mkdirSync(folder, { recursive: true })
  await page.waitForTimeout(400)
  await page.screenshot({ path: `${folder}/${name}.png`, fullPage: true })
}

/** A photo of plain cloth in one color. */
export function clothPhoto(name: string, [r, g, b]: [number, number, number], size = 240): { name: string; mimeType: string; buffer: Buffer } {
  const row = Buffer.concat([Buffer.from([0]), Buffer.from(Array.from({ length: size }, () => [r, g, b]).flat())])
  const chunk = (kind: string, data: Buffer): Buffer => {
    const body = Buffer.concat([Buffer.from(kind), data]), length = Buffer.alloc(4), check = Buffer.alloc(4)
    length.writeUInt32BE(data.length)
    check.writeUInt32BE(crc32(body))
    return Buffer.concat([length, body, check])
  }
  const head = Buffer.alloc(13)
  head.writeUInt32BE(size, 0)
  head.writeUInt32BE(size, 4)
  head.set([8, 2], 8)
  const buffer = Buffer.concat([Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]), chunk("IHDR", head), chunk("IDAT", deflateSync(Buffer.concat(Array(size).fill(row)))), chunk("IEND", Buffer.alloc(0))])
  return { name, mimeType: "image/png", buffer }
}
