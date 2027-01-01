# unoChess

unoChess is a real-time, two-player multiplayer game that combines the strategy of Chess with the card mechanics of UNO. Instead of freely moving any chess piece, players use cards to determine which moves are available during their turn. Number cards restrict movement to a particular rank or file, while special cards introduce additional game mechanics.

The game uses a custom bitboard-based chess engine written in Rust, a server-authoritative game manager, and WebSockets for real-time communication between players.

## Tech Stack

- **Frontend:** React, TypeScript, Tailwind CSS, Vite
- **Backend:** Rust, Axum, Tokio
- **Communication:** REST APIs and native WebSockets
- **Chess engine:** Custom bitboards, magic bitboards, FEN and Zobrist hashing

## Local Setup

### Prerequisites

- Node.js 24 and npm
- Rust stable (with support for the 2024 edition) and Cargo
- Git

### 1. Clone the repository

```bash
git clone https://github.com/0Blackraven/unoChess.git
cd unoChess
```

### 2. Start the backend

```bash
cd server
cargo run
```

The server runs at `http://127.0.0.1:8080`.

For an optimized build, use `cargo run --release`.

### 3. Start the frontend

Open another terminal from the repository root:

```bash
cd client
npm ci
npm run dev
```

Open `http://localhost:5173` (or the URL printed by Vite).

Vite proxies room API requests and WebSocket connections to the Rust server. No environment file is required for the default local setup. To use a different backend, create `client/.env.local`:

```env
VITE_BACKEND_URL=http://127.0.0.1:8080
```

### 4. Play a game

Create a room and share its room ID with another player, or use random matchmaking. For local multiplayer testing, use two independent browser sessions (for example, a normal and an incognito window).

## Folder Structure

