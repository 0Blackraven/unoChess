
import Chessboard from "./component/chess/chessboard"
import LeftSidebar from "./component/leftSidebar"
import RightSidebar from "./component/rightSidebar"
// import { useChessSocket } from "./hooooooooooks/useSocket"

function App() {


  return (
    <main className="bg-red-100 h-dvh w-dvw flex flex-row gap-8 p-4 justify-between">
      <div className="h-full flex-1">
        <LeftSidebar/>
      </div>
      <div className="flex items-center">
        <div className=" bg-amber-400 flex">
          <Chessboard/>
        </div>
      </div>
      <div className="h-full flex-2">
        <RightSidebar/>
      </div>
    </main>
  )
}

export default App
