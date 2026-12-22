// The pages of a PDF, drawn sharp at whatever width they're given, with room for boxes on top.
import type { ComponentChildren } from "preact"
import { useEffect, useRef, useState } from "preact/hooks"
import type { PDFDocumentProxy } from "./pdf.ts"
import "../styles/pdf.css"

type Shape = { page: number; ratio: number }

function Page({ doc, page, ratio, children }: Shape & { doc: PDFDocumentProxy; children?: ComponentChildren }) {
  const box = useRef<HTMLDivElement>(null), canvas = useRef<HTMLCanvasElement>(null)
  useEffect(() => {
    let task: { cancel: () => void } | null = null, gone = false, drawn = 0
    const draw = async (): Promise<void> => {
      const width = box.current?.clientWidth ?? 0
      if (!width || Math.abs(width - drawn) < 2) return
      drawn = width
      const p = await doc.getPage(page)
      if (gone || !canvas.current) return
      const viewport = p.getViewport({ scale: (width / p.getViewport({ scale: 1 }).width) * Math.min(devicePixelRatio, 2.5) })
      task?.cancel()
      // A fresh canvas each time: pdf.js can't draw twice on one that's still busy.
      const next = document.createElement("canvas")
      next.width = Math.round(viewport.width)
      next.height = Math.round(viewport.height)
      const run = p.render({ canvas: next, viewport })
      task = run
      await run.promise.then(() => {
        if (gone || !canvas.current) return
        canvas.current.width = next.width
        canvas.current.height = next.height
        canvas.current.getContext("2d")?.drawImage(next, 0, 0)
      }, () => undefined) // Cancelled, because the width changed or the page left.
    }
    const watch = new ResizeObserver(() => void draw())
    watch.observe(box.current!)
    return () => { gone = true; watch.disconnect(); task?.cancel() }
  }, [doc, page])
  return <div ref={box} class="pdf-page" data-page={page} style={{ aspectRatio: String(ratio) }}>
    <canvas ref={canvas} role="img" aria-label={`Page ${page}`} />{children}
  </div>
}

type Props = { url: string; label: string; over?: (page: number) => ComponentChildren; onReady?: (doc: PDFDocumentProxy) => void }
export function PdfPages({ url, label, over, onReady }: Props) {
  const [doc, setDoc] = useState<PDFDocumentProxy | null>(null)
  const [pages, setPages] = useState<Shape[]>([])
  const [failed, setFailed] = useState(false)
  useEffect(() => {
    let gone = false
    setFailed(false)
    void (async () => {
      try {
        const { openPdf } = await import("./pdf.ts")
        const d = await openPdf(url)
        const shapes = await Promise.all(Array.from({ length: d.numPages }, async (_, i) => {
          const v = (await d.getPage(i + 1)).getViewport({ scale: 1 })
          return { page: i + 1, ratio: v.width / v.height }
        }))
        if (gone) return
        setPages(shapes)
        setDoc(d)
        onReady?.(d)
      } catch { if (!gone) setFailed(true) }
    })()
    return () => { gone = true }
  }, [url])
  if (failed) return <div class="pdf-page pdf-failed" style={{ aspectRatio: "0.773" }}><p>We couldn't draw this document here. <a href={url} target="_blank" rel="noopener">Open it on its own</a></p></div>
  if (!doc) return <div class="pdf-page" style={{ aspectRatio: "0.773" }} aria-busy="true" />
  return <div class="pdf-pages" role="group" aria-label={label}>{pages.map((p) => <Page key={`${url}:${p.page}`} doc={doc} {...p}>{over?.(p.page)}</Page>)}</div>
}
