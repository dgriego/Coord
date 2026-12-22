// The try-it page: Coord and its server in a handful of files that need no server at all.
// `npm run demo` builds it into web/demo-dist, in two passes: the page, then the app inside it.
// The server comes first. See docs/building.md.
import { statSync } from "node:fs"
import preact from "@preact/preset-vite"
import { defineConfig } from "vite"

const program = statSync(new URL("./demo-server/coord_browser.wasm", import.meta.url))
process.env.VITE_SIZE = String(program.size)
process.env.VITE_BUILD = String(program.mtimeMs)

export default defineConfig(({ mode }) => {
  const app = mode === "app", names = { entryFileNames: "[name].js", chunkFileNames: "[name].js", assetFileNames: app ? "coord-[name][extname]" : "[name][extname]" }
  const input: Record<string, string> = app ? { coord: "demo/coord.tsx" } : { index: "demo/index.html", app: "demo/app.html" }
  return {
  root: "demo",
  base: "./",
  publicDir: false,
  plugins: [preact()],
  worker: { format: "es", rolldownOptions: { output: names } },
  build: {
    target: "es2024", outDir: "../demo-dist", emptyOutDir: !app, chunkSizeWarningLimit: 9000, cssCodeSplit: false, modulePreload: false,
    // Everything small travels inside the code, so the page is a few files.
    assetsInlineLimit: (file) => !/coord_browser|pdf\.worker/.test(file),
    rolldownOptions: { input, output: { ...names, ...(app && { codeSplitting: false }) } },
  },
}})
