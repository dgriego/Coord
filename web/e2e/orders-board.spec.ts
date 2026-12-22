// The orders board: moving a card with the mouse and with the keyboard, a column of your own, and an order that's called off.
import { expect, type Locator, type Page, test } from "@playwright/test"
import { addPiece, look, outsider, pdfText, projectFor, propose, recordPayment, sign, studioWith, takeLink } from "./bench.ts"

test.setTimeout(90_000)
const PIECES = [["Walnut table", "Grove Joinery", "3000"], ["Pendant", "Lumen Works", "400"]] as const

/** Two pieces from two vendors, agreed and paid for. Returns the project's address. */
async function paidPieces(page: Page, browser: Parameters<typeof outsider>[0]): Promise<string> {
  await studioWith(page)
  const project = await projectFor(page, "Hollis House", { rooms: ["Dining room"] })
  for (const [name, from, cost] of PIECES) await addPiece(page, "Dining room", name, { parts: [{ name, from, cost }] })
  const client = await outsider(browser, await propose(page))
  for (const [name] of PIECES) await client.getByRole("article", { name }).getByRole("button", { name: "Yes", exact: true }).click()
  await sign(client)
  await page.reload()
  await recordPayment(page, null, "Wire")
  return project
}

const column = (page: Page, name: string): Locator => page.getByRole("region", { name: new RegExp(`^${name}, `) })
const card = (box: Page | Locator, name: string): Locator => box.getByRole("article").filter({ hasText: name })

/** Makes and sends the order for one vendor. Returns the vendor's link. */
async function sendTo(page: Page, project: string, vendor: string): Promise<string> {
  await page.goto(`${project}/orders`)
  await page.getByRole("link", { name: vendor }).click()
  await page.getByRole("button", { name: `Send to ${vendor}` }).click()
  return takeLink(page)
}

async function drag(page: Page, from: Locator, to: Locator): Promise<void> {
  const a = (await from.boundingBox())!, b = (await to.boundingBox())!
  await page.mouse.move(a.x + 60, a.y + 25)
  await page.mouse.down()
  await page.mouse.move(a.x + 80, a.y + 30, { steps: 3 })
  await page.mouse.move(b.x + b.width / 2, b.y + 120, { steps: 12 })
}

/** Presses a key until something has the focus, the way you'd look for it without a mouse. */
async function reach(page: Page, key: string, target: Locator, most = 60): Promise<void> {
  for (let n = 0; n < most; n++) {
    if (await target.evaluate((el) => el === document.activeElement)) return
    await page.keyboard.press(key)
  }
  throw new Error(`${key} never got there`)
}

test("a card moves with the mouse, with the keyboard, and back again", async ({ page, browser }) => {
  const project = await paidPieces(page, browser)
  await page.goto(`${project}/orders`)
  await page.getByRole("button", { name: "Make 2 orders" }).click()
  await expect(page.getByRole("link", { name: "Lumen Works" })).toBeVisible()
  await sendTo(page, project, "Grove Joinery")
  await page.goto("/orders")
  await expect(card(column(page, "Sent"), "Walnut table")).toBeVisible()
  await expect(card(column(page, "To order"), "Pendant")).toBeVisible()

  await drag(page, card(page, "Walnut table"), column(page, "Acknowledged"))
  await look(page, "9-dragging")
  await page.mouse.up()
  await expect(card(column(page, "Acknowledged"), "Walnut table")).toBeVisible()
  await expect(page.getByText("Moved to Acknowledged")).toBeVisible()
  await look(page, "9-moved")
  await expect(page).toHaveURL(/\/orders$/)
  await page.getByRole("button", { name: "Undo" }).click()
  await expect(card(column(page, "Sent"), "Walnut table")).toBeVisible()
  await expect(column(page, "Acknowledged")).toContainText("Nothing here")
  await page.reload()
  await expect(card(column(page, "Sent"), "Walnut table")).toBeVisible()

  // Nothing is marked as sent when no order went out.
  await drag(page, card(page, "Pendant"), column(page, "Sent"))
  await page.mouse.up()
  await expect(page.getByRole("alert").or(page.getByRole("status")).filter({ hasText: /order/i })).toBeVisible()
  await look(page, "9-refused")
  await expect(card(column(page, "To order"), "Pendant")).toBeVisible()

  // Escape puts a card down where it was.
  await drag(page, card(page, "Walnut table"), column(page, "Acknowledged"))
  await page.keyboard.press("Escape")
  await page.mouse.up()
  await expect(card(column(page, "Sent"), "Walnut table")).toBeVisible()

  // The keyboard alone.
  await page.reload()
  await expect(card(page, "Walnut table")).toBeVisible()
  const move = page.getByRole("button", { name: "Move Walnut table" })
  await reach(page, "Tab", move)
  await expect(move).toHaveCSS("opacity", "1")
  await look(page, "9-keyboard")
  await page.keyboard.press("Enter")
  const ask = page.getByRole("dialog", { name: "Move to" })
  await reach(page, "Tab", ask.getByRole("button", { name: "In production" }))
  await look(page, "9-keyboard-ask")
  await page.keyboard.press("Enter")
  await expect(ask).toBeHidden()
  await expect(card(column(page, "In production"), "Walnut table")).toBeVisible()
  await page.goto(`${project}/orders`)
  await expect(page.getByRole("link", { name: "Grove Joinery" })).toContainText(/confirmed/i)
})

