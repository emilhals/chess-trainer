use ratatui::{
    style::{Color, Modifier, Style},
    text::{Line, Span},
};

pub fn line_gauge(ratio: f64, width: u16, filled_color: Color) -> Line<'static> {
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
