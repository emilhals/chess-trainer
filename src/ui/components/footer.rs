use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    style::Stylize,
    text::{Line, Span},
    widgets::Paragraph,
};

pub type Hint = (&'static str, &'static str);

pub const GLOBAL_HINTS: &[Hint] = &[("s", "settings"), ("q", "quit")];

pub fn render_footer(frame: &mut Frame, area: Rect, left: &[Hint], right: &[Hint]) {
    let mut left = left.to_vec();
    let mut right = right.to_vec();

    loop {
        let needed = hints_line(&left).width() + hints_line(&right).width() + 2;
        if needed <= area.width as usize {
            break;
        }
        if left.len() > 1 {
            left.pop();
        } else if right.len() > 1 {
            right.remove(0);
        } else {
            break;
        }
    }

    let right_line = hints_line(&right);
    let [left_area, right_area] = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Length(right_line.width() as u16),
    ])
    .horizontal_margin(1)
    .spacing(2)
    .areas(area);

    frame.render_widget(Paragraph::new(hints_line(&left)), left_area);
    frame.render_widget(
        Paragraph::new(right_line).alignment(Alignment::Right),
        right_area,
    );
}

fn hints_line(hints: &[Hint]) -> Line<'static> {
    let mut spans = Vec::with_capacity(hints.len() * 3);
    for (i, (key, action)) in hints.iter().enumerate() {
        if i > 0 {
            spans.push(Span::raw(" ⋅ ").dim());
        }
        spans.push(Span::raw(*key).bold());
        spans.push(Span::raw(format!(" {action}")).dim());
    }
    Line::from(spans)
}
