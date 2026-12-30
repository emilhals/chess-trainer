pub mod mode_selector;
pub mod openings;

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Flex, Layout, Rect},
    widgets::Paragraph,
};

use crate::{
    app::App,
    constants::LOGO,
    state::click_regions::{ClickRegions, ClickTarget},
    ui::{
        components::footer::{GLOBAL_HINTS, Hint, render_footer},
        views::menu::{
            mode_selector::render_mode_selector,
            openings::{OpeningsView, render_openings},
        },
    },
};

const MENU_HINTS: &[Hint] = &[
    ("enter", "start"),
    ("↑↓", "opening"),
    ("←→", "line"),
    ("tab", "mode"),
];

pub fn render(frame: &mut Frame, area: Rect, app: &mut App, regions: &mut ClickRegions) {
    let [header_area, body_area, footer_area] = Layout::vertical([
        Constraint::Length(10),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .areas(area);

    render_header(app, frame, header_area, regions);

    let start_line = app.line_to_start();
    render_openings(
        frame,
        body_area,
        regions,
        &mut app.ui_state.opening_list,
        OpeningsView {
            player_data: &app.player_data,
            openings: &app.trainer.openings,
            mode: app.trainer.state.mode.selected_mode,
            start_line,
        },
    );

    render_footer(frame, footer_area, MENU_HINTS, GLOBAL_HINTS);
}

fn render_header(app: &App, frame: &mut Frame, area: Rect, regions: &mut ClickRegions) {
    let [title_area, mode_area] = Layout::vertical([Constraint::Length(4), Constraint::Length(3)])
        .spacing(1)
        .flex(Flex::Center)
        .areas(area);

    let title_paragraph = Paragraph::new(LOGO).alignment(Alignment::Center);
    frame.render_widget(title_paragraph, title_area);

    let hovered_mode = match app.ui_state.hovered {
        Some(ClickTarget::ModeOption(mode)) => Some(mode),
        _ => None,
    };

    render_mode_selector(
        frame,
        mode_area,
        regions,
        app.trainer.state.mode.selected_mode,
        hovered_mode,
    );
}