```text
unoChess/
├── client/                         # React frontend
│   ├── public/                     # Static assets
│   │   ├── pieces/                 # Chess piece SVG assets
│   │   │   ├── black/              # Black chess pieces
│   │   │   └── white/              # White chess pieces
│   │   └── walnut.svg              # Game table background texture
│   ├── src/
│   │   ├── component/              # Reusable game UI components
│   │   │   ├── chess/              # Chessboard rendering and interaction
│   │   │   │   ├── chessboard.tsx   # Board and move interaction
│   │   │   │   ├── chesspiece.tsx   # Individual chess piece rendering
│   │   │   │   ├── helperFunctions.ts # FEN parsing and board helpers
│   │   │   │   └── moveUtils.ts    # Encoded chess move utilities
│   │   │   ├── Card.tsx            # UNO card faces and card backs
│   │   │   ├── CardPile.tsx        # Shared card pile presentation
│   │   │   ├── ColourPicker.tsx    # Wild card colour selection
│   │   │   ├── Deck.tsx            # Remaining deck display
│   │   │   ├── DiscardPile.tsx     # Current discarded card display
│   │   │   ├── GameHeader.tsx      # Navigation, room ID and rules dialog
│   │   │   ├── GameNotification.tsx # Game error notifications
│   │   │   ├── GameOver.tsx        # Win, loss and draw screen
│   │   │   ├── GameTable.tsx       # Main responsive game layout
│   │   │   ├── OpponentCards.tsx   # Opponent's hidden cards and count
│   │   │   ├── OwnCards.tsx        # Player hand and card selection
│   │   │   ├── PlayerBar.tsx       # Player information and turn status
│   │   │   ├── PromotionPicker.tsx # Pawn promotion selection
│   │   │   ├── WaitingRoom.tsx     # Waiting and connection UI
│   │   │   ├── leftSidebar.tsx     # Left sidebar component
│   │   │   └── rightSidebar.tsx    # Right sidebar component
│   │   ├── hooooooooooks/          # React contexts and shared game state
│   │   │   ├── GameContext.tsx     # Board and game state management
│   │   │   ├── MoveCacheContext.tsx # Caches available chess moves
│   │   │   └── SocketContext.tsx   # WebSocket lifecycle and synchronization
│   │   ├── pages/                  # Application pages
│   │   │   ├── Game.tsx            # Game page
│   │   │   └── Home.tsx            # Room creation and joining page
│   │   ├── App.tsx                 # Application routing and composition
│   │   ├── gameTypes.ts            # Game state and protocol types
│   │   ├── index.css               # Global styles
│   │   ├── main.tsx                # React entry point
│   │   ├── rooms.ts                # Room API calls and player session IDs
│   │   └── socketFuctions.ts       # WebSocket game action helpers
│   ├── index.html                  # HTML entry point
│   ├── package.json                # Dependencies and npm scripts
│   ├── package-lock.json           # Locked npm dependency versions
│   ├── eslint.config.js            # Linting configuration
│   ├── tsconfig*.json              # TypeScript configurations
│   ├── vite.config.ts              # Vite setup and backend proxy
│   └── README.md                   # Client documentation
│
├── server/                         # Rust backend
│   ├── src/
│   │   ├── chess/                  # Custom chess engine
│   │   │   ├── base/               # Fundamental chess types and bitboards
│   │   │   │   ├── bitboards.rs    # Bitboard representation and operations
│   │   │   │   ├── bits.rs         # Bit manipulation helpers
│   │   │   │   ├── castling_permissions.rs # Castling rights
│   │   │   │   ├── file.rs         # Chessboard files
│   │   │   │   ├── piece.rs        # Chess piece types
│   │   │   │   ├── pieceList.rs    # Piece list representation
│   │   │   │   ├── rank.rs         # Chessboard ranks
│   │   │   │   ├── side.rs         # White and black sides
│   │   │   │   └── square.rs       # Chessboard square representation
│   │   │   ├── board/              # Board state and position tracking
│   │   │   │   ├── board.rs        # Main chessboard representation
│   │   │   │   ├── gamestate.rs    # Turn, castling and move counters
│   │   │   │   ├── history.rs      # Previous game states
│   │   │   │   ├── support_func.rs # Board helper functions
│   │   │   │   └── zobrist.rs      # Position hashing
│   │   │   ├── chess_move/         # Move representation and execution
│   │   │   │   ├── def.rs          # Move definitions and constants
│   │   │   │   ├── get_moves.rs    # Available move retrieval
│   │   │   │   ├── move_play.rs    # Applying chess moves
│   │   │   │   ├── structs.rs      # Chess move data structures
│   │   │   │   └── support_funcs.rs # Move-related helper functions
│   │   │   ├── fen_strings/        # FEN serialization and parsing
│   │   │   │   ├── creating_func.rs # Generates FEN strings
│   │   │   │   └── reading_funcs.rs # Reads FEN strings
│   │   │   ├── move_generation/   # Bitboard-based move generation
│   │   │   │   ├── init.rs         # Initializes move generation tables
│   │   │   │   ├── magic_numbers.rs # Magic bitboard constants
│   │   │   │   ├── move_generator.rs # Main move generation interface
│   │   │   │   ├── non_slider_moves.rs # Pawn, knight and king moves
│   │   │   │   ├── slider_moves.rs # Bishop, rook and queen moves
│   │   │   │   └── structs.rs      # Move generation data structures
│   │   │   ├── constants.rs        # Shared chess constants
│   │   │   └── util.rs             # General chess utilities
│   │   ├── uno/                    # UNO card engine
│   │   │   ├── card.rs             # Card types, colours and values
│   │   │   ├── deck.rs             # Deck creation, shuffling and drawing
│   │   │   ├── discard.rs          # Discard pile management
│   │   │   ├── hand.rs             # Player hands and card ownership
│   │   │   ├── matching.rs         # Card matching rules
│   │   │   └── uno_manager.rs      # UNO game state and card operations
│   │   ├── game/                   # Combined Chess and UNO game logic
│   │   │   ├── card_effects.rs     # Card effects on gameplay
│   │   │   ├── gameManager.rs      # Coordinates both engines
│   │   │   ├── gamePhase.rs        # Game phase definitions
│   │   │   ├── history.rs          # Pre-move FEN snapshots and Reverse handling
│   │   │   └── turn.rs             # Turn progression and transitions
│   │   ├── room/                   # Multiplayer room management
│   │   │   ├── handlers.rs         # Room API request handlers
│   │   │   ├── manager.rs          # Room registry and player management
│   │   │   ├── models.rs           # Room data structures
│   │   │   └── routes.rs           # Room API routes
│   │   ├── socket/                 # Real-time WebSocket communication
│   │   │   ├── handler.rs          # Processes incoming game requests
│   │   │   ├── init.rs             # Connections and per-room game tasks
│   │   │   └── messages.rs         # Requests, responses and player views
│   │   ├── error.rs                # Backend error definitions
│   │   ├── rules.rs                # Shared game rules
│   │   └── main.rs                 # Axum server entry point
│   ├── Cargo.toml                  # Rust dependencies and package metadata
│   └── Cargo.lock                  # Locked Rust dependency versions
│
├── .gitignore                      # Files excluded from version control
└── README.md                       # Project documentation
```

Rust `mod.rs` files declare and organize their respective modules. Generated build directories, individual piece assets and routine ignore files are omitted from the tree for readability.

## Current Status

The combined game logic and multiplayer interface are implemented. Reverse restores the position before the opponent’s last chess move or Reverse, undoing later chess moves while preserving card plays and draws. A matching Reverse can save a captured king. End-to-end testing and deployment remain to be completed.
