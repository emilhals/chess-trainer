use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect, Spacing},
    style::{Color, Modifier, Style, Stylize},
    symbols::merge::MergeStrategy,
    text::{Line, Span},
    widgets::{Block, Borders, List, ListState, Padding, Paragraph},
};

use crate::{
    app::player::PlayerData,
    state::{
        click_regions::{ClickRegions, ClickTarget},
        trainer_state::TrainerMode,
    },
    trainer::openings::{Opening, Openings},
    ui::components::line_gauge::line_gauge,
};

#[derive(Debug, Clone, Copy)]
pub struct OpeningsView<'a> {
    pub player_data: &'a PlayerData,
    pub openings: &'a Openings,
    pub mode: TrainerMode,
    pub start_line: Option<usize>,
}

pub fn render_openings(
    frame: &mut Frame,
    area: Rect,
    regions: &mut ClickRegions,
    list_state: &mut ListState,
    openings_view: OpeningsView,
) {
    let [list_area, details_area] = Layout::horizontal([Constraint::Max(64), Constraint::Fill(1)])
        .spacing(Spacing::Overlap(1))
        .areas(area);

    let list_block = Block::new()
        .borders(Borders::TOP | Borders::RIGHT | Borders::BOTTOM)
        .border_style(Style::new().add_modifier(Modifier::DIM))
        .merge_borders(ratatui::symbols::merge::MergeStrategy::Exact)
        .padding(Padding::new(3, 3, 1, 0));
    let details_block = Block::new()
        .borders(Borders::TOP | Borders::BOTTOM)
        .border_style(Style::new().add_modifier(Modifier::DIM))
        .merge_borders(MergeStrategy::Exact)
        .padding(Padding::new(4, 3, 1, 0));

    let list_inner = list_block.inner(list_area);
    let details_inner = details_block.inner(details_area);
    frame.render_widget(list_block, list_area);
    frame.render_widget(details_block, details_area);

    render_list(frame, list_inner, list_state, regions, openings_view);
    render_details(frame, details_inner, list_state, openings_view);
}

fn render_list(
    frame: &mut Frame,
    area: Rect,
    state: &mut ListState,
    regions: &mut ClickRegions,
    openings_view: OpeningsView,
) {
    let [label_area, list_area] = Layout::vertical([Constraint::Length(1), Constraint::Min(0)])
        .spacing(1)
        .areas(area);
    frame.render_widget(
        Paragraph::new("OPENINGS").add_modifier(Modifier::DIM),
        label_area,
    );

    let OpeningsView {
        openings,
        player_data,
        ..
    } = openings_view;

    let mut items = vec![];
    for (opening_name, opening) in openings.get_openings() {
        items.push(item_line(opening, opening_name, player_data));
    }

    let list = List::new(items)
        .style(Color::White)
        .highlight_style(Style::new().on_gray().black())
        .scroll_padding(1);
    frame.render_stateful_widget(list, list_area, state);

    // Get the area for each opening and assign to `ClickRegions`
    let offset = state.offset();
    for (row, (index, _)) in openings
        .get_openings()
        .enumerate()
        .skip(offset)
        .take(list_area.height as usize)
        .enumerate()
    {
        let rect = Rect::new(list_area.x, list_area.y + row as u16, list_area.width, 1);

        regions.push(rect, ClickTarget::Opening(index));
    }
}

fn render_details(frame: &mut Frame, area: Rect, state: &ListState, openings_view: OpeningsView) {
    let OpeningsView {
        player_data,
        openings,
        mode,
        start_line,
    } = openings_view;

    let Some((opening_name, opening)) = state
        .selected()
        .and_then(|i| openings.get_opening_by_index(i))
    else {
        return;
    };

    let list_height = opening.lines.len() as u16 + 1;
    let [label_area, stats_area, list_area, proceed_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(2),
        Constraint::Length(list_height),
        Constraint::Length(3),
    ])
    .spacing(1)
    .areas(area);

    let formatted_name = Openings::format_name(opening_name);
    frame.render_widget(
        Paragraph::new(formatted_name.to_uppercase()).add_modifier(Modifier::DIM),
        label_area,
    );

    stats(frame, stats_area, opening, opening_name, player_data);
    line_list(
        frame,
        list_area,
        opening,
        opening_name,
        player_data,
        mode,
        start_line,
    );

    proceed(frame, proceed_area, mode, start_line);
}

