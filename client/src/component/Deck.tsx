import CardPile from "./CardPile"

export default function Deck({ count }: { count: number }) {
  return <CardPile label="Deck" detail={`${count} cards`} />
}