test("a column of your own, and what happens to its cards when it goes", async ({ page, browser }) => {
  const project = await paidPieces(page, browser)
  await page.goto(`${project}/orders`)
  await page.getByRole("button", { name: "Make 2 orders" }).click()
  await expect(page.getByRole("link", { name: "Lumen Works" })).toBeVisible()
  await sendTo(page, project, "Grove Joinery")
  await page.goto("/orders")
  await page.getByRole("button", { name: "Add a column" }).click()
  const add = page.getByRole("dialog", { name: "Add a column" })
  await add.getByLabel("Name").fill("At the finisher")
  await add.getByLabel("Goes after").selectOption("In production")
  await add.getByRole("button", { name: "Add column" }).click()
  await expect(add).toBeHidden()
  const names = page.getByRole("region").getByRole("heading", { level: 2 })
  await expect.poll(async () => (await names.allTextContents()).join(", ")).toContain("In production, At the finisher, Shipped")

  await page.getByRole("button", { name: "Move Walnut table" }).click()
  await page.getByRole("dialog", { name: "Move to" }).getByRole("button", { name: "At the finisher" }).click()
  await expect(card(column(page, "At the finisher"), "Walnut table")).toBeVisible()
  await look(page, "9-column")

  await page.getByRole("button", { name: "At the finisher column" }).click()
  await page.getByRole("menuitem", { name: "Rename or recolor" }).click()
  await page.getByRole("dialog", { name: "Edit column" }).getByLabel("Name").fill("At Osei Finishing")
  await page.getByRole("button", { name: "Save", exact: true }).click()
  await expect(card(column(page, "At Osei Finishing"), "Walnut table")).toBeVisible()

  await page.getByRole("button", { name: "At Osei Finishing column" }).click()
  await page.getByRole("menuitem", { name: "Delete column" }).click()
  await expect(page.getByRole("alertdialog").or(page.getByRole("dialog"))).toContainText("Its 1 card goes back to “In production”.")
  await look(page, "9-column-delete")
  await page.getByRole("button", { name: "Delete column" }).click()
  await expect(card(column(page, "In production"), "Walnut table")).toBeVisible()
  await expect(column(page, "At Osei Finishing")).toHaveCount(0)
})

test("an order is called off and placed again", async ({ page, browser }) => {
  const project = await paidPieces(page, browser)
  await page.goto(`${project}/orders`)
  await page.getByRole("button", { name: "Make 2 orders" }).click()
  await expect(page.getByRole("link", { name: "Lumen Works" })).toBeVisible()
  const vendor = await outsider(browser, await sendTo(page, project, "Grove Joinery"))
  const first = await page.getByRole("heading", { level: 1 }).locator(".mono").textContent()
  await vendor.getByLabel("Your order number").fill("GJ-88")
  await vendor.getByRole("button", { name: "Confirm order" }).click()
  await expect(vendor.getByText("Confirmed, your order GJ-88")).toBeVisible()
  await page.getByRole("button", { name: "More", exact: true }).click()
  await page.getByRole("menuitem", { name: "Cancel order" }).click()
  await page.getByRole("button", { name: "Cancel order" }).click()
  await expect(page.getByText("Cancelled. Its pieces are back in “To order”.")).toBeVisible()
  await expect(page.getByText("$0.00")).toHaveCount(0)
  await expect(page.getByText(`cancelled ${first}, Walnut table`)).toBeVisible()
  await look(page, "9-cancelled")
  await vendor.reload()
  await expect(vendor.getByText("This order was cancelled. Please don't start on it.")).toBeVisible()
  await expect(vendor.getByRole("button", { name: /confirm/i })).toHaveCount(0)
  await look(vendor, "9-cancelled-vendor")

  await page.goto("/orders")
  await expect(card(column(page, "To order"), "Walnut table")).toBeVisible()
  await page.goto(`${project}/orders`)
  await look(page, "9-cancelled-list")
  await page.getByRole("button", { name: "Make 1 order" }).click()
  await page.getByRole("button", { name: "Send to Grove Joinery" }).click()
  await takeLink(page)
  const second = await page.getByRole("heading", { level: 1 }).locator(".mono").textContent()
  expect(second).not.toBe(first)
  const paper = await pdfText(page, page.url().replace("/po/", "/api/pos/") + "/pdf")
  expect(paper).toContain(second!)
  expect(paper).toContain("$3,000.00")
})
