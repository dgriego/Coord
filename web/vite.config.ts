import preact from "@preact/preset-vite"
import { defineConfig } from "vite"

export default defineConfig({
  plugins: [preact()],
  build: { target: "es2024", assetsInlineLimit: 0 },
  server: { proxy: { "/api": process.env.COORD_API ?? "http://localhost:4000" } },
})
