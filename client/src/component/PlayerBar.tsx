import type { ReactNode } from "react"

type PlayerBarProps = {
  name: string
  side: "white" | "black"
  local?: boolean
  children: ReactNode
}

export default function PlayerBar({ name, side, local, children }: PlayerBarProps) {
  return (
    <div
      className={`flex min-h-[46px] items-center gap-[9px] text-shadow-[0_1px_3px_#200d07]
        [@media(max-height:510px)_and_(min-width:461px)]:min-h-[38px]
        [@media(max-height:510px)_and_(min-width:461px)]:gap-[5px]
        [@media(max-height:510px)_and_(min-width:461px)]:text-[13px]
        ${local ? `[grid-area:local] flex-wrap justify-center
          [@media(max-width:640px)_and_(orientation:portrait),(max-width:460px)]:gap-1.5` : "[grid-area:opponent]"}`}
    >
      <span
        className={`grid size-[27px] place-items-center rounded-full border border-[#ffefcd88] text-[13px] font-bold text-shadow-none
          ${side === "white" ? "bg-[#fff6df] text-[#271407]" : "bg-[#1c1918]"}`}
        aria-hidden="true"
      >
        {name[0]}
      </span>
      <strong className="font-[650]">{name}</strong>
      <span className="text-[13px] text-[#f6dcc0] capitalize [@media(max-height:510px)_and_(min-width:461px)]:hidden">
        {side}
      </span>
      {children}
    </div>
  )
}
