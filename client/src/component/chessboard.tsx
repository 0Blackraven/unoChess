import { type ReactElement } from 'react'

const Chessboard = () => {

  const ChessBoardCells : ReactElement[] = [];
  for(let i = 1; i <= 8; i++){
    for(let j = 1; j <= 8; j++){
      if(i%2 == 0){
        if(j%2 == 0){
          ChessBoardCells.push(<ChessBoardCell side='white'/>)
        }else{
          ChessBoardCells.push(<ChessBoardCell side='black'/>)
        }
      }else{
        if(j%2 == 0){
          ChessBoardCells.push(<ChessBoardCell side='black'/>)
        }else{
          ChessBoardCells.push(<ChessBoardCell side='white'/>)
        }
      }
    }
  }

  return (
    <div id="main" className='h-full w-full'>
        <div id='mainChess' className='grid grid-cols-8 grid-rows-8 h-full w-full bg-amber-900'>
          {ChessBoardCells}
        </div>
    </div>
  )
}

const ChessBoardCell = ({side}: {side: string}) => {
    //side will be black or white black will be true white will be false
    const bgColor = (side === "black")?"black":"white";
    return(
        <div className={`h-full w-full bg-${bgColor}`}>
          hello
        </div>
    )
}

export default Chessboard