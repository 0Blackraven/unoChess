import Card, { type CardFace } from "./Card"

type CardPileProps = {
  label: string
  detail: string
  face?: CardFace
}

export default function CardPile({ label, detail, face }: CardPileProps) {
  const layers = face
    ? ["-rotate-11 bg-[#007aca]", "rotate-6 bg-[#ffbd00]"]
    : ["translate-y-[6%] bg-[#171513]", "translate-y-[3%] bg-[#171513]"]

  return (
    <figure
      className={`grid justify-items-center gap-[calc(var(--card-width)*.24)] text-center font-[650] text-shadow-[0_1px_3px_#1c0804]
        [@media(max-width:640px)_and_(orientation:portrait),(max-width:460px)]:mt-2.5
        [@media(max-width:640px)_and_(orientation:portrait),(max-width:460px)]:gap-2.5
        [@media(max-width:640px)_and_(orientation:portrait),(max-width:460px)]:text-xs
        ${face ? "[grid-area:discard]" : "[grid-area:deck]"}`}
    >
      <div data-deck={face ? undefined : ""} data-discard={face ? "" : undefined} className="relative isolate w-[calc(var(--card-width)*1.08)]
        [@media(max-width:640px)_and_(orientation:portrait),(max-width:460px)]:w-[calc(var(--card-width)*.75)]">
        {layers.map(layer => (
          <span
            key={layer}
            aria-hidden="true"
            className={`absolute inset-0 -z-10 border-[length:clamp(2px,var(--card-width)*.05,7px)] border-[#fffef7]
              [border-radius:10%/6.76%] shadow-[0_2px_4px_#16080480] ${layer}`}
          />
        ))}
        <Card face={face} className={face ? "-rotate-3" : ""} />
      </div>
      <figcaption>
        {label}
        <small className="mt-[3px] block text-[13px] font-medium text-[#fae2c9] capitalize
          [@media(max-width:640px)_and_(orientation:portrait),(max-width:460px)]:hidden">
          {detail}
        </small>
      </figcaption>
    </figure>
  )
}
