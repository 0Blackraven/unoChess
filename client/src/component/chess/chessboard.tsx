import { useState } from "react";
import { ChessPiece } from "./chesspiece";

const ranks = Array(8).fill(0).map((_, i) => 8 - i);
const files = Array(8).fill(0).map((_, i) => i + 1);

type cellId = `${"a" | "b" | "c" | "d" | "e" | "f" | "g" | "h"}${1 | 2 | 3 | 4 | 5 | 6 | 7 | 8}`;

// for now harcoded start 
const STARTINGPOS: Partial<Record<cellId, string>> = {
  a8: "r",
  b8: "n",
  c8: "b",
  d8: "q",
  e8: "k",
  f8: "b",
  g8: "n",
  h8: "r",
  a7: "p",
  b7: "p",
  c7: "p",
  d7: "p",
  e7: "p",
  f7: "p",
  g7: "p",
  h7: "p",
  a2: "P",
  b2: "P",
  c2: "P",
  d2: "P",
  e2: "P",
  f2: "P",
  g2: "P",
  h2: "P",
  a1: "R",
  b1: "N",
  c1: "B",
  d1: "Q",
  e1: "K",
  f1: "B",
  g1: "N",
  h1: "R",
};


const Chessboard = () => {
  return (
    <div id="main" className='h-full w-full relative'>
      <ChessBoardBg />
      <ChessBoardOverlay />
    </div>
  )
}

const ChessBoardBg = () => {
  return (
    <div className="grid grid-cols-8 grid-rows-8">
      {ranks.flatMap((rank) =>
        files.map((file) => {
          const bgColor = (rank + file) % 2 === 0 ? "bg-(--darkCell)" : "bg-(--lightCell)";

          return (
            <div
              className={`h-(--boardCellSize) w-(--boardCellSize) ${bgColor}`}
              key={`${rank}${file}`}
            />
          );
        })
      )}
    </div>
  );
};

const ChessBoardOverlay = () => {
  return (
    <div className="absolute top-0 left-0 z-10">
      <Pieces />
    </div>
  );
}

const Pieces = () => {

  const [isDragging, setIsDragging] = useState(false);
  const [dragInitialPosition, setDragInitialPosition] = useState<cellId | null>(null);
  const [dragFinalPosition, setDragFinalPosition] = useState<cellId | null>(null);
  const [dragPosition, setDragPosition] = useState({
    x: 0,
    y: 0
  })


  const onPointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
    if (!STARTINGPOS[e.currentTarget.id as cellId]) {
      return;
    }
    setIsDragging(true);
    setDragFinalPosition(null);
    setDragInitialPosition(e.currentTarget.id as cellId);
  }

  const onPointerUp = (e: React.PointerEvent<HTMLDivElement>) => {
    setDragInitialPosition(null);
    setDragFinalPosition(e.currentTarget.id as cellId);
    console.log(dragFinalPosition);//remove this only here bcoz of red squiggle
    setIsDragging(false);
    setDragPosition({x:0,y:0});
  }

  const onPointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
    if (!isDragging) {
      return;
    }
    setDragPosition({
      x: e.clientX,
      y: e.clientY
    });
  }

  return (
    <div className="grid grid-cols-8 grid-rows-8"
    >
      {ranks.flatMap((rank) =>
        files.map((file) => {
          const id = `${String.fromCharCode(96 + file)}${rank}` as cellId;
          const piece = STARTINGPOS[id];
          return (
            <div
              className={`h-(--boardCellSize) w-(--boardCellSize)`}
              onPointerDown={onPointerDown}
              onPointerMove={onPointerMove}
              onPointerUp={onPointerUp}
              id={id}
              key={id}
            >
              {isDragging && dragInitialPosition && (
                <div
                  style={{
                    position: "fixed",
                    left: dragPosition.x,
                    top: dragPosition.y,
                    transform: "translate(-50%, -50%)",
                    pointerEvents: "none",
                    width: "var(--boardCellSize)",
                    height: "var(--boardCellSize)",
                  }}
                >
                  <ChessPiece piece={STARTINGPOS[dragInitialPosition]!} />
                </div>
              )}
              {piece && dragInitialPosition !== id ?
                <ChessPiece
                  piece={piece}
                /> :
                null
              }
            </div>
          );
        })
      )}
    </div>
  )
}

export default Chessboard