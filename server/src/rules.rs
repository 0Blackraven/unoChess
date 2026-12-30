// Normal Chess Rules

// - The game is played between two players on a standard 8×8 chessboard.
// - All chess pieces retain their standard starting positions and movement patterns.
// - White plays first, and players alternate turns.
// - Players can only move their own pieces.
// - Players cannot capture their own pieces.
// - Sliding pieces cannot move through occupied squares.
// - Knights can jump over other pieces.
// - Pawns follow standard movement and capture rules.
// - Pawn promotion is allowed to a Queen, Rook, Bishop or Knight.
// - En passant is allowed.
// - Castling is allowed if the king and corresponding rook retain their castling rights and the squares between them are empty.
// - Only one chess move is permitted per turn.

// Special Rules (unoChess)

// - The game uses a modified 76-card UNO deck.
// - The deck consists of four colours: Red, Blue, Green and Yellow.
// - Each colour contains two copies of Number cards from 1 to 8, one Reverse card and one Draw Two card.
// - The deck contains four Wild cards.
// - Zero, Nine, Skip, Wild Draw Four and other special cards are excluded.
// - The deck is shuffled before the game begins.
// - Each player receives five cards at the beginning of the game.
// - A Number card is placed in the discard pile to determine the initial active colour and number.
// - The remaining cards form the draw pile.
// - Players cannot see their opponent's cards.
// - Each turn begins with playing an UNO card, followed by its corresponding gameplay action.
// - A card can be played if it matches the active colour, active number or action symbol of the top discard card.
// - Wild cards can be played regardless of the active colour or number.
// - Number cards restrict which chess pieces can be moved.
// - Each number corresponds to both a rank and a file: 1 corresponds to Rank 1 and File A, 2 corresponds to Rank 2 and File B, and so on until 8.
// - A player can move any of their own pieces located on the corresponding rank or file.
// - Number card restrictions apply to the starting square of a piece, not its destination.
// - Playing a Wild card allows the player to move any of their own pieces regardless of its position.
// - Playing a Wild card requires the player to select a new active colour.
// - Playing a Reverse card undoes the opponent's most recent eligible chess move.
// - Reverse restores captured pieces, promotions, castling rights, en passant and other affected chess state.
// - Reverse does not undo the opponent's UNO card play or replacement draw.
// - Reverse consumes the entire turn, and no additional chess move is permitted.
// - Reverse does not change the direction of play.
// - Playing a Draw Two card allows the player to discard two additional cards from their own hand and draw two replacements.
// - The two additionally discarded cards do not need to satisfy UNO matching rules.
// - The effects of the additionally discarded cards are not activated.
// - Draw Two does not force the opponent to draw cards.
// - Draw Two consumes the entire turn, and no chess move is permitted.
// - If a player has no playable cards or none of their playable cards provide an available gameplay action, they may discard any card from their hand.
// - A forced discard does not activate the discarded card's effect or allow a chess move.
// - Players draw one replacement card at the end of each turn for the card initially played or discarded.
// - If the draw pile contains insufficient cards, the discard pile is recycled and shuffled together with the remaining draw pile cards.
// - The top discard card is preserved during recycling.
// - Recycling does not change the active colour or number.
// - Kings are allowed to move into check.
// - Players are allowed to make moves that expose their own king to an attack.
// - Players are not required to respond to check.
// - Castling while in check, through check or into check is permitted.
// - Castling requires the played UNO card to make the king eligible to move.
// - En passant requires the played UNO card to make the capturing pawn eligible to move.
// - The objective of the game is to capture the opponent's king rather than deliver checkmate.
// - If a king is captured, the opponent can play a valid Reverse card to restore their king and continue the game.
// - If the opponent cannot play a valid Reverse card, the player who captured the king wins.
// - Six consecutive turns without chess movement result in a draw.
// - A normal chess move resets the consecutive card-only turn counter.
// - A halfmove clock of 100 or a fullmove number of 2048 ends the game in a draw unless a king was captured.
// - Card-only turns leave both chess counters unchanged.
// - Stalemate, threefold repetition and insufficient material do not end the game.
// - Emptying the UNO hand does not result in victory.
// - There is no UNO calling mechanic or associated penalty.
// - Draw Two stacking is not supported.
// - No gameplay actions are permitted after the game ends.
// - The exact handling of consecutive Reverses, en passant expiry during card-only turns, forced discard state updates and Reverse's effect on the draw counter is yet to be finalized.
