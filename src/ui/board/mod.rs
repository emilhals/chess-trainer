use ratatui::{Frame, layout::Rect};
use shakmaty::Square;

use crate::{
    app::coord::Coord,
    settings::Settings,
    skin::Skin,
    state::{click_regions::ClickRegions, trainer_state::MoveFeedback},
    trainer::board::Board,
    ui::board::render::render_grid,
};

pub mod cell;
pub mod helper;
pub mod pieces;
pub mod render;

#[derive(Debug, Copy, Clone, Default)]
pub struct BoardState {
    pub selected_square: Option<Square>,
    pub cursor_coords: Coord,
    pub move_feedback: Option<MoveFeedback>,
}

pub fn render(
    frame: &mut Frame<'_>,
    area: Rect,
    board: &Board,
    skin: &Skin,
    state: BoardState,
    regions: &mut ClickRegions,
    settings: &Settings,
) {
    render_grid(area, frame, board, skin, state, regions, settings)
}
