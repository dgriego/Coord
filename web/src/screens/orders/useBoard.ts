// Moving around the board by hand: wheel, drag the background to pan, drag a card to move it.
import { type RefObject } from "preact"
import { useEffect, useState } from "preact/hooks"

/** Fills the window from where the element starts, whatever is above it. */
export function useFit(ref: RefObject<HTMLElement | null>, gap = 0): void {
  useEffect(() => {
    const fit = (): void => { const el = ref.current; if (el) el.style.height = `${Math.max(320, innerHeight - el.getBoundingClientRect().top - gap)}px` }
    fit()
    const watch = new ResizeObserver(fit)
    if (ref.current?.parentElement) watch.observe(ref.current.parentElement)
    addEventListener("resize", fit)
    return () => { watch.disconnect(); removeEventListener("resize", fit) }
  }, [])
}

/** Which columns are in view. */
export function useSeen(ref: RefObject<HTMLElement | null>, key: string): Set<string> {
  const [seen, setSeen] = useState(new Set<string>())
  useEffect(() => {
    const now = new Set<string>()
    const watch = new IntersectionObserver((all) => {
      for (const e of all) { const id = (e.target as HTMLElement).dataset.col!; if (e.isIntersecting) now.add(id); else now.delete(id) }
      setSeen(new Set(now))
    }, { root: ref.current, threshold: 0.55 })
    for (const c of ref.current?.querySelectorAll("[data-col]") ?? []) watch.observe(c)
    return () => watch.disconnect()
  }, [key])
  return seen
}

/** A plain mouse wheel goes sideways, except over a column that has more to show below. */
export function useWheel(ref: RefObject<HTMLElement | null>): void {
  useEffect(() => {
    const el = ref.current
    if (!el) return
    const wheel = (e: WheelEvent): void => {
      if (e.ctrlKey || Math.abs(e.deltaX) > Math.abs(e.deltaY)) return
      const list = (e.target as Element).closest(".col-body")
      if (!e.shiftKey && list && list.scrollHeight > list.clientHeight + 1) return
      e.preventDefault()
      el.scrollLeft += e.deltaMode === 1 ? e.deltaY * 32 : e.deltaY
    }
    el.addEventListener("wheel", wheel, { passive: false })
    return () => el.removeEventListener("wheel", wheel)
  }, [])
}

const EDGE = 110, FASTEST = 26
type Drop = (line: string, column: string) => void

/** One pointer handler for both: a card lifts, anything else pans. Touch keeps its own scrolling. */
export function useDrag(ref: RefObject<HTMLElement | null>, drop: RefObject<Drop>): void {
  useEffect(() => {
    const el = ref.current
    if (!el) return
    const down = (e: PointerEvent): void => {
      const on = e.target as Element
      if (e.button !== 0 || e.pointerType === "touch" || on.closest(".card-move, .col-head button, .col-more, .add-col, input")) return
      const card = on.closest<HTMLElement>("[data-line]")
      if (!card && on.closest("button, a")) return
      if (card) lift(el, card, e, drop); else pan(el, e)
    }
    el.addEventListener("pointerdown", down)
    // A card is a link. The browser's own link dragging would fight ours.
    const noNative = (e: Event): void => e.preventDefault()
    el.addEventListener("dragstart", noNative)
    return () => { el.removeEventListener("pointerdown", down); el.removeEventListener("dragstart", noNative) }
  }, [])
}

function follow(move: (e: PointerEvent) => void, end: (e: PointerEvent | null) => void): void {
  const stop = (e: PointerEvent | null): void => {
    removeEventListener("pointermove", move)
    removeEventListener("pointerup", stop)
    removeEventListener("pointercancel", cancel)
    removeEventListener("keydown", key, true)
    end(e)
  }
  const cancel = (): void => stop(null)
  const key = (e: KeyboardEvent): void => { if (e.key === "Escape") { e.stopPropagation(); stop(null) } }
  addEventListener("pointermove", move)
  addEventListener("pointerup", stop)
  addEventListener("pointercancel", cancel)
  addEventListener("keydown", key, true)
}

function pan(el: HTMLElement, from: PointerEvent): void {
  const left = el.scrollLeft
  let last = from.clientX, speed = 0
  el.classList.add("panning")
  follow((e) => { el.scrollLeft = left - (e.clientX - from.clientX); speed = last - e.clientX; last = e.clientX }, () => {
    el.classList.remove("panning")
    const glide = (): void => { if (Math.abs(speed) < 0.6) return; el.scrollLeft += speed; speed *= 0.92; requestAnimationFrame(glide) }
    if (!matchMedia("(prefers-reduced-motion: reduce)").matches) glide()
  })
}

function lift(el: HTMLElement, card: HTMLElement, from: PointerEvent, drop: RefObject<Drop>): void {
  const box = card.getBoundingClientRect()
  let ghost: HTMLElement | null = null, over: HTMLElement | null = null, x = from.clientX, y = from.clientY
  // The space under a short column belongs to it, so a card can be let go anywhere below its name.
  const aim = (): void => {
    const b = el.getBoundingClientRect(), inside = x >= b.left && x <= b.right && y >= b.top && y <= b.bottom
    const next = inside ? [...el.querySelectorAll<HTMLElement>("[data-col]")].find((c) => { const r = c.getBoundingClientRect(); return x >= r.left && x <= r.right }) ?? null : null
    if (next === over) return
    over?.classList.remove("drop")
    over = next
    over?.classList.add("drop")
  }
  const scroll = (): void => {
    if (!ghost) return
    const b = el.getBoundingClientRect()
    const deep = x > b.right - EDGE ? (x - (b.right - EDGE)) / EDGE : x < b.left + EDGE ? (x - (b.left + EDGE)) / EDGE : 0
    if (deep) { el.scrollLeft += Math.max(-1, Math.min(1, deep)) * FASTEST; aim() }
    requestAnimationFrame(scroll)
  }
  follow((e) => {
    x = e.clientX
    y = e.clientY
    if (!ghost) {
      if (Math.hypot(x - from.clientX, y - from.clientY) < 5) return
      ghost = card.cloneNode(true) as HTMLElement
      ghost.classList.add("lifted")
      Object.assign(ghost.style, { width: `${box.width}px`, left: `${box.left}px`, top: `${box.top}px` })
      document.body.append(ghost)
      document.body.classList.add("dragging")
      card.classList.add("gone")
      requestAnimationFrame(scroll)
    }
    ghost.style.translate = `${x - from.clientX}px ${y - from.clientY}px`
    aim()
  }, (e) => {
    if (!ghost) return
    // The click that ends a drag isn't a click on the card.
    const swallow = (c: Event): void => { c.preventDefault(); c.stopPropagation() }
    addEventListener("click", swallow, { capture: true })
    setTimeout(() => removeEventListener("click", swallow, { capture: true }), 0)
    ghost.remove()
    ghost = null
    document.body.classList.remove("dragging")
    card.classList.remove("gone")
    over?.classList.remove("drop")
    if (e && over) drop.current?.(card.dataset.line!, over.dataset.col!)
  })
}
