import { useLayoutEffect, useRef } from "react"
import type { Side } from "../gameTypes"
import Card from "./Card"

const cardCount = 16
const dealTime = 2800
const expandTime = 850
const expand = { delay: dealTime, duration: expandTime, easing: "cubic-bezier(.42,0,.18,1)" }
const fade = { delay: dealTime + expandTime - 100, duration: 180 }

export default function CardShuffle({ role, onFinish }: { role: Side; onFinish: () => void }) {
  const deck = useRef<HTMLDivElement>(null)

  useLayoutEffect(() => {
    const stack = deck.current!
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
      onFinish()
      return
    }

    const overlay = stack.parentElement!
    const table = overlay.parentElement!
    const origin = stack.getBoundingClientRect()
    const local = table.querySelectorAll("[data-local-hand] > li")
    const opponent = table.querySelectorAll("[data-opponent-hand] > svg")
    const pile = table.querySelector("[data-deck]")
    if (!pile || local.length !== 5 || opponent.length !== 5) {
      onFinish()
      return
    }
    const animations: Animation[] = []

    // Measure the real hand and pile positions before animating the table.
    function destination(target: Element, angle: number) {
      const rect = target.getBoundingClientRect()
      const x = rect.left + rect.width / 2 - origin.left - origin.width / 2
      const y = rect.top + rect.height / 2 - origin.top - origin.height / 2
      const scale = parseFloat(getComputedStyle(target).width) / origin.width
      return `translate(${x}px, ${y}px) rotate(${angle}deg) scale(${scale})`
    }

    Array.from(stack.children).forEach((card, i) => {
      const side = i % 2 === 0 ? -1 : 1
      const layer = Math.floor(i / 2)
      const rest = `translateY(${-i * 0.65}px) rotate(0deg)`
      const frames: Keyframe[] = [{ offset: 0, transform: rest }]

      // Split into two piles, then slide alternating cards back onto the stack.
      for (const start of [0.04, 0.24]) {
        const split = `translate(${side * 64}%, ${-layer}px) rotate(${side * 12}deg)`
        const release = start + 0.07 + i * 0.0045
        frames.push(
          { offset: start, transform: rest, easing: "ease-in-out" },
          { offset: start + 0.065, transform: split },
          { offset: release, transform: split, easing: "ease-out" },
          { offset: release + 0.028, transform: `translate(${side * 19}%, -12%) rotate(${side * 5}deg)` },
          { offset: release + 0.055, transform: rest },
        )
      }

      // Deal from the top, alternating White and Black. Both hands stay face down.
      const order = cardCount - 1 - i
      let target = pile
      let angle = 0
      let landing = rest
      if (order < 10) {
        const recipient = order % 2 === 0 ? "white" : "black"
        const direction = recipient === role ? 1 : -1
        const slot = Math.floor(order / 2) - 2
        const start = 0.46 + order * 0.036
        const x = slot * 73 * direction
        const y = (155 - slot * slot * 2) * direction
        landing = `translate(${x}%, ${y}%) rotate(${slot * 6}deg)`
        target = direction === 1 ? local[slot + 2] : opponent[2 - slot]
        angle = direction === 1 ? slot * 6 : 8
        frames.push(
          { offset: start, transform: rest, zIndex: i, easing: "ease-out" },
          { offset: start + 0.045, transform: `translate(${x * 0.65}%, ${y * 0.55}%) rotate(${direction * 18}deg) scale(1.07)`, zIndex: cardCount + order },
          { offset: start + 0.1, transform: landing, zIndex: cardCount + order },
          { offset: 1, transform: landing, zIndex: cardCount + order },
        )
      } else {
        frames.push({ offset: 1, transform: rest })
      }
      animations.push(
        card.animate(frames, { duration: dealTime, fill: "both" }),
        card.animate({ transform: [landing, destination(target, angle)] }, { ...expand, fill: "forwards" }),
      )
    })

    for (const part of Array.from(table.children)) {
      if (part === overlay) continue
      animations.push(part.hasAttribute("data-board")
        ? part.animate({ transform: ["scale(0)", "scale(1)"] }, { ...expand, fill: "both" })
        : part.animate({ opacity: [0, 1] }, { ...fade, fill: "both" }))
    }

    animations.push(stack.animate({ opacity: [0, 1], transform: ["scale(.8)", "scale(1)"] }, 150))
    const reveal = stack.animate({ opacity: [1, 0] }, { ...fade, fill: "forwards" })
    reveal.onfinish = onFinish
    return () => {
      reveal.onfinish = null
      reveal.cancel()
      animations.forEach(animation => animation.cancel())
    }
  }, [role, onFinish])

  return (
    <div role="status" className="absolute inset-0 z-30 grid place-items-center">
      <span className="sr-only">Shuffling and dealing cards…</span>
      <div ref={deck} aria-hidden="true" className="relative aspect-[100/148] w-[min(21vw,15dvh,max(12dvh,var(--card-width)*1.22))]">
        {Array.from({ length: cardCount }, (_, i) => (
          <div key={i} className="absolute inset-0"><Card /></div>
        ))}
      </div>
    </div>
  )
}
