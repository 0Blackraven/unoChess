
const pieceImageMap = new Map([
    ["r", "/pieces/black/rook.svg"],
    ["n", "/pieces/black/knight.svg"],
    ["b", "/pieces/black/bishop.svg"],
    ["q", "/pieces/black/queen.svg"],
    ["k", "/pieces/black/king.svg"],
    ["p", "/pieces/black/pawn.svg"],

    ["R", "/pieces/white/rook.svg"],
    ["N", "/pieces/white/knight.svg"],
    ["B", "/pieces/white/bishop.svg"],
    ["Q", "/pieces/white/queen.svg"],
    ["K", "/pieces/white/king.svg"],
    ["P", "/pieces/white/pawn.svg"],
]);

export const ChessPiece = ({ piece}: { piece: string}) => {
    const pieceImage = pieceImageMap.get(piece);
    if (!pieceImage) {
        console.log("invalid piece is returned");
        return;
    }

    return (
        <div 
            className="h-full w-full flex justify-center items-center"
        >
            <img
                draggable={false}
                src={pieceImage}
                className="bg-transparent object-cover h-full w-full"
            />
        </div>
    )
}