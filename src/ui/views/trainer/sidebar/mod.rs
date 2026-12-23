pub mod moves;
pub mod progress;
pub mod prompt;

use ratatui::{
    Frame,
    layout::{Constraint, Flex, Layout, Rect},
    text::Line,
    widgets::{Paragraph, Wrap},
};

use crate::{
    skin::Skin,
    trainer::{Trainer, openings::Line as OpeningLine},
};

pub fn render(frame: &mut Frame, area: Rect, trainer: &Trainer, skin: &Skin) {
    let Some(line) = trainer.current_line() else {
        return;
    };

    let Some(instruction_height) = max_instruction_height(line, area.width) else {
        return;
    };

    let [progress_area, prompt_area, history_area] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length((instruction_height + 5) as u16), // +5 because of spacing
        Constraint::Length(20),
    ])
    .spacing(2)
    .flex(Flex::Start)
    .areas(area);

    progress::render(frame, progress_area, trainer, skin);
    prompt::render(frame, prompt_area, trainer, skin);
    moves::render(frame, history_area, trainer);
}

fn max_instruction_height(line: &OpeningLine, width: u16) -> Option<usize> {
    line.instructions
        .iter()
        .map(|instruction| {
            let lines = vec![
                Line::raw(instruction.play.as_str()),
                Line::raw(instruction.learn.as_str()),
            ];

            Paragraph::new(lines)
                .wrap(Wrap { trim: true })
                .line_count(width)
        })
        .max()
}
