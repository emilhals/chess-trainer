use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

use crate::{skin::Skin, state::trainer_state::TrainerMode, trainer::Trainer};

pub fn render(frame: &mut Frame, area: Rect, trainer: &Trainer, skin: &Skin) {
    let Some((completed, total)) = trainer.progress() else {
        return;
    };
    if total == 0 {
        return;
    }

    let [_, label_area, bar_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(area);

    let [count_area, streak_area] =
        Layout::horizontal([Constraint::Min(0), Constraint::Length(10)]).areas(label_area);

    let current_move = (completed + 1).min(total);
    frame.render_widget(
        Paragraph::new(format!("Move {current_move} of {total}")),
        count_area,
    );

    if trainer.state.mode.selected_mode == TrainerMode::Drill {
        let current_streak = trainer.state.current_streak;

        frame.render_widget(
            Paragraph::new(format!("streak {current_streak}")),
            streak_area,
        );
    }

    let ratio = completed as f64 / total as f64;
    frame.render_widget(
        line_gauge(ratio, bar_area.width, skin.dark_square),
        bar_area,
    );
}

fn line_gauge(ratio: f64, width: u16, filled_color: Color) -> Line<'static> {
    let ratio = ratio.clamp(0.0, 1.0);

    let filled = (width as f64 * ratio).round() as usize;
    let unfilled = width as usize - filled;

    Line::from(vec![
        Span::styled("━".repeat(filled), Style::default().fg(filled_color)),
        Span::styled(
            "─".repeat(unfilled),
            Style::default().add_modifier(Modifier::DIM),
        ),
    ])
}
