import preact from "@preact/preset-vite"
import { defineConfig } from "vitest/config"

export default defineConfig({
  plugins: [preact()],
  test: { include: ["src/**/*.test.ts"] },
  build: { target: "es2024", assetsInlineLimit: 0 },
  server: { proxy: { "/api": process.env.COORD_API ?? "http://localhost:4000" } },
})
