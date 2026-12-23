use shakmaty::{
    Chess, Color, Move, Position, Role, Square,
    san::{San, SanPlus},
    uci::UciMove,
};

pub struct Board {
    // History of player moves
    pub move_history: Vec<Move>,
    /// Historic of the past gameboards states.
    /// The last position is the current position.
    pub position_history: Vec<Chess>,
    // Track if the board is currently flipped
    pub is_flipped: bool,
    pub player_turn: Color,
}

impl Default for Board {
    fn default() -> Self {
        Self {
            move_history: Vec::new(),
            position_history: vec![Chess::default()],
            is_flipped: false,
            player_turn: Color::White,
        }
    }
}

impl Board {
    pub fn reset(&mut self) {
        self.position_history = vec![Chess::default()];
        self.move_history = Vec::new();
        self.is_flipped = false;
    }

    pub fn position_ref(&self) -> &Chess {
        self.current_position().unwrap_or_else(|| {
            panic!("Position history is empty: board was not initialized correctly")
        })
    }

    /// Gets a read-only reference to the current position, or None if history is empty
    /// If navigating history, returns the position at history_position_index.
    pub fn current_position(&self) -> Option<&Chess> {
        self.position_history.last()
    }

    /// The side to move in the currently viewed position.
    /// Follows `history_position_index` when navigating history.
    pub fn side_to_move(&self) -> Color {
        self.position_ref().turn()
    }

    pub fn switch_player_turn(&mut self) {
        match self.player_turn {
            Color::White => self.player_turn = Color::Black,
            Color::Black => self.player_turn = Color::White,
        }
    }

    pub fn execute_move(&mut self, from: Square, to: Square) -> Option<Move> {
        let chess = self.position_ref().clone();

        // Find matching legal move
        let legal_moves = chess.legal_moves();

        let matching_move = legal_moves
            .iter()
            .find(|m| m.from() == Some(from) && m.to() == to);

        let Some(shakmaty_move) = matching_move else {
            return None; // not a legal move
        };

        match chess.play(*shakmaty_move) {
            Ok(new_chess) => {
                self.position_history.push(new_chess);
                self.move_history.push(*shakmaty_move);
                Some(*shakmaty_move)
            }

            Err(e) => {
                log::error!("Failed to play move {} -> {}: {}", from, to, e);
                None
            }
        }
    }

    pub fn undo_move(&mut self) {
        self.position_history.pop();
        self.move_history.pop();
    }

    /// Get piece type at a coordinate (handles flipped board)
    pub fn get_role_at_square(&self, square: &Square) -> Option<Role> {
        self.position_ref()
            .board()
            .piece_at(*square)
            .map(|p| p.role)
    }

    /// Get the color of a piece on a given square
    pub fn get_piece_color_at_square(&self, square: &Square) -> Option<Color> {
        let piece = self.position_ref().board().piece_at(*square);
        piece.map(|p| p.color)
    }

    pub fn legal_moves(&self, square: &Square) -> Vec<Square> {
        self.position_ref()
            .clone()
            .legal_moves()
            .iter()
            .filter(|m| m.from() == Some(*square))
            .map(|m| m.to())
            .collect()
    }

    /// Returns the from and to squares of the last move played, or `None` if no move has been made.
    pub fn last_move(&self) -> (Option<Square>, Option<Square>) {
        if self.move_history.is_empty() {
            return (None, None);
        }

        let Some(last_move) = self.move_history.last() else {
            return (None, None);
        };

        let last_move_from = last_move.from();
        let last_move_to = Some(last_move.to());

        (last_move_from, last_move_to)
    }

    pub fn uci_to_san(&self, uci_str: &str) -> Option<String> {
        let uci: UciMove = uci_str.parse().ok()?;

        let Some(pos) = self.current_position() else {
            return None;
        };
        let m = uci.to_move(pos).ok()?;
        let san = SanPlus::from_move(pos.clone(), m);

        Some(san.to_string())
    }

    pub fn move_to_sanplus(&self, move_index: usize) -> Option<SanPlus> {
        if move_index >= self.move_history.len() || move_index >= self.position_history.len() {
            return None;
        }

        let pos = self.position_history.get(move_index)?;
        let m = self.move_history.get(move_index)?;

        Some(SanPlus::from_move(pos.clone(), *m))
    }

    pub fn move_to_san(&self, move_index: usize) -> String {
        if move_index >= self.move_history.len() || move_index >= self.position_history.len() {
            return String::new();
        }

        // Get the position before this move was made
        let position = &self.position_history[move_index];
        let chess_move = &self.move_history[move_index];

        // Convert to SAN using shakmaty
        let san = San::from_move(position, *chess_move);
        san.to_string()
    }
}
