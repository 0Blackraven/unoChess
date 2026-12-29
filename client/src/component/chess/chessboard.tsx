import { useLayoutEffect, useRef, useState } from "react";
import { applyMove, decodeMove, type Move } from "./moveUtils";
import { ChessPiece } from "./chesspiece";
import { useSocketContext } from "../../hooooooooooks/SocketContext";
import { useSocketFunctions } from "../../socketFuctions";

// Flip the row bits to display a8 first while keeping a1 at index 0.
const SQUAREIDS = Array.from({ length: 64 }, (_, i) => i ^ 56);

const STARTINGPOS: (string | null)[] = [
  "R", "N", "B", "Q", "K", "B", "N", "R",
  "P", "P", "P", "P", "P", "P", "P", "P",
  ...Array(32).fill(null),
  "p", "p", "p", "p", "p", "p", "p", "p",
  "r", "n", "b", "q", "k", "b", "n", "r",
];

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
      {SQUAREIDS.map((id) => {
        const bgColor = (id + Math.floor(id / 8)) % 2 === 0 ? "bg-(--darkCell)" : "bg-(--lightCell)";

        return (
          <div
            className={`h-(--boardCellSize) w-(--boardCellSize) ${bgColor}`}
            key={id}
          />
        );
      })}
    </div>
  );
};

const useFlipAnimation = (board: (string | null)[]) => {
  const cells = useRef<(HTMLDivElement | null)[]>([]);
  const slide = useRef<{ first: DOMRect; to: number } | null>(null);

  const prepareSlide = (from: number, to: number) => {
    const source = cells.current[from]?.firstElementChild;
    if (source) {
      slide.current = { first: source.getBoundingClientRect(), to };
    }
  };

  useLayoutEffect(() => {
    if (!slide.current) return;
    const { first, to } = slide.current;
    slide.current = null;
    const cell = cells.current[to];
    const piece = cell?.firstElementChild;
    if (!cell || !piece) return;

    const last = cell.getBoundingClientRect();
    const offsetX = first.left - last.left;
    const offsetY = first.top - last.top;
    const duration = Math.min(
      250,
      Math.max(100, Math.hypot(offsetX, offsetY) * 0.8)
    );
    
    piece.animate(
      [
        { transform: `translate(${offsetX}px, ${offsetY}px)` },
        { transform: "translate(0, 0)" },
      ],
      { duration: duration, easing: "ease-out" },
    );
  }, [board]);

  return { cells, prepareSlide };
};

const ChessBoardOverlay = () => {
  const { isConnected, subscribeToMoves, waitForMoves, waitForConfirmation } = useSocketContext();
  const { requestMoves, moveMade } = useSocketFunctions();
  const selection = useRef<Promise<Move[]> | null>(null);
  const submitting = useRef(false);
  const [selectedPiece, setSelectedPiece] = useState<number | null>(null);
  const [available, setAvailable] = useState<Move[]>([]);
  const [whiteTurn, setWhiteTurn] = useState(true);
  const [board, setBoard] = useState(STARTINGPOS);
  const { cells, prepareSlide } = useFlipAnimation(board);

  function clearSelection() {
    selection.current = null;
    setSelectedPiece(null);
    setAvailable([]);
  }

  // Apply local and remote moves through the same broadcast path.
  useLayoutEffect(() => {
    return subscribeToMoves((encoded) => {
      const move = decodeMove(encoded);
      prepareSlide(move.from, move.to);
      setBoard(previous => applyMove(previous, move));
      setWhiteTurn(previous => !previous);
      clearSelection();
    });
  }, [subscribeToMoves, prepareSlide]);

  async function handleClick(id: number) {
    if (!isConnected || submitting.current) return;
    if (selectedPiece === id) {
      clearSelection();
      return;
    }

    const piece = board[id];
    if (piece && (piece === piece.toUpperCase()) === whiteTurn) {
      setSelectedPiece(id);
      setAvailable([]);
      const request = waitForMoves(id, () => requestMoves(id))
        .then(moves => moves.map(decodeMove));
      selection.current = request;
      try {
        const moves = await request;
        if (selection.current === request) setAvailable(moves);
      } catch (error) {
        if (selection.current === request) {
          console.error(error);
          clearSelection();
        }
      }
      return;
    }

    const request = selection.current;
    if (!request) return;
    const moves = await request.catch(() => null);
    if (!moves || selection.current !== request) return;
    const move = moves.find(m => m.to === id && (!m.promotion || m.promotion === "Q"));
    if (!move) return;

    submitting.current = true;
    selection.current = null;
    try {
      await waitForConfirmation(move.encoded, () => moveMade(move.encoded));
    } catch (error) {
      console.error(error);
    } finally {
      submitting.current = false;
      clearSelection();
    }
  }

  function highlight(id: number) {
    if (!isConnected) return "";
    if (selectedPiece === id) return "bg-yellow-400/50";
    const move = available.find(m => m.to === id && !m.promotion);
    if (!move) return "";
    return move.captured || move.enPassant ? "bg-red-500/40" : "bg-green-500/40";
  }

  return (
    <div className="absolute top-0 left-0 z-10 grid grid-cols-8 grid-rows-8">
      {SQUAREIDS.map((id) => {
        const piece = board[id];
        return (
          <div
            className={`h-(--boardCellSize) w-(--boardCellSize) ${highlight(id)}`}
            id={String(id)}
            ref={(cell) => { cells.current[id] = cell; }}
            key={id}
            onClick={()=> handleClick(id)}
          >
            {piece?<ChessPiece piece={piece}/>:null}
          </div>
        );
      })}
    </div>
  );
}


export default Chessboard
