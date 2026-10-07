import { useState } from "react";
import Chessboard from "./component/chess/chessboard"
import LeftSidebar from "./component/leftSidebar"
import RightSidebar from "./component/rightSidebar"
import { useChessSocket } from "./hooooooooooks/useSocket"


function App() {

  const {sendMessage} = useChessSocket();
  const [message , setMessage] = useState("");

  return (
    <main className="bg-red-100 h-dvh w-dvw flex flex-row gap-8 p-4 justify-between">

      <div>
        <input className="h-10 w-20" onChange={(e)=>setMessage(e.target.value)}/>
      </div>
      <button className="h-10 w-20" onClick={()=> {sendMessage(JSON.stringify(message))}}>
        Send
      </button>
      {/* <div className="h-full flex-1">
        <LeftSidebar/>
      </div>
      <div className="flex items-center">
        <div className=" bg-amber-400 flex">
          <Chessboard/>
        </div>
      </div>
      <div className="h-full flex-2">
        <RightSidebar/>
      </div> */}
    </main>
  )
}

export default App
