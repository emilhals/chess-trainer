use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
};

use crate::{
    app::coord::Coord,
    settings::Settings,
    skin::Skin,
    state::click_regions::{ClickRegions, ClickTarget},
    trainer::{board::Board, ui::CellRenderContext},
    ui::board::{BoardState, cell::render_single_cell, helper::legal_moves},
};

pub(super) fn render_grid(
    area: Rect,
    frame: &mut Frame<'_>,
    board: &Board,
    skin: &Skin,
    state: &BoardState,
    regions: &mut ClickRegions,
    settings: &Settings,
) {
    let cell_height = area.height / 8;
    let cell_width = area.width / 8;

    let col_constraints = (0..8).map(|_| Constraint::Length(cell_width));
    let row_constraints = (0..8).map(|_| Constraint::Length(cell_height));

    let horizontal = Layout::horizontal(col_constraints);
    let vertical = Layout::vertical(row_constraints);

    let cells = area
        .layout_vec(&vertical)
        .into_iter()
        .flat_map(|row| row.layout_vec(&horizontal));

    let (last_move_from, last_move_to) = board.last_move();
    let legal_moves = legal_moves(board, state.selected_square);

    for (index, cell) in cells.enumerate() {
        let i = (index / 8) as u8;
        let j = (index % 8) as u8;

        let ctx = CellRenderContext {
            board,
            i,
            j,
            square: cell,
            actual_square: state.selected_square,
            last_move_from,
            last_move_to,
            legal_moves: &legal_moves,
        };

        regions.push(cell, ClickTarget::Square(Coord::new(i, j)));
        render_single_cell(frame, &ctx, skin, state, settings);
    }
}
