use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::Paragraph,
};

use crate::{
    trainer::openings::Openings,
    ui::components::footer::{Hint, render_footer},
};

pub const TRAINER_HINTS: &[Hint] = &[("t", "hint"), ("c", "skin")];
pub const TRAINER_COMPLETED_HINTS: &[Hint] = &[("n", "next line"), ("r", "replay")];
pub const TRAINER_GLOBAL_HINTS: &[Hint] = &[("s", "settings"), ("q", "menu")];

pub fn render_top(
    frame: &mut Frame,
    area: Rect,
    opening_name: &str,
    current_line: usize,
    total_lines: usize,
    current_mode: &str,
) {
    let [left, right] = Layout::horizontal([Constraint::Min(0), Constraint::Length(7)])
        .horizontal_margin(1)
        .areas(area);

    let formatted_name = Openings::format_name(opening_name);

    let line = Line::from(vec![
        Span::styled("Chess Trainer", Style::default().fg(Color::Magenta)),
        Span::styled("  •  ", Style::default().add_modifier(Modifier::DIM)),
        Span::styled(formatted_name, Style::default()),
        Span::styled("  •  ", Style::default().add_modifier(Modifier::DIM)),
        Span::styled(
            format!("Line {} of {}", current_line + 1, total_lines),
            Style::default(),
        ),
    ]);

    frame.render_widget(line, left);
    frame.render_widget(
        Paragraph::new(format!(" {} ", current_mode.to_uppercase()))
            .black()
            .on_gray()
            .bold(),
        right,
    );
}

pub fn render_bottom(frame: &mut Frame, area: Rect, is_completed: bool) {
    if is_completed {
        render_footer(frame, area, TRAINER_COMPLETED_HINTS, TRAINER_GLOBAL_HINTS);
    } else {
        render_footer(frame, area, TRAINER_HINTS, TRAINER_GLOBAL_HINTS);
    }
}
