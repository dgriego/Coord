// Reads a PDF in the browser. Everything it needs is served from here, never from another site.
import { getDocument, GlobalWorkerOptions, type PDFDocumentProxy } from "pdfjs-dist"
import worker from "pdfjs-dist/build/pdf.worker.min.mjs?url"

GlobalWorkerOptions.workerSrc = worker

const found = import.meta.glob<string>("../../node_modules/pdfjs-dist/{standard_fonts/*.{pfb,ttf},wasm/{jbig2,openjpeg,qcms_bg}.wasm}", { query: "?url", import: "default", eager: true, exhaustive: true })
const assets = new Map(Object.entries(found).map(([path, url]) => [path.split("/").at(-1), url]))

/** Fonts a PDF leaves out, and readers for scanned pages. pdf.js asks for them by name. */
class Bundled {
  async fetch({ filename }: { filename: string }): Promise<Uint8Array> {
    const url = assets.get(filename)
    if (!url) throw new Error(`${filename} isn't bundled`)
    return new Uint8Array(await (await fetch(url)).arrayBuffer())
  }
}

const open = new Map<string, Promise<PDFDocumentProxy>>()
/** The same file is only fetched once. */
export function openPdf(url: string): Promise<PDFDocumentProxy> {
  let doc = open.get(url)
  if (!doc) {
    doc = getDocument({ url, BinaryDataFactory: Bundled, useWorkerFetch: false }).promise
    doc.catch(() => open.delete(url))
    open.set(url, doc)
  }
  return doc
}
/** A document that has changed is read again. */
export const forgetPdf = (url: string): void => { open.delete(url) }
export type { PDFDocumentProxy } from "pdfjs-dist"
