// The stories in docs/acceptance.md, run against the real server with an empty folder.
// Build first: `npm run build && cargo build -p coord`. Then `npm run e2e`.
import { mkdtempSync, existsSync } from "node:fs"
import { tmpdir } from "node:os"
import { join } from "node:path"
import { defineConfig } from "@playwright/test"

const port = process.env.E2E_PORT ?? "4300", url = `http://localhost:${port}`
const bin = process.env.COORD_BIN ?? join(import.meta.dirname, "../target/debug/coord")
const chromium = "/opt/pw-browsers/chromium"
// Kept in the environment so a story can find the studio's file and let days pass (e2e/days.ts).
const data = process.env.E2E_DATA ??= mkdtempSync(join(tmpdir(), "coord-e2e-"))

export default defineConfig({
  testDir: "e2e",
  fullyParallel: true,
  timeout: 30_000,
  expect: { timeout: 5_000 },
  use: { actionTimeout: 5_000, baseURL: url, trace: "retain-on-failure", launchOptions: existsSync(chromium) ? { executablePath: chromium } : {} },
  webServer: { command: bin, url, env: { PORT: port, COORD_DATA: data, COORD_QUIET: "1" }, reuseExistingServer: false },
})
