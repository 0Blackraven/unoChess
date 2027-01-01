import type { CardFace, Colour } from "./component/Card"

export type Side = "white" | "black"
export type Discards = { cards: CardFace[]; indices: number[]; reversePlayed: boolean }
export type Phase = "king_recovery"
  | "uno_turn" | "chess_turn" | "wild_turn" | "draw_two_turn"
  | "forced_discard" | "skip_chess_turn" | "turn_complete" | "game_over"

export type GameView = {
  type: "state"
  ready: boolean
  fen?: string
  role: Side
  active_side: Side
  phase: Phase
  result: Side | "draw" | null
  draw_reason: "card_only" | "halfmove_limit" | "fullmove_limit" | null
  current_card: CardFace
  active_colour: Colour | null
  active_number: number | null
  white_count: number
  black_count: number
  deck_count: number
  halfmove_clock: number
  fullmove_number: number
  consecutive_card_plays: number
  hand: CardFace[]
  playable_cards?: number[]
  message?: string
}

export type GameRequest =
  | { type: "get_state" | "confirm_skip" }
  | { type: "play_card" | "forced_discard"; index: number }
  | { type: "choose_colour"; colour: Colour }
  | { type: "discard_two"; first: number; second: number }
  | { type: "send_moves"; square: number }
  | { type: "movemade"; move: number }
