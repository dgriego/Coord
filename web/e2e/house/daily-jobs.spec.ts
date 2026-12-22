// A designer's week in the house look: draw a house, fill a room, get a yes, order, receive, put it in place.
import { expect, type Page, test } from "@playwright/test"
import { amount, clothPhoto, outsider, saved, studioWith, type } from "../bench.ts"

test.setTimeout(90_000)

const say = async (page: Page, words: string): Promise<void> => {
  await page.getByLabel("Say it").fill(words)
  await page.keyboard.press("Enter")
  await saved(page)
}
const piece = (page: Page, name: string) => page.getByRole("button", { name: new RegExp(`^${name}\\.`) })
const linkIn = async (page: Page, to: string): Promise<string> => /http\S+/.exec(await page.getByRole("textbox", { name: `Message for ${to}` }).inputValue())![0]

async function build(page: Page, rooms = ["Living room"]): Promise<void> {
  await page.getByRole("link", { name: /New house/ }).click()
  await page.getByLabel("What do you call it?").fill("Hollis House")
  await page.getByLabel("Who's it for?").fill("The Hollis family")
  for (const r of rooms) await page.getByRole("button", { name: r, exact: true }).click()
  await page.getByRole("button", { name: "Put it on the street" }).click()
  await page.getByRole("button", { name: "They signed on paper" }).click()
  await saved(page)
  await page.getByRole("button", { name: "Skip it for them" }).click()
  await expect(page.getByRole("heading", { name: "Still a sketch" })).toBeHidden()
}

test("one sofa, from a word to a place in the room", async ({ page, browser }) => {
  await studioWith(page)
  await page.goto("/")
  await build(page)

  // An idea is one line of typing.
  await page.getByRole("button", { name: /^Living room/ }).click()
  await say(page, "Alder sofa")
  await expect(piece(page, "Alder sofa")).toHaveAccessibleName("Alder sofa. Just an idea")
  await piece(page, "Alder sofa").click()
  await page.getByLabel("Add a part").fill("Alder frame")
  await page.keyboard.press("Enter")
  await saved(page)
  await page.getByRole("combobox", { name: "Vendor" }).fill("Oak & Tow Workroom")
  await page.getByRole("option", { name: "Oak & Tow Workroom" }).click()
  await saved(page)
  await type(page, "Cost per one", "4000")
  // Marked up 35% without being asked.
  await expect(page.getByLabel("They pay")).toHaveValue("$5,400.00")
  await type(page, "Freight, your best guess", "650")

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
  await page.getByRole("button", { name: /^Living room/ }).click()
  await expect(piece(page, "Alder sofa")).toHaveAccessibleName("Alder sofa. In place")

  await client.reload()
  await expect(client.getByText("Everything is home. Enjoy it.")).toBeVisible()
})

test("a room pasted from a spreadsheet", async ({ page }) => {
  await studioWith(page)
  await page.goto("/")
  await build(page)
  await page.getByRole("button", { name: /^Living room/ }).click()
  await say(page, "Linen sofa\t1\t$5,400.00\nTable lamp\t2\t$320.00\nWool rug, 9 × 12\t1\t$3,562.50")
  // A list holds what they cost you, so the price has your markup on it.
  await expect(piece(page, "Linen sofa")).toBeVisible()
  await expect(page.locator(".rows li")).toHaveCount(3)
  await expect(page.locator(".rows li", { hasText: "Table lamp" })).toContainText("× 2")
  await expect(page.locator(".rows li", { hasText: "Wool rug, 9 × 12" })).toContainText("$4,809.38")
})

test("a damaged piece starts its claim from the picture", async ({ page }) => {
  await studioWith(page)
  await page.goto("/")
  await build(page)
  await page.getByRole("button", { name: /^Living room/ }).click()
  await say(page, "Oak bench")
  await piece(page, "Oak bench").click()
  await expect(page.getByText("Give it a price, then you can ask the Hollis family.")).toBeVisible()
  await expect(page.getByRole("button", { name: "It arrived damaged" })).toHaveCount(0)
  await page.locator(".about input[type=file]").setInputFiles(clothPhoto("oak.png", [160, 120, 80]))
  await expect(page.locator(".about img")).toBeVisible()
})

test("the keyboard walks the house, one doorway at a time", async ({ page }) => {
  await studioWith(page)
  await page.goto("/")
  await build(page, ["Living room", "Kitchen"])
  await page.getByRole("button", { name: /^Kitchen/ }).focus()
  await page.keyboard.press("Enter")
  await expect(page.getByRole("heading", { name: "Kitchen", level: 1 })).toBeVisible()
  await page.keyboard.press("/")
  await expect(page.getByLabel("Say it")).toBeFocused()
  await page.keyboard.type("counter stool")
  await page.keyboard.press("Enter")
  await expect(piece(page, "counter stool")).toBeVisible()
  await page.keyboard.press("Escape")
  await page.keyboard.press("Escape")
  await expect(page.getByRole("textbox", { name: "Project name" })).toHaveValue("Hollis House")
  await page.keyboard.press("Escape")
  await expect(page.getByRole("link", { name: /New house/ })).toBeVisible()
})
