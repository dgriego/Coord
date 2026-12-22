// Story 10 in docs/acceptance.md: a new client, from yes to started, with the studio's own contract.
import { type Browser, expect, type Page, test } from "@playwright/test"
import { look, outsider, pdfText, saved, studioWith, takeLink, type } from "./bench.ts"

test.setTimeout(90_000)
// Starts counting requests before anything loads.
test.beforeEach(({ page }) => saved(page))

/** A one-page PDF the way a word processor saves one: a line of text every 40 points. */
function contractPdf(lines: string[]): { name: string; mimeType: string; buffer: Buffer } {
  const words = `BT /F1 13 Tf 60 720 Td 40 TL ${lines.map((l) => `(${l.replace(/[()\\]/g, "\\$&")}) Tj T*`).join(" ")} ET`
  const parts = ["<< /Type /Catalog /Pages 2 0 R >>", "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
    "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 5 0 R /Resources << /Font << /F1 4 0 R >> >> >>",
    "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>", `<< /Length ${words.length} >>\nstream\n${words}\nendstream`]
  let text = "%PDF-1.4\n"
  const at = parts.map((p, i) => { const start = text.length; text += `${i + 1} 0 obj\n${p}\nendobj\n`; return start })
  const table = text.length
  text += `xref\n0 6\n0000000000 65535 f \n${at.map((n) => `${String(n).padStart(10, "0")} 00000 n \n`).join("")}trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n${table}\n%%EOF\n`
  return { name: "design-agreement.pdf", mimeType: "application/pdf", buffer: Buffer.from(text, "latin1") }
}
const AGREEMENT = ["DESIGN AGREEMENT", "This agreement is made on ____________________", "This is between the studio and [CLIENT NAME].", "Project name: ______________________________",
  "The studio begins once the retainer amount of $______________ is received.", "Photos of the finished rooms may be shared.", "", "", "Signature: ____________________________   Date: ________________"]

/** Uploads the contract and marks its blanks, the way it's done once for every client. */
async function addContract(page: Page): Promise<void> {
  await page.goto("/settings/contracts")
  await page.locator("input[type=file]").setInputFiles(contractPdf(AGREEMENT))
  await expect(page.getByText("Found 6 blanks")).toBeVisible()
  await look(page, "10-found")
  await page.getByRole("button", { name: "Mark them all" }).click()
  await saved(page)
  for (const what of ["Date sent", "Client name", "Project name", "Retainer amount", "Signature", "Date signed"]) await expect(page.getByRole("button", { name: what, exact: true })).toHaveCount(1)

  // One more, drawn by hand beside the line about photos.
  const paper = (await page.locator(".boxes").first().boundingBox())!
  const [x, y] = [paper.x + paper.width * 0.62, paper.y + paper.height * 0.325]
  await page.mouse.move(x, y)
  await page.mouse.down()
  await page.mouse.move(x + paper.width * 0.2, y + paper.height * 0.03, { steps: 5 })
  await page.mouse.up()
  await expect(page.getByRole("heading", { name: "What goes here?" })).toBeVisible()
  await type(page, "Call it", "Photo credit")
  await look(page, "10-marked")
  await page.getByRole("button", { name: "All contracts" }).click()
  await expect(page.getByRole("link", { name: /Design agreement/ })).toContainText("7 blanks marked")
}
async function newProject(page: Page, name: string, client: string): Promise<void> {
  await page.getByRole("link", { name: "New project" }).click()
  await page.getByLabel("Project name").fill(name)
  await page.getByLabel("Who's it for?").fill(client)
  await page.getByRole("button", { name: "Living room", exact: true }).click()
  await page.getByRole("button", { name: "Start the project" }).click()
  await expect(page.getByLabel("Client name")).toHaveValue(client)
  await expect(page.getByLabel("Project name", { exact: true }).last()).toHaveValue(name)
}
async function sendContract(page: Page, browser: Browser): Promise<Page> {
  await page.getByLabel("Photo credit").fill("Lena Ortiz")
  await page.getByRole("button", { name: /^Send to/ }).click()
  return outsider(browser, await takeLink(page), true)
}
async function signAgreement(client: Page, name: string): Promise<void> {
  await client.getByLabel("Type your full name to sign").fill(name)
  await client.getByRole("button", { name: "Sign the agreement" }).click()
  await expect(client.getByText("Signed. Thank you.")).toBeVisible()
}

