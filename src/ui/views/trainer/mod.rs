pub mod panel;
pub mod sidebar;

use std::cmp;

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Margin, Rect, Spacing::Overlap},
    style::{Modifier, Style},
    symbols::merge::MergeStrategy,
    widgets::{Block, Padding},
};

use crate::{
    app::App,
    state::click_regions::ClickRegions,
    ui::board::{self, BoardState},
};

const SIDEBAR_MIN: u16 = 22;
const SIDEBAR_MAX: u16 = 60;
/// Width of a square relative to its height (pieces are drawn 5:2).
const SQUARE_RATIO_W: u16 = 5;
const SQUARE_RATIO_H: u16 = 2;
const BORDER: u16 = 1;
const BOARD_PADDING: u16 = 1;
/// Columns the board column loses to borders and padding.
const BOARD_INSET_W: u16 = 2 * BORDER + 2 * BOARD_PADDING;
/// Rows the board column loses to the top and bottom bar borders.
const BOARD_INSET_H: u16 = 2 * BORDER;

pub fn render_trainer_ui(
    app: &mut App,
    frame: &mut Frame<'_>,
    area: Rect,
    regions: &mut ClickRegions,
) {
    let Some(skin) = app.skins.get(&app.settings.selected_skin) else {
        return;
    };

    let Some(opening_name) = &app.trainer.state.current_opening_name else {
        return;
    };

    let [top, main, bottom] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(0),
        Constraint::Length(3),
    ])
    .spacing(Overlap(1))
    .areas(area);

    let border_style = Style::new().add_modifier(Modifier::DIM);

    let area_block = Block::bordered().border_style(border_style);
    let top_block = Block::bordered()
        .border_style(border_style)
        .merge_borders(MergeStrategy::Exact);
    let bottom_block = Block::bordered()
        .border_style(border_style)
        .merge_borders(MergeStrategy::Exact);
    let sidebar_block = Block::bordered()
        .border_style(border_style)
        .padding(Padding::horizontal(1))
        .merge_borders(MergeStrategy::Exact);

    let total_lines = app
        .trainer
        .openings
        .get_opening(opening_name)
        .map_or(0, |opening| opening.lines.len());
    panel::render_top(
        frame,
        top_block.inner(top),
        opening_name,
        app.trainer.state.current_line_index,
        total_lines,
        &app.trainer.state.mode.selected_mode.to_string(),
    );
    panel::render_bottom(
        frame,
        bottom_block.inner(bottom),
        app.trainer.is_completed(),
    );

    // +1: the divider column is counted in both column widths.
    let total_width = main.width + 1;

    let max_square_height = (main.height.saturating_sub(BOARD_INSET_H)) / 8;
    let max_square_width = total_width.saturating_sub(SIDEBAR_MIN + BOARD_INSET_W) / 8;

    let cell_height = cmp::min(
        max_square_width * SQUARE_RATIO_H / SQUARE_RATIO_W,
        max_square_height,
    );
    let cell_width = cell_height * SQUARE_RATIO_W / SQUARE_RATIO_H;

    let board_width = cell_width * 8;
    let board_height = cell_height * 8;

    let side_width = total_width
        .saturating_sub(board_width + BOARD_INSET_W)
        .clamp(SIDEBAR_MIN, SIDEBAR_MAX);

    let [board_column, side_area] =
        Layout::horizontal([Constraint::Fill(1), Constraint::Length(side_width)])
            .spacing(Overlap(1))
            .areas(main);

    let grid = board_column
        .inner(Margin::new(BORDER + BOARD_PADDING, BORDER))
        .centered(
            Constraint::Length(board_width),
            Constraint::Length(board_height),
        );

    let board_state = BoardState {
        selected_square: app.trainer.ui.selected_square,
        cursor_coords: app.trainer.ui.cursor_coords,
        move_feedback: app.trainer.state.move_feedback.clone(),
    };

    board::render(
        frame,
        grid,
        &app.trainer.board,
        skin,
        &board_state,
        regions,
        &app.settings,
    );

    sidebar::render(frame, sidebar_block.inner(side_area), &app.trainer, skin);

    frame.render_widget(area_block, area);
    frame.render_widget(top_block, top);
    frame.render_widget(sidebar_block, side_area);
    frame.render_widget(bottom_block, bottom);
}
