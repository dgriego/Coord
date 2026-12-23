// A designer's week in the house look: draw a house, fill a room, get a yes, order, receive, put it in place.
import { expect, type Page, test } from "@playwright/test"
import { addPiece, amount, clothPhoto, outsider, saved, studioWith } from "../bench.ts"
import { build } from "./house.ts"

test.setTimeout(90_000)

const say = async (page: Page, words: string): Promise<void> => {
  await page.getByLabel("Say it").fill(words)
  await page.keyboard.press("Enter")
  await saved(page)
}
const room = (page: Page, name: string) => page.getByRole("region", { name, exact: true })
const piece = (page: Page, name: string) => page.getByRole("link", { name: new RegExp(name) })
const linkIn = async (page: Page, to: string): Promise<string> => /http\S+/.exec(await page.getByRole("textbox", { name: `Message for ${to}` }).inputValue())![0]

test("one sofa, from a word to a place in the room", async ({ page, browser }) => {
  await studioWith(page)
  await page.goto("/")
  await build(page)

  await addPiece(page, "Living room", "Alder sofa", { freight: "650", parts: [{ name: "Alder frame", from: "Oak & Tow Workroom", cost: "4000" }] })
  // Marked up 35% without being asked.
  await expect(piece(page, "Alder sofa")).toContainText("$5,400.00")
  await piece(page, "Alder sofa").click()
  await page.getByRole("button", { name: "Ask the Hollis family" }).click()
  const client = await outsider(browser, await linkIn(page, "the Hollis family"), true)
  await expect(client.getByRole("heading", { name: "Alder sofa" })).toBeVisible()
  await expect(client.getByText(/Oak & Tow|4,000/)).toHaveCount(0)
  await client.getByRole("button", { name: "Yes", exact: true }).click()
  await expect(amount(client, "Sales tax")).toHaveText("$499.13")
  await expect(amount(client, "Your total")).toHaveText("$6,549.13")
  await client.getByLabel("Type your full name to sign").fill("Morgan Hollis")
  await client.getByRole("button", { name: "Sign and approve" }).click()
  await expect(client.getByText("Signed. Thank you.")).toBeVisible()
  await expect(client.getByRole("region", { name: "Alder sofa" })).toContainText("$6,549.13")

  // Nothing is ordered with the studio's own money.
  await page.goto("/")
  await expect(page.getByRole("heading", { name: /signed proposal/ })).toBeVisible()
  await page.getByRole("button", { name: /paid|payment/i }).first().click()
  await page.getByRole("button", { name: /Record|Save|Yes/ }).first().click()
  await saved(page)
  await page.getByRole("link", { name: /Hollis House/ }).click()
  await page.getByRole("button", { name: /^Yes 1/ }).click()
  await page.getByRole("button", { name: "Write the orders" }).click()
  await page.getByRole("button", { name: "Send this order" }).click()
  const vendor = await outsider(browser, await linkIn(page, "Oak & Tow Workroom"))
  await expect(vendor.getByText("Alder frame")).toBeVisible()
  await expect(vendor.getByText(/Hollis family|5,400/)).toHaveCount(0)

  await page.getByRole("button", { name: /^On the way/ }).click()
  await page.getByRole("checkbox", { name: "Alder sofa" }).check()
  await page.getByRole("button", { name: "1 piece arrived" }).click()
  await saved(page)
  await page.getByRole("button", { name: /^Here/ }).click()
  await page.getByRole("button", { name: "It's all in place" }).click()
  await saved(page)
  await page.getByRole("button", { name: "Rooms", exact: true }).click()
  await expect(piece(page, "Alder sofa")).toContainText("Installed")

  await client.reload()
  await expect(client.getByText("Everything is home. Enjoy it.")).toBeVisible()
})

test("a room pasted from a spreadsheet, then put in order", async ({ page }) => {
  await studioWith(page)
  await page.goto("/")
  await build(page, ["Living room", "Kitchen"])
  await say(page, "Linen sofa\t1\t$5,400.00\nTable lamp\t2\t$320.00\nWool rug, 9 × 12\t1\t$3,562.50")
  const living = room(page, "Living room"), kitchen = room(page, "Kitchen"), names = (r: typeof living) => r.locator(".thing-name")
  await expect(names(living)).toHaveText(["Linen sofa", "Table lamp × 2", "Wool rug, 9 × 12"])
  // A list holds what they cost you, so the price has your markup on it.
  await expect(piece(page, "Wool rug, 9 × 12")).toContainText("$4,809.38")

  // Within a room, then to another one.
  await piece(page, "Wool rug").dragTo(piece(page, "Linen sofa"), { targetPosition: { x: 10, y: 40 } })
  await saved(page)
  await expect(names(living)).toHaveText(["Wool rug, 9 × 12", "Linen sofa", "Table lamp × 2"])
  await piece(page, "Table lamp").dragTo(kitchen.getByRole("button", { name: "Add something to Kitchen" }))
  await saved(page)
  await page.reload()
  await expect(names(living)).toHaveText(["Wool rug, 9 × 12", "Linen sofa"])
  await expect(names(kitchen)).toHaveText(["Table lamp × 2"])

  // A budget speaks up when the room goes over it.
  await living.getByRole("button", { name: /planned/ }).click()
  await page.getByLabel("Budget for this room").fill("10000")
  await page.keyboard.press("Enter")
  await expect(living.getByText("over the $10,000.00 budget")).toBeVisible()
})

