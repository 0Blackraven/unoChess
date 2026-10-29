use crate::game::board::gamestate::GameState;

#[derive(Clone, Copy)]
pub struct History {
    list: [GameState; 500], // 500 is the max number of moves in a chess game 
    count: usize,
}