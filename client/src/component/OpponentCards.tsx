import Card from "./Card"

export default function OpponentCards({ count }: { count: number }) {
  return (
    <div className="ml-auto flex items-center gap-2.5 text-[13px] [@media(max-height:510px)_and_(min-width:461px)]:gap-1.5">
      <div
        data-opponent-hand
        aria-hidden="true"
        className="flex items-center [&>svg]:-ml-[5px] [&>svg]:w-[17px] [&>svg]:rotate-8
          [@media(max-height:510px)_and_(min-width:461px)]:[&>svg]:w-[13px]"
      >
        {Array.from({ length: count }, (_, index) => <Card key={index} />)}
      </div>
      <span>{count} {count === 1 ? "card" : "cards"}</span>
    </div>
  )
}
