# UNO Chess

UNO Chess is a two-player game where the card you play determines which chess pieces you can move. **Capture the opposing king to win.** A red 4, for example, lets you move a piece starting on file D or rank 4. Its destination follows the piece’s normal movement rules.

The React client draws the board and hands. The Rust server owns the position, validates each action, and sends each player a private view of the same game.

[Run locally](#run-locally) · [How to play](#how-to-play) · [How a turn travels](#how-a-turn-travels) · [Client files](#client-files) · [Server files](#server-files) · [Chess engine](#chess-engine)

## Run locally

Use a recent stable Rust toolchain with Cargo and Rust 2024 support, plus Node.js 24 and npm. Start both commands from the repository root in separate terminals.

**Terminal 1 — Rust server**

```sh
cd server
cargo run
```

**Terminal 2 — React client**

```sh
cd client
npm ci
npm run dev
```

Open the local URL printed by Vite, usually [http://localhost:5173/home](http://localhost:5173/home). The server listens on `127.0.0.1:8080`. Vite forwards `/api/rooms` and `/ws/` to that address. To use another backend, set `VITE_BACKEND_URL` in the optional, ignored `client/.env` file and restart Vite.

```dotenv
VITE_BACKEND_URL=http://127.0.0.1:8080
```

### Start a game

- **Private room** — Choose **Create private room**, copy the room ID, and have the other player paste it into **Join a private room** on the home page.
- **Random room** — Both players choose **Join random room**. The first player waits until a second player connects. No room ID is needed.
- **Local play** — Open two independent tabs or browser profiles. For private rooms, duplicating a tab can copy its player ID.

The first seat plays White and the second plays Black. A room has two seats and no spectators. Play pauses when a player disconnects. Use **Return to room** in the same tab to resume, or **Rules → Resync board** to request a fresh position. Rooms live in server memory and disappear on restart.

| Working directory | Command | Purpose |
| --- | --- | --- |
| `client/` | `npm run build` | Type-check the client and build it into `dist/`. |
| `client/` | `npm run lint` | Run ESLint. |
| `client/` | `npm run preview` | Serve a previously built client locally. |
| `server/` | `cargo check` | Check the Rust code without linking an executable. |
| `server/` | `cargo build --release` | Build the optimized server in `target/release/`. |

## How to play

The 76-card deck has four colours. Each colour has two copies of numbers 1–8, one Draw Two, and one Reverse. Four Wild cards complete the deck. Each player starts with five cards, and a number card starts the discard pile.

1. **Match the discard.** Play a card of the active colour, the same number, the same action symbol, or a Wild.
2. **Resolve the card.** The server determines the next action using the table below.
3. **End the turn.** The server draws a replacement for the card played or discarded and passes play to the other side. When the deck runs low, the discard pile is shuffled back in, preserving its top card.

| Card or situation | What happens |
| --- | --- |
| Number 1–8 | Move one of your pieces starting on the corresponding rank or file. File A corresponds to 1 and H to 8. |
| Matching number with no available chess move | The card still counts as a match. Play it and confirm **End turn** if no piece can move. |
| Wild | Choose the next active colour, then move any of your pieces with an available move. |
| Draw Two | Select two more cards from your own hand to exchange. Their effects do not activate, and you skip the chess move. |
| Reverse | Currently consumes the turn. Undoing the opponent’s last chess move and restoring a captured king are still pending. |
| No matching card | Choose any card to discard. It goes beneath the current top card, leaves the match unchanged, and ends the turn without a chess move. |

Check does not restrict movement. Castling and en passant are available when their movement conditions are met. On promotion, choose a queen, rook, bishop, or knight. Emptying a hand does not win the game.

**Draws** occur when the card-only counter reaches 6, the halfmove clock reaches 100, or the fullmove number reaches 2048. A pawn move or capture resets the halfmove clock. Black’s chess moves advance the fullmove number. Card-only turns leave both chess clocks unchanged. The current Reverse implementation resets the card-only counter. King capture takes priority over a draw.

## How a turn travels

1. [Home](client/src/pages/Home.tsx) calls [rooms.ts](client/src/rooms.ts) to create or join a room. The browser stores the player’s seat information in `sessionStorage` and opens `/game?room=<room_id>`.
2. [SocketContext](client/src/hooooooooooks/SocketContext.tsx) connects to `/ws/<room_id>?player_id=<player_id>`. On join, reconnect, or explicit resync, the server sends a **FEN** (Forsyth–Edwards Notation) string describing the chess position.
3. The client expands the FEN placement into 64 squares. Both sides use `a1 = 0`, `h1 = 7`, and `h8 = 63`. Black sees the board in reverse display order. The square IDs stay the same.
4. The server checks the player and phase, validates a card, then restricts chess moves by their **origin**. Selecting a piece requests moves for its square. For promotion, several moves share a destination, so the picker sends the exact move for the chosen piece.
5. The server broadcasts the confirmed move as a `u32` to that room. Both clients apply it locally. Each then receives an updated state containing its own hand and the opponent’s card count. Errors and requested move lists go only to the requester.

### HTTP and WebSocket reference

| HTTP endpoint | Purpose |
| --- | --- |
| `POST /api/rooms/create` | Create a room with `player_id` and `room_type`. The UI uses `private`. |
| `POST /api/rooms/join` | Claim an open seat with `player_id` and `room_id`. |
| `POST /api/rooms/random` | Match a `player_id` with a waiting player or create a waiting room. |
| `GET /api/rooms/{room_id}` | Check whether a room exists. |
| `DELETE /api/rooms/{room_id}` | Remove a room and stop its game task. |

WebSocket requests are JSON objects with a `type` field. Hand indices start at zero.

| Request type | Other fields | Response or room event |
| --- | --- | --- |
| `get_state` | — | Private `state` including FEN |
| `play_card` | `index` | `card_played` |
| `choose_colour` | `colour` | `colour_chosen` |
| `discard_two` | `first`, `second` | `discarded_two` |
| `forced_discard` | `index` | `forced_discard` |
| `confirm_skip` | — | `skip_confirmed` |
| `send_moves` | `square` | Private `moves` with the origin and encoded choices |
| `movemade` | `move` | `move` with the confirmed encoding |

The Rust [encoder](server/src/chess/chess_move/def.rs) and TypeScript [decoder](client/src/component/chess/moveUtils.ts) share the same bit layout. Bits 0–5 hold the destination, 6–11 the origin, 12–14 the moving piece, 15–17 the captured piece, and 18–20 the promotion piece. Bits 21, 22, and 23 flag en passant, a double pawn step, and castling.

## Repository map

| Root entry | Purpose |
| --- | --- |
| [`README.md`](README.md) | Setup, rules, protocol, and source guide. |
| [`.gitignore`](.gitignore) | Excludes local environment files, client dependencies, builds, logs, and editor files. |
| [`client/`](client/) | React, TypeScript, Vite, and Tailwind CSS application. |
| [`server/`](server/) | Rust application using Axum, Tokio, and Serde for HTTP, WebSockets, and game state. |

The guide covers source files, assets, configuration, and lockfiles. Local dependencies and build outputs in `client/node_modules/`, `client/dist/`, and `server/target/` are generated.

## Client files

### [`client/`](client/)

The client root contains the browser entry point and development tools.

| File | Responsibility |
| --- | --- |
| [`index.html`](client/index.html) | Provides the React mount point, favicon, and entry script. |
| [`package.json`](client/package.json) | Lists frontend dependencies and the dev, build, lint, and preview commands. |
| [`package-lock.json`](client/package-lock.json) | Pins the npm dependency tree used by `npm ci`. |
| [`vite.config.ts`](client/vite.config.ts) | Enables React and Tailwind, reads the backend URL, and proxies HTTP and WebSocket traffic. |
| [`eslint.config.js`](client/eslint.config.js) | Configures linting for TypeScript, React hooks, and Fast Refresh. |
| [`tsconfig.json`](client/tsconfig.json) | References the application and Node TypeScript projects. |
| [`tsconfig.app.json`](client/tsconfig.app.json) | Configures type checking for the browser source in `src/`. |
| [`tsconfig.node.json`](client/tsconfig.node.json) | Configures type checking for the Node-based Vite configuration. |
| [`README.md`](client/README.md) | Contains the original React and Vite template notes. |

### [`client/public/`](client/public/)

Vite serves these static assets directly from the site root.

| File | Responsibility |
| --- | --- |
| [`favicon.svg`](client/public/favicon.svg) | Browser tab icon referenced by `index.html`. |
| [`icons.svg`](client/public/icons.svg) | SVG symbol collection from the starter project. |
| [`walnut.svg`](client/public/walnut.svg) | Wood-grain texture used behind the lobby and game table. |

[`client/public/pieces/`](client/public/pieces/) separates chess artwork into [`white/`](client/public/pieces/white/) and [`black/`](client/public/pieces/black/). The piece renderer selects a file by side and piece type.

| Piece | White artwork | Black artwork |
| --- | --- | --- |
| King | [`king.svg`](client/public/pieces/white/king.svg) | [`king.svg`](client/public/pieces/black/king.svg) |
| Queen | [`queen.svg`](client/public/pieces/white/queen.svg) | [`queen.svg`](client/public/pieces/black/queen.svg) |
| Rook | [`rook.svg`](client/public/pieces/white/rook.svg) | [`rook.svg`](client/public/pieces/black/rook.svg) |
| Bishop | [`bishop.svg`](client/public/pieces/white/bishop.svg) | [`bishop.svg`](client/public/pieces/black/bishop.svg) |
| Knight | [`knight.svg`](client/public/pieces/white/knight.svg) | [`knight.svg`](client/public/pieces/black/knight.svg) |
| Pawn | [`pawn.svg`](client/public/pieces/white/pawn.svg) | [`pawn.svg`](client/public/pieces/black/pawn.svg) |

### [`client/src/`](client/src/)

Application startup, routing, and the client side of the network protocol live here.

| File | Responsibility |
| --- | --- |
| [`main.tsx`](client/src/main.tsx) | Mounts React with Strict Mode and the browser router. |
| [`App.tsx`](client/src/App.tsx) | Routes `/home` and `/game` and redirects `/` to `/home`. |
| [`index.css`](client/src/index.css) | Imports Tailwind and defines board colour and sizing variables. Components use inline Tailwind classes. |
| [`rooms.ts`](client/src/rooms.ts) | Calls the room API, stores seat IDs for reconnects, and constructs the WebSocket URL. |
| [`gameTypes.ts`](client/src/gameTypes.ts) | Defines the server view, sides, game phases, and outgoing request types. |
| [`socketFuctions.ts`](client/src/socketFuctions.ts) | Exposes typed send functions for cards, colours, discards, skips, move requests, moves, and resync. |

### [`client/src/pages/`](client/src/pages/)

Each page corresponds to a browser route.

| File | Responsibility |
| --- | --- |
| [`Home.tsx`](client/src/pages/Home.tsx) | Offers private room creation, joining by ID, random matchmaking, and returning to a room. |
| [`Game.tsx`](client/src/pages/Game.tsx) | Resolves the room ID, mounts the game, cache, and socket providers, and displays the table. |

### [`client/src/hooooooooooks/`](client/src/hooooooooooks/)

React contexts share game data and the room connection across the table.

| File | Responsibility |
| --- | --- |
| [`GameContext.tsx`](client/src/hooooooooooks/GameContext.tsx) | Holds the private server view, board array, and last confirmed move. Applies snapshots and incremental updates. |
| [`MoveCacheContext.tsx`](client/src/hooooooooooks/MoveCacheContext.tsx) | Keeps encoded moves by origin square in a ref and exposes `getCache`, `setCache`, and `clearCache`. |
| [`SocketContext.tsx`](client/src/hooooooooooks/SocketContext.tsx) | Owns the WebSocket listeners, request timeouts, cache invalidation, connection status, and reconnect attempts. |

### [`client/src/component/`](client/src/component/)

These components render the table, player controls, and game feedback.

| File | Responsibility |
| --- | --- |
| [`GameTable.tsx`](client/src/component/GameTable.tsx) | Combines the board, piles, hands, and player bars. Chooses prompts and overlays from the server phase. |
| [`GameHeader.tsx`](client/src/component/GameHeader.tsx) | Provides home navigation, room ID copying, the rules dialog, and board resync. |
| [`WaitingRoom.tsx`](client/src/component/WaitingRoom.tsx) | Shows connection progress, random search, cancellation, and reconnect options. |
| [`PlayerBar.tsx`](client/src/component/PlayerBar.tsx) | Displays a player label, side, avatar, and space for the prompt or opponent hand. |
| [`Card.tsx`](client/src/component/Card.tsx) | Defines card face and colour types and draws the card front or knight-backed reverse in SVG. |
| [`CardPile.tsx`](client/src/component/CardPile.tsx) | Renders the layered stack, label, and detail shared by both piles. |
| [`Deck.tsx`](client/src/component/Deck.tsx) | Shows the face-down draw pile and remaining count. |
| [`DiscardPile.tsx`](client/src/component/DiscardPile.tsx) | Displays the current card and the chosen colour after a Wild. |
| [`OwnCards.tsx`](client/src/component/OwnCards.tsx) | Fans out the local hand and handles normal plays, forced discards, and two-card selection. |
| [`OpponentCards.tsx`](client/src/component/OpponentCards.tsx) | Renders card backs from the opponent’s hand count. |
| [`ColourPicker.tsx`](client/src/component/ColourPicker.tsx) | Offers the four colour choices after a Wild. |
| [`PromotionPicker.tsx`](client/src/component/PromotionPicker.tsx) | Presents the server-provided promotion options and submits the selected move. |
| [`GameNotification.tsx`](client/src/component/GameNotification.tsx) | Shows a dismissible error for the current player. |
| [`GameOver.tsx`](client/src/component/GameOver.tsx) | Displays the result, draw reason or king capture, and a link home. |
| [`leftSidebar.tsx`](client/src/component/leftSidebar.tsx) | Unused prototype for navigation, profile, and friends. |
| [`rightSidebar.tsx`](client/src/component/rightSidebar.tsx) | Unused placeholder for opponent and move information. |

### [`client/src/component/chess/`](client/src/component/chess/)

The board UI translates between server square IDs and what each player sees.

| File | Responsibility |
| --- | --- |
| [`chessboard.tsx`](client/src/component/chess/chessboard.tsx) | Orients the board, filters selectable origins, highlights destinations, opens promotion choices, and animates confirmed moves. |
| [`chesspiece.tsx`](client/src/component/chess/chesspiece.tsx) | Maps uppercase and lowercase piece letters to the corresponding SVG artwork. |
| [`helperFunctions.ts`](client/src/component/chess/helperFunctions.ts) | Parses FEN piece placement, expands empty squares, and places rank 1 first in the board array. |
| [`moveUtils.ts`](client/src/component/chess/moveUtils.ts) | Decodes packed moves and updates the array for moves, captures, promotion, castling, and en passant. |

## Server files

### [`server/`](server/)

Cargo manages the server executable and its dependencies.

| File | Responsibility |
| --- | --- |
| [`Cargo.toml`](server/Cargo.toml) | Defines the Rust 2024 package and its HTTP, async, serialization, randomization, and UUID dependencies. |
| [`Cargo.lock`](server/Cargo.lock) | Records resolved crate versions for reproducible builds. |
| [`.gitignore`](server/.gitignore) | Excludes Cargo build output, local environment files, and debugging artifacts. |

### [`server/src/`](server/src/)

The entry point wires the HTTP and WebSocket services to a shared room registry.

| File | Responsibility |
| --- | --- |
| [`main.rs`](server/src/main.rs) | Creates the registry, mounts the room routes and WebSocket handler, and starts the Axum listener. |
| [`error.rs`](server/src/error.rs) | Defines the error types and messages for FEN, chess, UNO, game phases, rooms, sockets, and server startup. |
| [`rules.rs`](server/src/rules.rs) | Contains commented design notes. Some describe future behaviour, including Reverse undo and king recovery. |

### [`server/src/room/`](server/src/room/)

The room layer manages membership and matchmaking. Each room owns its own game task.

| File | Responsibility |
| --- | --- |
| [`mod.rs`](server/src/room/mod.rs) | Declares the room handlers, manager, models, and routes. |
| [`models.rs`](server/src/room/models.rs) | Defines room types, IDs, player-to-seat mapping, capacity, and HTTP request and response bodies. The AI room type is reserved for future play. |
| [`manager.rs`](server/src/room/manager.rs) | Stores rooms, checks membership constraints, pairs random players, and updates the queue as hosts connect or leave. |
| [`handlers.rs`](server/src/room/handlers.rs) | Translates create, join, random, lookup, and removal requests into manager calls and JSON responses. |
| [`routes.rs`](server/src/room/routes.rs) | Maps HTTP methods and paths beneath `/api/rooms` to the room handlers. |

### [`server/src/socket/`](server/src/socket/)

The WebSocket layer routes each action to the game for that room.

| File | Responsibility |
| --- | --- |
| [`mod.rs`](server/src/socket/mod.rs) | Exposes the socket entry point and groups the internal handler and messages. |
| [`init.rs`](server/src/socket/init.rs) | Checks membership, reserves one connection per seat, runs the room’s ordered command loop, and sends presence and game updates. |
| [`handler.rs`](server/src/socket/handler.rs) | Parses requests, checks readiness and turn ownership, calls the game manager, and chooses private or room-wide delivery. |
| [`messages.rs`](server/src/socket/messages.rs) | Defines request and response formats and builds a separate `GameView` for each player, including optional FEN snapshots. |

### [`server/src/game/`](server/src/game/)

This layer combines UNO and chess. Card matching happens first. Chess mobility is checked only after a card is committed.

| File | Responsibility |
| --- | --- |
| [`mod.rs`](server/src/game/mod.rs) | Connects the manager, phases, card effects, and turn logic. |
| [`gameManager.rs`](server/src/game/gameManager.rs) | Owns the chessboard, move generator, UNO state, phase, and current card. Checks the origin mask and validates encoded moves before applying them. |
| [`gamePhase.rs`](server/src/game/gamePhase.rs) | Defines the phases, win and draw results, and draw reasons. |
| [`card_effects.rs`](server/src/game/card_effects.rs) | Builds rank and file masks and handles number cards, Wild choices, Draw Two exchanges, forced discards, skip confirmation, and temporary Reverse behaviour. |
| [`turn.rs`](server/src/game/turn.rs) | Starts and ends turns, draws replacements, expires en passant targets, changes sides, and evaluates wins and draw limits. |

### [`server/src/uno/`](server/src/uno/)

The card engine owns the deck, hands, discard pile, and matching rules.

| File | Responsibility |
| --- | --- |
| [`mod.rs`](server/src/uno/mod.rs) | Declares the UNO modules and keeps the matching implementation internal. |
| [`card.rs`](server/src/uno/card.rs) | Defines the four colours and the Number, Reverse, Draw Two, and Wild card variants. |
| [`uno_manager.rs`](server/src/uno/uno_manager.rs) | Initializes both hands and piles, finds matching hand indices, draws cards, and validates a play before removing it from the hand. |
| [`deck.rs`](server/src/uno/deck.rs) | Builds and shuffles the 76-card deck, draws cards, and recycles discards while preserving the top card. |
| [`hand.rs`](server/src/uno/hand.rs) | Defines the two player slots, deals the starting hands, and provides access to each hand. |
| [`discard.rs`](server/src/uno/discard.rs) | Selects a number card for the initial discard and updates the top card, active colour, and active number. |
| [`matching.rs`](server/src/uno/matching.rs) | Checks colour, number, action symbol, and Wild matches independently of chess movement. |

## Chess engine

### [`server/src/chess/`](server/src/chess/)

The engine represents the board with 64-bit bitboards. Each bit corresponds to one square. A mask selects a group of squares, such as a rank, file, or set of destinations.

| File | Responsibility |
| --- | --- |
| [`mod.rs`](server/src/chess/mod.rs) | Declares the chess submodules. |
| [`constants.rs`](server/src/chess/constants.rs) | Builds the diagonal and anti-diagonal masks used for sliding moves. |
| [`util.rs`](server/src/chess/util.rs) | Prints bitboards, extracts the next occupied square, and converts algebraic coordinates to square IDs. |

### [`server/src/chess/base/`](server/src/chess/base/)

These types define the board coordinates, pieces, and bit operations used throughout the engine.

| File | Responsibility |
| --- | --- |
| [`mod.rs`](server/src/chess/base/mod.rs) | Declares the base types and helper modules. |
| [`bitboards.rs`](server/src/chess/base/bitboards.rs) | Wraps a 64-bit integer and implements bit operations, shifts, bit counts, and removal of the least significant set bit. |
| [`square.rs`](server/src/chess/base/square.rs) | Defines the 64 squares, names, one-square masks, and index, rank, and file conversions. |
| [`file.rs`](server/src/chess/base/file.rs) | Defines files A–H and their bitboard masks. |
| [`rank.rs`](server/src/chess/base/rank.rs) | Defines ranks 1–8 and their bitboard masks. |
| [`piece.rs`](server/src/chess/base/piece.rs) | Defines piece IDs, the empty-square value, piece checks, and FEN letter conversion. |
| [`side.rs`](server/src/chess/base/side.rs) | Represents White and Black and provides side indexing and switching. |
| [`castling_permissions.rs`](server/src/chess/base/castling_permissions.rs) | Defines castling rights and the squares that must be empty for each castle. |
| [`bits.rs`](server/src/chess/base/bits.rs) | Empty placeholder. Current bit operations are in `bitboards.rs`. |
| [`pieceList.rs`](server/src/chess/base/pieceList.rs) | Empty placeholder. The board currently stores the piece array directly. |

### [`server/src/chess/board/`](server/src/chess/board/)

This folder stores the position and the information needed to update or restore it.

| File | Responsibility |
| --- | --- |
| [`mod.rs`](server/src/chess/board/mod.rs) | Declares the board, game state, history, position helpers, and hashing modules. |
| [`board.rs`](server/src/chess/board/board.rs) | Stores piece and side bitboards, the square-indexed piece list, history, and hash data. Initializes derived position data. |
| [`gamestate.rs`](server/src/chess/board/gamestate.rs) | Tracks the active side, castling rights, en passant square, clocks, position key, and recorded move. Defines the two chess clock limits. |
| [`history.rs`](server/src/chess/board/history.rs) | Defines chess history as a growable vector of saved `GameState` values. |
| [`support_func.rs`](server/src/chess/board/support_func.rs) | Queries occupancy, pieces, king squares, and en passant eligibility and provides board reset and coordinate helpers. |
| [`zobrist.rs`](server/src/chess/board/zobrist.rs) | Generates deterministic keys for pieces, castling rights, the active side, and en passant. |

### [`server/src/chess/fen_strings/`](server/src/chess/fen_strings/)

Forsyth–Edwards Notation (FEN) describes a position in six fields. The server can read a starting position and write a snapshot for clients.

| File | Responsibility |
| --- | --- |
| [`mod.rs`](server/src/chess/fen_strings/mod.rs) | Declares the FEN reader and writer. |
| [`reading_funcs.rs`](server/src/chess/fen_strings/reading_funcs.rs) | Loads the default starting position or a supplied FEN, validates the fields, and initializes the board. |
| [`creating_func.rs`](server/src/chess/fen_strings/creating_func.rs) | Serializes piece placement, side to move, castling rights, en passant, halfmove clock, and fullmove number. |

### [`server/src/chess/move_generation/`](server/src/chess/move_generation/)

This layer calculates destination squares. It returns bitboards that the move-building layer converts into individual moves.

| File | Responsibility |
| --- | --- |
| [`mod.rs`](server/src/chess/move_generation/mod.rs) | Declares the active initialization, generator, slider, non-slider, and result modules. |
| [`init.rs`](server/src/chess/move_generation/init.rs) | Precomputes attack masks for kings, knights, and pawns of both colours. |
| [`move_generator.rs`](server/src/chess/move_generation/move_generator.rs) | Builds the move generator and exposes the precomputed masks. The square-attack check is currently a stub. |
| [`non_slider_moves.rs`](server/src/chess/move_generation/non_slider_moves.rs) | Computes king, knight, and pawn moves, including castling, double pushes, and en passant. |
| [`slider_moves.rs`](server/src/chess/move_generation/slider_moves.rs) | Uses occupancy and line masks to calculate rook, bishop, and queen moves up to blockers. |
| [`structs.rs`](server/src/chess/move_generation/structs.rs) | Defines the move generator’s tables and the destination sets returned for each piece family. |
| [`magic_numbers.rs`](server/src/chess/move_generation/magic_numbers.rs) | Comment-only placeholder for a possible future sliding-piece implementation. It is outside the active module tree. |

### [`server/src/chess/chess_move/`](server/src/chess/chess_move/)

This layer turns destinations into encoded moves and applies them to the board.

| File | Responsibility |
| --- | --- |
| [`mod.rs`](server/src/chess/chess_move/mod.rs) | Declares the move encoding, dispatcher, move lists, execution, and update helpers. |
| [`def.rs`](server/src/chess/chess_move/def.rs) | Packs and unpacks `ChessMove` values and contains the existing encoding checks. |
| [`get_moves.rs`](server/src/chess/chess_move/get_moves.rs) | Dispatches an origin square to its piece handler, builds moves from destination masks, and emits four choices for each promotion destination. |
| [`structs.rs`](server/src/chess/chess_move/structs.rs) | Defines piece-specific move lists for quiet moves, captures, pawn pushes, and castling. |
| [`move_play.rs`](server/src/chess/chess_move/move_play.rs) | Applies moves, saves previous states, implements chess-level unmake, and detects king capture. Reverse does not yet invoke unmake. |
| [`support_funcs.rs`](server/src/chess/chess_move/support_funcs.rs) | Updates pieces, castling rights, en passant, and the active side while maintaining the incremental position key. |
