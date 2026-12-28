use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Flex, Layout, Rect},
    style::{Modifier, Style, Stylize},
    widgets::Paragraph,
};

use crate::state::{
    click_regions::{ClickRegions, ClickTarget},
    trainer_state::TrainerMode,
};

pub fn render_mode_selector(
    frame: &mut Frame,
    area: Rect,
    regions: &mut ClickRegions,
    selected_mode: TrainerMode,
    hovered_mode: Option<TrainerMode>,
) {
    let [picker_area, description_area] = Layout::vertical([Constraint::Length(1); 2])
        .spacing(1)
        .areas(area);

    let [label, learn, drill] = Layout::horizontal([
        Constraint::Length(5),
        Constraint::Length(7),
        Constraint::Length(7),
    ])
    .flex(Flex::Center)
    .spacing(1)
    .areas(picker_area);

    let mode_paragraph = Paragraph::new("MODE")
        .alignment(Alignment::Center)
        .add_modifier(Modifier::DIM);
    frame.render_widget(mode_paragraph, label);

    for (mode, rect) in [(TrainerMode::Learn, learn), (TrainerMode::Drill, drill)] {
        let selected = mode == selected_mode;
        let hovered = hovered_mode == Some(mode);

        let text_style = mode_style(selected, hovered);

        let paragraph = Paragraph::new(mode.to_string().to_uppercase())
            .style(text_style)
            .alignment(Alignment::Center);
        frame.render_widget(paragraph, rect);
        regions.push(rect, ClickTarget::ModeOption(mode));
    }

    let description = match selected_mode {
        TrainerMode::Learn => "Learn opening lines one move at a time",
        TrainerMode::Drill => "Play random lines from memory",
    };
    frame.render_widget(
        Paragraph::new(description)
            .italic()
            .centered()
            .add_modifier(Modifier::DIM),
        description_area,
    );
}

fn mode_style(selected: bool, hovered: bool) -> Style {
    match (selected, hovered) {
        (true, _) => Style::new().black().on_gray().bold(),
        (false, true) => Style::default(),
        (false, false) => Style::default(),
    }
}
