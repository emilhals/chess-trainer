use shakmaty::Color;

use crate::{app::App, state::trainer_state::TrainerMode};

#[derive(Debug)]
pub struct LineSelection {
    pub count: usize,
    pub next: Option<usize>,
}

impl App {
    pub fn start_trainer(&mut self, opening_index: usize) {
        let Some((name, opening)) = self.trainer.openings.get_opening_by_index(opening_index)
        else {
            return;
        };

        let opening_name = name.to_owned();
        let player_color = opening.player_color();

        let line_index = match self.trainer.state.mode.selected_mode {
            TrainerMode::Learn => self.line_to_start(),
            TrainerMode::Drill => self.trainer.random_line(opening_index, None),
        };
        let Some(line_index) = line_index else {
            return;
        };

        self.trainer.state.reset();
        self.trainer.board.reset();

        match player_color {
            Color::White => {
                self.trainer.board.player_turn = Color::White;
            }
            Color::Black => {
                self.trainer
                    .prepare_black_player(self.settings.bot_move_delay);
            }
        }

        self.trainer.state.current_opening_name = Some(opening_name);
        self.trainer.start(line_index);

        self.ui_state.go_to_trainer_view();
    }

    pub fn selected_opening_lines(&self) -> Option<LineSelection> {
        let index = self.ui_state.opening_list.selected()?;
        let (name, opening) = self.trainer.openings.get_openings().nth(index)?;

        let next = opening
            .lines
            .iter()
            .position(|line| !self.player_data.is_line_completed(name, &line.name));

        Some(LineSelection {
            count: opening.lines.len(),
            next,
        })
    }

    pub fn line_to_start(&self) -> Option<usize> {
        let lines = self.selected_opening_lines()?;
        if lines.count == 0 {
            return None;
        }

        let line = self.ui_state.selected_line.or(lines.next).unwrap_or(0);
        Some(line.min(lines.count - 1))
    }

    pub fn reset_home(&mut self) {
        self.ui_state.go_to_home_view();
        self.trainer.state.reset();
        self.trainer.board.reset();
    }
}