test("a pendant answers its own questions, with a photo and a copy", async ({ page }) => {
  await studioWith(page)
  await page.goto("/")
  await build(page)
  await page.getByRole("button", { name: "Add something to Living room" }).click()
  await page.keyboard.type("Glass pendant")
  await page.keyboard.press("Enter")
  await saved(page)
  await piece(page, "Glass pendant").click()
  const sheet = page.getByRole("dialog", { name: "Glass pendant" })
  await expect(sheet.getByText("Give it a price, then you can ask the Hollis family.")).toBeVisible()
  await expect(sheet.getByRole("button", { name: "It arrived damaged" })).toHaveCount(0)
  // Made once, then every pendant asks the same things.
  await sheet.getByRole("combobox", { name: /^Type/ }).selectOption("New type…")
  await sheet.getByPlaceholder("Table lamp").fill("Pendant")
  await sheet.getByPlaceholder("Bulb, shade, cord color").fill("Bulb, Drop length")
  await sheet.getByRole("button", { name: "Make the type" }).click()
  await expect(sheet.getByLabel("Drop length", { exact: true })).toBeVisible()
  await saved(page)
  await sheet.getByLabel("Bulb", { exact: true }).fill("E26, warm white")
  await sheet.getByLabel("Bulb", { exact: true }).blur()
  await saved(page)
  await sheet.getByRole("button", { name: "Change the photo or color" }).click()
  await sheet.locator("input[type=file]").first().setInputFiles(clothPhoto("glass.png", [160, 120, 80]))
  await expect(sheet.locator(".photo img")).toBeVisible()
  await sheet.getByRole("button", { name: "Make a copy" }).click()
  await expect(sheet).toBeHidden()
  await expect(piece(page, "Glass pendant")).toHaveCount(2)
  await page.reload()
  await expect(piece(page, "Glass pendant")).toHaveCount(2)
  await piece(page, "Glass pendant").last().click()
  await expect(sheet.getByLabel("Bulb", { exact: true })).toHaveValue("E26, warm white")
})

test("the keyboard finds a room, adds to it, and goes home", async ({ page }) => {
  await studioWith(page)
  await page.goto("/")
  await build(page, ["Living room", "Kitchen"])
  await page.getByRole("button", { name: /^Kitchen, 0 pieces/ }).focus()
  await page.keyboard.press("Enter")
  await expect(room(page, "Kitchen")).toBeInViewport()
  await page.keyboard.press("/")
  await expect(page.getByLabel("Say it")).toBeFocused()
  await page.keyboard.type("counter stool kitchen")
  await page.keyboard.press("Enter")
  await expect(room(page, "Kitchen").getByRole("link", { name: /counter stool/ })).toBeVisible()
  // Escape puts down the piece, then the project.
  await piece(page, "counter stool").click()
  await expect(page.getByRole("dialog", { name: "counter stool" })).toBeVisible()
  await page.keyboard.press("Escape")
  await expect(page.getByRole("dialog")).toBeHidden()
  await expect(page.getByRole("textbox", { name: "Project name" })).toHaveValue("Hollis House")
  await page.locator("body").press("Escape")
  await expect(page.getByRole("link", { name: /New house/ })).toBeVisible()
})

test("the client answers every piece on one page, and changes their mind", async ({ page, browser }) => {
  await studioWith(page)
  await page.goto("/")
  await build(page)
  await addPiece(page, "Living room", "Alder sofa", { freight: "650", parts: [{ name: "Alder frame", from: "Oak & Tow Workroom", cost: "4000" }] })
  await addPiece(page, "Living room", "Birch table", { parts: [{ name: "Birch top", from: "Oak & Tow Workroom", cost: "1000" }] })
  await piece(page, "Alder sofa").click()
  await page.getByRole("button", { name: "Ask the Hollis family" }).click()
  const link = await linkIn(page, "the Hollis family")
  await page.goto("/")
  await page.getByRole("link", { name: /Hollis House/ }).first().click()
  await piece(page, "Birch table").click()
  await page.getByRole("button", { name: "Ask the Hollis family" }).click()
  await linkIn(page, "the Hollis family")
  const client = await outsider(browser, link, true)
  await expect(client.getByText(/Oak & Tow/)).toHaveCount(0)
  const sofa = client.getByRole("group", { name: "Your answer on Alder sofa" })
  // The first answer is slow to arrive. The last thing they pressed is still what counts.
  let slow = true
  await client.route("**/lines/*", async (r) => { if (slow) { slow = false; await new Promise((ok) => setTimeout(ok, 600)) } await r.continue() })
  // Asked in two goes, and both are here to answer.
  await expect(client.getByRole("group", { name: "Your answer on Birch table" })).toBeVisible()
  await sofa.getByRole("button", { name: "Not this one" }).click()
  await client.getByLabel("What would you rather see?").fill("Something lower")
  await sofa.getByRole("button", { name: "Yes", exact: true }).click()
  await expect(amount(client, "Your total")).toHaveText("$6,549.13")
  await client.reload()
  await expect(sofa.getByRole("button", { name: "Yes", exact: true })).toHaveAttribute("aria-pressed", "true")
})
