use rand::RngExt;
use web_time::{Duration, Instant};

use shakmaty::Color;

use crate::{
    app::player::PlayerData,
    state::trainer_state::{
        MoveFeedback,
        TrainerMode::{self},
        TrainerState,
    },
    trainer::{
        board::Board,
        openings::{Line, Opening, Openings},
        ui::UI,
    },
};

pub mod board;
pub mod input;
pub mod moves;
pub mod openings;
pub mod ui;

pub struct Trainer {
    pub board: Board,
    pub openings: Openings,
    pub state: TrainerState,
    pub ui: UI,
}

impl Trainer {
    pub fn new(openings: Openings) -> Self {
        Self {
            board: Board::default(),
            openings,
            state: TrainerState::default(),
            ui: UI::default(),
        }
    }

    pub fn start(&mut self, line_index: usize) {
        self.state.current_line_index = line_index;
    }

    pub fn prepare_black_player(&mut self, bot_move_delay: u64) {
        self.state.mode.selected_color = Color::Black;
        self.board.is_flipped = true;
        self.state.bot_should_move = true;

        self.state.bot_move_at = Some(Instant::now() + Duration::from_millis(bot_move_delay));
    }

    pub fn current_line(&self) -> Option<&Line> {
        let opening_name = self.state.current_opening_name.as_deref()?;

        self.openings
            .get_line(opening_name, self.state.current_line_index)
    }

    pub fn current_opening(&self) -> Option<&Opening> {
        let name = self.state.current_opening_name.as_deref()?;
        self.openings.get_opening(name)
    }

    pub fn current_instruction(&self) -> (String, String) {
        let Some(opening_name) = self.state.current_opening_name.as_deref() else {
            return (String::from(""), String::from(""));
        };

        let instruction = self.openings.get_instruction(
            opening_name,
            self.state.current_line_index,
            self.state.current_instruction_index,
        );

        (instruction.0, instruction.1)
    }

    pub fn find_next_uncompleted_line(&mut self, player_data: &PlayerData) {
        let Some(opening_name) = &self.state.current_opening_name else {
            return;
        };
        let Some(opening) = self.openings.get_opening(opening_name) else {
            return;
        };

        let next = opening.lines.iter().enumerate().find(|(_, line)| {
            let is_completed = player_data
                .openings
                .get(opening_name)
                .and_then(|opening_stats| opening_stats.lines.get(&line.name))
                .is_some_and(|line_stats| line_stats.completed);

            !is_completed
        });

        if let Some((index, _line)) = next {
            self.state.current_line_index = index;
        }
    }

    /// Reset board state and reset opening state related only to the line
    pub fn next_line(&mut self, player_data: &PlayerData) {
        self.board.reset();

        match self.state.mode.selected_mode {
            TrainerMode::Drill => {
                // Set a random next line
                let opening = self
                    .openings
                    .get_opening(self.state.current_opening_name.clone().unwrap().as_str());
                let line_count: usize = opening.unwrap().lines.len();

                // If no mistakes were made, increment current streak
                if !self.state.made_wrong_move {
                    self.state.current_streak += 1;
                } else {
                    self.state.current_streak = 0;
                }

                self.state.random_line(line_count);
                self.state.reset_line_progress();
            }
            TrainerMode::Learn => {
                self.find_next_uncompleted_line(player_data);
                self.state.reset_line_progress();
            }
        }

        self.state.made_wrong_move = false;
        self.state.wrong_moves = 0;
    }

    pub fn random_line(&mut self, opening_index: usize, previous: Option<usize>) -> Option<usize> {
        let (_, opening) = self.openings.get_opening_by_index(opening_index)?;
        let count = opening.lines.len();
        match count {
            0 => None,
            1 => Some(0),
            _ => loop {
                let i = rand::rng().random_range(0..count);
                if Some(i) != previous {
                    break Some(i);
                }
            },
        }
    }

    pub fn replay_line(&mut self) {
        self.state.made_wrong_move = false;
        self.board.reset();
        self.state.reset_line_progress();
    }

    pub fn undo_move(&mut self) {
        self.board.undo_move();
        self.ui.undo_cursor();
    }

    pub fn is_completed(&self) -> bool {
        let Some(line) = self.current_line() else {
            return false;
        };

        line.is_completed(self.state.current_move_index)
    }

    pub fn is_input_blocked(&self) -> bool {
        self.state.bot_move_at.is_some()
            || self.state.undo_move_at.is_some()
            || self.state.next_line_at.is_some()
            || self.is_completed()
    }

    pub fn is_player_turn(&self) -> bool {
        self.current_opening().is_some_and(|opening| {
            !self.is_completed() && self.board.side_to_move() == opening.player_color()
        })
    }

    pub fn wrong_move(&self) -> bool {
        matches!(self.state.move_feedback, Some(MoveFeedback::Incorrect(_)))
    }

    pub fn current_move_san(&self) -> Option<String> {
        if !self.is_player_turn() {
            return None;
        }

        let line = self.current_line()?;
        let uci = line.move_uci(self.state.current_move_index);
        self.board.uci_to_san(uci)
    }

    pub fn bot_color(&self) -> Color {
        self.state.mode.selected_color.other()
    }

    pub fn progress(&self) -> Option<(usize, usize)> {
        let player = self.current_opening()?.player_color();
        let line = self.current_line()?;

        Some(line.player_progress(player, self.state.current_move_index))
    }
}
