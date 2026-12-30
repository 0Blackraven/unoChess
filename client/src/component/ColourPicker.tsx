import { useSocketContext } from "../hooooooooooks/SocketContext"
import { useSocketFunctions } from "../socketFuctions"

const choices = [
  ["red", "bg-red-700"], ["blue", "bg-blue-700"],
  ["green", "bg-green-700"], ["yellow", "bg-amber-400 text-black"],
] as const

export default function ColourPicker() {
  const { busy } = useSocketContext()
  const { chooseColour } = useSocketFunctions()
  return (
    <div className="absolute inset-0 z-20 grid place-content-center bg-black/50">
      <fieldset disabled={busy} className="grid grid-cols-2 gap-2 rounded-xl bg-[#24170f] p-4">
        <legend className="sr-only">Choose the next colour</legend>
        {choices.map(([colour, style]) => (
          <button key={colour} onClick={() => chooseColour(colour)}
            className={`cursor-pointer rounded-lg px-4 py-3 font-semibold capitalize hover:brightness-110 ${style}`}>
            {colour}
          </button>
        ))}
      </fieldset>
    </div>
  )
}
