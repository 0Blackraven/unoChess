use crate::chess::board::gamestate::GameState;

#[derive(Clone, Copy)]
pub struct History {
    pub list: [GameState; 500], // 500 is the max number of moves in a chess chess 
    pub count: usize,
}

impl History {
    pub fn new() -> Self {
        Self {
            list: [GameState::new(); 500],
            count: 0 
        }
    }

    pub fn push_gameState(&mut self, g: GameState) {
        self.list[self.count] = g;
        self.count += 1;
    }

    pub fn pop_gameState(&mut self) -> Option<GameState> {
        if self.count > 0 {
            self.count -= 1;
            Some(self.list[self.count])
        } else {
            None
        }
    }

    pub fn get_gameState_by_index(&self, index: usize) -> &GameState {
        &self.list[index]
    }

    pub fn get_history_len(self) -> usize {
        self.count
    }

    pub fn clear(&mut self) {
        self.count = 0; // Not getting rid of history gamestate just managing them using count
    }
}