fn item_line(opening: &Opening, opening_name: &str, player_data: &PlayerData) -> Line<'static> {
    let formatted_name = Openings::format_name(opening_name);
    let player = opening.player_color().fold_wb("White", "Black");

    let completed_lines = player_data.completed_lines(opening_name);
    let total_lines = opening.lines.len();

    let ratio = if total_lines == 0 {
        0.0
    } else {
        completed_lines as f64 / total_lines as f64
    };

    let mut spans = vec![
        Span::raw(format!(" {:<24}", formatted_name)),
        Span::raw(format!("{:<8}", player)),
    ];
    spans.extend(line_gauge(ratio, 8, Color::White).spans);
    spans.push(Span::raw(format!(
        " {:>2}/{:<2}",
        completed_lines, total_lines
    )));

    Line::from(spans)
}

fn stats(
    frame: &mut Frame,
    area: Rect,
    opening: &Opening,
    opening_name: &str,
    player_data: &PlayerData,
) {
    let [learn_area, drill_area] = Layout::vertical([Constraint::Length(1); 2]).areas(area);

    let [label_area, progress_area] =
        Layout::horizontal([Constraint::Length(9), Constraint::Fill(1)])
            .spacing(2)
            .areas(learn_area);
    frame.render_widget(
        Paragraph::new("Completed").add_modifier(Modifier::DIM),
        label_area,
    );

    let [gauge_area, label_area] =
        Layout::horizontal([Constraint::Length(20), Constraint::Length(7)])
            .spacing(2)
            .areas(progress_area);

    let completed_lines = player_data.completed_lines(opening_name);
    let total_lines = opening.lines.len();
    let ratio = if total_lines == 0 {
        0.0
    } else {
        completed_lines as f64 / total_lines as f64
    };

    frame.render_widget(
        line_gauge(ratio, gauge_area.width, Color::White),
        gauge_area,
    );
    frame.render_widget(
        Paragraph::new(format!("{}/{}", completed_lines, total_lines)),
        label_area,
    );

    let best_streak = player_data.best_streak(opening_name);
    let [label_area, streak_area] =
        Layout::horizontal([Constraint::Length(12), Constraint::Fill(1)])
            .spacing(2)
            .areas(drill_area);
    frame.render_widget(
        Paragraph::new("Drill streak").add_modifier(Modifier::DIM),
        label_area,
    );
    frame.render_widget(Paragraph::new(format!("best {best_streak}")), streak_area);
}

fn line_list(
    frame: &mut Frame,
    area: Rect,
    opening: &Opening,
    opening_name: &str,
    player_data: &PlayerData,
    mode: TrainerMode,
    start_line: Option<usize>,
) {
    let [label_area, list_area] =
        Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(area);

    frame.render_widget(
        Paragraph::new("LINES").add_modifier(Modifier::DIM),
        label_area,
    );

    let mut items = vec![];
    for (i, line) in opening.lines.iter().enumerate() {
        let is_completed = player_data.is_line_completed(opening_name, &line.name);
        let is_start = start_line == Some(i) && mode == TrainerMode::Learn;

        let (symbol, symbol_style, text_style) = if is_start {
            ("▶", Style::new().magenta(), Style::default().bold())
        } else if is_completed {
            ("✓", Style::new(), Style::new().green())
        } else {
            ("", Style::new(), Style::new())
        };

        let mut spans = vec![
            Span::styled(format!("{:<2}", symbol), symbol_style),
            Span::styled(format!(" Line {}", i + 1), text_style),
        ];

        if is_start && mode == TrainerMode::Learn {
            spans.push(Span::styled(" next", Style::default().dim()));
        }

        items.push(Line::from(spans));
    }

    let list = List::new(items)
        .style(Color::White)
        .highlight_style(Style::new().on_gray().black())
        .scroll_padding(1);

    frame.render_widget(list, list_area);
}

fn proceed(frame: &mut Frame, area: Rect, mode: TrainerMode, start_line: Option<usize>) {
    let action = match (mode, start_line) {
        (TrainerMode::Learn, Some(i)) => format!("learn line {}", i + 1),
        (TrainerMode::Learn, None) => "this opening has no lines".to_string(),
        (TrainerMode::Drill, _) => "play random lines from this opening".to_string(),
    };
    let line = Line::from(vec![Span::raw("enter ").bold(), Span::raw(action).dim()]);

    frame.render_widget(Paragraph::new(line), area);
}
