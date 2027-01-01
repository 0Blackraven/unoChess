import { useLayoutEffect, useRef } from "react"
import type { Discards, GameView } from "../gameTypes"
import Card from "./Card"

type Spot = { x: number; y: number; width: number; angle: number }
type Snapshot = { mine: boolean; local: Spot[]; opponent: Spot[]; top: Node }

const playTime = 680
const drawTime = 380
const playGap = 320
const drawGap = 120
const startScale = 0.7
const ease = "cubic-bezier(.35,0,.2,1)"

function transform({ x, y, width, angle }: Spot, baseWidth = 100) {
  return `translate3d(${x}px, ${y}px, 0) translate(-50%, -50%) rotate(${angle}deg) scale(${width / baseWidth})`
}

export default function CardMotion({ view, discards }: { view: GameView; discards?: Discards }) {
  const layer = useRef<HTMLDivElement>(null)
  const faces = useRef<HTMLDivElement>(null)
  const previous = useRef<Snapshot | null>(null)

  useLayoutEffect(() => {
    const overlay = layer.current!
    const table = overlay.parentElement!
    const origin = overlay.getBoundingClientRect()
    const deck = table.querySelector("[data-deck]")!
    const pile = table.querySelector("[data-discard]")!
    const local = Array.from(table.querySelectorAll("[data-local-hand] > li"))
    const opponent = Array.from(table.querySelectorAll("[data-opponent-hand] > svg"))

    function spot(element: Element, angle: number): Spot {
      const rect = element.getBoundingClientRect()
      return {
        x: rect.left + rect.width / 2 - origin.left,
        y: rect.top + rect.height / 2 - origin.top,
        width: parseFloat(getComputedStyle(element).width),
        angle,
      }
    }

    const before = previous.current
    const after = {
      mine: view.active_side === view.role,
      local: local.map((card, i) => spot(card, (i - (local.length - 1) / 2) * 6)),
      opponent: opponent.map(card => spot(card, 8)),
      top: pile.querySelector("svg")!.cloneNode(true),
    }
    previous.current = after
    if (!before || window.matchMedia("(prefers-reduced-motion: reduce)").matches) return

    const from = before.mine ? before.local : before.opponent
    const to = before.mine ? after.local : after.opponent
    const hand = before.mine ? local : opponent
    const played = discards?.cards.length ?? 0
    // Exchanges and forced discards can replace cards in the very same update.
    const draws = Math.max(0, to.length - from.length + played)
    if (!played && !draws) return

    const animations: Animation[] = []
    const flyingCards: HTMLElement[] = []
    const discard = spot(pile, -3)
    const source = spot(deck, 0)
    const back = deck.querySelector("svg")!
    const drawDelay = played ? playTime + (played - 1) * playGap : 0

    function movingCard(width = 100) {
      const card = document.createElement("div")
      Object.assign(card.style, {
        position: "absolute", left: "0", top: "0", visibility: "hidden",
        width: `${width}px`, height: `${width * 1.48}px`,
      })
      overlay.append(card)
      flyingCards.push(card)
      return card
    }

    function play(face: Element, start: Spot, index: number) {
      const card = movingCard()
      const flip = document.createElement("div")
      flip.className = "absolute inset-0 transform-3d"
      for (const image of [face, back]) {
        const side = document.createElement("div")
        side.className = "absolute inset-0 backface-hidden"
        if (image === back) side.classList.add("rotate-y-180")
        side.append(image.cloneNode(true))
        flip.append(side)
      }
      card.append(flip)

      const centre = transform({
        x: window.innerWidth / 2 - origin.left,
        y: window.innerHeight / 2 - origin.top,
        width: Math.min(window.innerWidth * 0.12, window.innerHeight * 0.08, 50),
        angle: 0,
      })
      const delay = index * playGap
      const motion = card.animate([
        { visibility: "visible", transform: transform({ ...start, width: start.width * startScale }), easing: ease },
        { visibility: "visible", transform: centre, offset: 0.5 },
        { visibility: "visible", transform: centre, offset: 0.62, easing: ease },
        { visibility: "visible", transform: transform(discard) },
      ], { delay, duration: playTime, fill: "forwards" })
      animations.push(motion, flip.animate({
        transform: ["perspective(700px) rotateY(180deg)", "perspective(700px) rotateY(0deg)"],
      }, { delay, duration: playTime / 2, easing: "ease-in-out" }))
      // In a two-card exchange the first discard stays until the second lands.
      if (index === played - 1) motion.onfinish = () => {
        oldTop.remove()
        flyingCards.slice(0, played).forEach(item => item.remove())
      }
    }

    const oldTop = document.createElement("div")
    if (played) {
      // Cover the updated pile until the animation catches up.
      oldTop.className = "absolute inset-0"
      oldTop.append(before.top)
      pile.append(oldTop)
      discards?.cards.forEach((_, i) => {
        const index = before.mine ? discards.indices[i] : from.length - 1 - i
        const start = from[index] ?? from.at(-1)
        const face = faces.current?.children[i]
        if (start && face) play(face, start, i)
      })
    }

    // Ease the existing cards into their new slots as the hand grows.
    if (draws && !played) {
      from.forEach((old, i) => {
        const dx = old.x - to[i].x
        const dy = old.y - to[i].y
        animations.push(hand[i].animate({
          transform: [`translate(${dx}px, ${dy}px)`, "translate(0, 0)"],
        }, { duration: drawTime, easing: ease }))
      })
    }

    for (let i = 0; i < draws; i++) {
      const index = to.length - draws + i
      const delay = drawDelay + i * drawGap
      if (!hand[index]) continue
      const end = to[index]
      const start = { ...source, width: Math.max(1, Math.min(source.width * 0.55, 40)) }
      const card = movingCard(start.width)
      const image = back.cloneNode(true) as SVGSVGElement
      image.style.width = "100%"
      image.style.height = "100%"
      card.append(image)
      const landing = { ...end, width: Math.min(end.width, start.width * 0.8) }
      const slide = card.animate([
        { visibility: "visible", transform: transform(start, start.width) },
        { visibility: "visible", transform: transform(landing, start.width) },
      ], { delay, duration: drawTime, easing: ease })
      slide.onfinish = () => card.remove()
      animations.push(slide, hand[index].animate({ opacity: [0, 1] }, {
        delay: delay + drawTime - 60, duration: 140, fill: "backwards",
      }))
    }

    return () => {
      oldTop.remove()
      flyingCards.forEach(card => card.remove())
      animations.forEach(animation => animation.cancel())
    }
  }, [view, discards])

  return (
    <>
      <div ref={layer} aria-hidden="true" className="pointer-events-none fixed inset-0 z-30 overflow-hidden [contain:strict]" />
      <div ref={faces} hidden>
        {discards?.cards.map((face, i) => <Card key={i} face={face} />)}
      </div>
    </>
  )
}
