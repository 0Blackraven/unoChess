import { useSocketContext } from "../hooooooooooks/SocketContext"

export default function GameNotification() {
  const { error, clearError } = useSocketContext()
  if (!error) return null
  return (
    <div role="alert" className="fixed top-14 left-1/2 z-40 flex w-max max-w-[90vw] -translate-x-1/2 items-center gap-4 rounded-lg bg-red-950 px-4 py-2 shadow-xl">
      {error}
      <button aria-label="Dismiss" className="cursor-pointer p-1 text-xl" onClick={clearError}>×</button>
    </div>
  )
}