test("a new client, from yes to started", async ({ page, browser }) => {
  await studioWith(page)
  await page.goto("/settings/billing")
  await type(page, /^Usually/, "4500")
  await addContract(page)
  await newProject(page, "Hollis House", "Morgan Hollis")
  await look(page, "10-fill")
  await expect(page.locator("[data-field]", { hasText: "Morgan Hollis" })).toBeVisible()
  await expect(page.locator("[data-field]", { hasText: "$4,500.00" })).toBeVisible()

  const client = await sendContract(page, browser)
  await expect(client.getByLabel("Your agreement")).toContainText("Morgan Hollis")
  await expect(client.getByLabel("Your agreement")).toContainText("Lena Ortiz")
  await look(client, "10-client")

  // Still pending, so no rate yet, and it says why.
  await page.getByRole("button", { name: "More" }).first().click()
  await page.getByRole("button", { name: /details|Edit/i }).or(page.getByRole("menuitem", { name: /details|Edit/i })).first().click()
  await expect(page.getByText("The hourly rate and hours unlock once the contract is signed and the retainer is in.")).toBeVisible()
  await expect(page.getByLabel("Hourly rate")).toHaveCount(0)
  await page.keyboard.press("Escape")

  await signAgreement(client, "Morgan Hollis")
  await expect(client.getByText("$4,500.00").last()).toBeVisible()
  await expect(client.getByText("Check to Rivera & Park, or Zelle to pay@rivera.example")).toBeVisible()
  await look(client, "10-signed")
  await page.reload()
  await expect(page.getByRole("heading", { name: "The retainer" })).toBeVisible()
  await look(page, "10-pay")
  await page.getByRole("button", { name: "It came in" }).click()
  const ask = page.getByRole("dialog", { name: "Retainer from Morgan Hollis" })
  await ask.getByLabel("How they paid").fill("Check 311")
  await ask.getByRole("button", { name: "Record it" }).click()
  const go = page.getByRole("dialog", { name: "Hollis House is a go" })
  await expect(go).toBeVisible()
  await look(page, "10-go")
  await type(go, "Hourly rate", "150")
  await go.getByRole("button", { name: "Let's begin" }).click()
  await expect(go).toBeHidden()
  await expect(page.getByRole("heading", { name: "Rooms" })).toBeVisible()

  const link = new URL(client.url()), read = client.getByRole("link", { name: "Read it" })
  expect(link.pathname).not.toBe("/")
  const text = await pdfText(client, (await read.getAttribute("href"))!)
  for (const words of ["Morgan Hollis", "Hollis House", "$4,500.00", "Lena Ortiz"]) expect(text).toContain(words)
})

test("a client who doesn't pay up front starts as soon as they sign", async ({ page, browser }) => {
  await studioWith(page)
  await addContract(page)
  await newProject(page, "Fern Street", "Ada Fern")
  await page.getByRole("switch", { name: "Ask for a retainer" }).click()
  await expect(page.locator("[data-field]", { hasText: "$0.00" })).toBeVisible()
  const client = await sendContract(page, browser)
  await signAgreement(client, "Ada Fern")
  await look(client, "10-waived")
  await page.reload()
  await expect(page.getByRole("heading", { name: "Rooms" })).toBeVisible()
  await expect(page.getByRole("region", { name: "Bringing the client on" })).toHaveCount(0)
  await look(page, "10-waived-studio")
})

test("a retainer that arrives before the signature", async ({ page, browser }) => {
  await studioWith(page)
  await page.goto("/settings/billing")
  await type(page, /^Usually/, "4500")
  await addContract(page)
  await newProject(page, "Hollis House", "Morgan Hollis")
  const client = await sendContract(page, browser)
  await page.getByRole("button", { name: "The retainer came in already" }).click()
  await page.getByRole("dialog").getByRole("button", { name: "Record it" }).click()
  await expect(page.getByRole("button", { name: "The retainer came in already" })).toBeHidden()
  await expect(page.getByText("$4,500.00").first()).toBeVisible()
  // Paid isn't enough to begin.
  await expect(page.getByRole("dialog", { name: "Hollis House is a go" })).toHaveCount(0)
  await signAgreement(client, "Morgan Hollis")
  await page.reload()
  await expect(page.getByText("Hollis House can start")).toBeVisible()
})
