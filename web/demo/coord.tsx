// The unchanged app, plus the one thing it can't do inside another page: open a PDF in a new tab.
import "../src/main.tsx"
import { render } from "preact"
import { PdfPages } from "../src/outside/PdfPages.tsx"
import { Dialog } from "../src/ui/index.tsx"

const API = "/api/"
/** PDFs open here, because this page can't open a tab of its own. */
function answerPapers(): void {
  const root = document.body.appendChild(document.createElement("div"))
  const open = (url: string): void => { const close = (): void => render(null, root); render(<Dialog title="PDF" wide onClose={close}><PdfPages url={url} label="PDF" /></Dialog>, root) }
  addEventListener("click", (e) => {
    const href = (e.target as Element).closest?.("a")?.getAttribute("href")
    if (href?.startsWith(API)) { e.preventDefault(); open(href) }
  }, true)
  const real = window.open.bind(window)
  window.open = (url, ...rest) => { const path = url ? (String(url).startsWith(API) ? String(url) : null) : null; if (path) { open(path); return null } return real(url, ...rest) }
}

answerPapers()
