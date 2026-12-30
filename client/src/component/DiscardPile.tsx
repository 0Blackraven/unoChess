import { cardLabel, type CardFace, type Colour } from "./Card"
import CardPile from "./CardPile"

export default function DiscardPile({ card, colour }: { card: CardFace; colour: Colour | null }) {
  const label = card.kind === "wild" && colour ? `Wild · ${colour}` : "Discard"
  return <CardPile label={label} detail={cardLabel(card)} face={card} />
}
