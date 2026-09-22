import Chessboard from "./component/chessboard"
import LeftSidebar from "./component/leftSidebar"
import RightSidebar from "./component/rightSidebar"

function App() {

  return (
    <main className="bg-red-100 h-dvh w-dvw flex flex-row gap-4 justify-between">
      <div className="h-full flex-1">
        <LeftSidebar/>
      </div>
      <div className="flex items-center">
        <div className="h-[80dvh] w-[55dvw] bg-amber-400 flex">
          <Chessboard/>
        </div>
      </div>
      <div className="h-full flex-1">
        <RightSidebar/>
      </div>
    </main>
  )
}

export default App
