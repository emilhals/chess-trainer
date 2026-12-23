use std::cmp::Ordering;

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{List, ListState},
};

use crate::{state::trainer_state::TrainerMode, trainer::Trainer};

#[derive(Debug, PartialEq)]
enum MoveState {
    Played,
    Current,
    Upcoming,
}

pub fn render(frame: &mut Frame, area: Rect, trainer: &Trainer) {
    let [label_area, moves_area] =
        Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(area);

    frame.render_widget(
        Span::styled("MOVES", Style::default().add_modifier(Modifier::DIM)),
        label_area,
    );

    match trainer.state.mode.selected_mode {
        TrainerMode::Learn => render_learn(frame, moves_area, trainer),
        TrainerMode::Drill => render_drill(frame, moves_area, trainer),
    }
}

fn render_learn(frame: &mut Frame, area: Rect, trainer: &Trainer) {
    let Some(line) = trainer.current_line() else {
        return;
    };

    let mut lines = vec![];
    let current_move_index = trainer.state.current_move_index;

    for (i, chunk) in line.san_moves().chunks(2).enumerate() {
        let white_index = i * 2;
        let black_index = white_index + 1;

        let mut spans = vec![Span::styled(
            format!("{:<4}", format!("{}.", i + 1)),
            Style::default().add_modifier(Modifier::DIM),
        )];

        match chunk {
            [white, black] => {
                let white_style = move_style(white_index, current_move_index);
                let black_style = move_style(black_index, current_move_index);

                spans.push(Span::styled(format!("{:<8}", white), white_style));
                spans.push(Span::styled(format!("{:<8}", black), black_style));
            }
            [white] => {
                let white_style = move_style(white_index, current_move_index);

                spans.push(Span::styled(format!("{:<8}", white), white_style));
            }
            _ => {}
        }

        lines.push(Line::from(spans));
    }

    let mut state = ListState::default();
    state.select(Some(current_move_index / 2));
    let list = List::new(lines)
        .highlight_style(Style::new().on_dark_gray())
        .scroll_padding(1);

    frame.render_stateful_widget(list, area, &mut state);
}

fn render_drill(frame: &mut Frame, area: Rect, trainer: &Trainer) {
    let Some(line) = trainer.current_line() else {
        return;
    };

    let mut lines = vec![];

    let current_move_index = trainer.state.current_move_index;

    for (i, chunk) in line.san_moves().chunks(2).enumerate() {
        if i >= current_move_index / 2 + 1 {
            break;
        }

        let white_index = i * 2;
        let black_index = white_index + 1;

        let mut spans = vec![Span::styled(
            format!("{:<4}", format!("{}.", i + 1)),
            Style::default().add_modifier(Modifier::DIM),
        )];

        match chunk {
            [white, black] => {
                let white_label = match move_state(white_index, current_move_index) {
                    MoveState::Current => "?",
                    MoveState::Upcoming => "",
                    MoveState::Played => white,
                };

                let black_label = match move_state(black_index, current_move_index) {
                    MoveState::Current => "?",
                    MoveState::Upcoming => "",
                    MoveState::Played => black,
                };

                let white_style = move_style(white_index, current_move_index);
                let black_style = move_style(black_index, current_move_index);

                spans.push(Span::styled(format!("{:<8}", white_label), white_style));
                spans.push(Span::styled(format!("{:<8}", black_label), black_style));
            }
            [white] => {
                let white_style = move_style(white_index, current_move_index);

                let white_label = match move_state(white_index, current_move_index) {
                    MoveState::Current => "?",
                    MoveState::Upcoming => "",
                    MoveState::Played => white,
                };

                spans.push(Span::styled(format!("{:<8}", white_label), white_style));
            }
            _ => {}
        }

        lines.push(Line::from(spans));
    }

    let mut state = ListState::default();
    state.select(Some(current_move_index / 2));
    let list = List::new(lines)
        .highlight_style(Style::new().on_dark_gray())
        .scroll_padding(1);

    frame.render_stateful_widget(list, area, &mut state);
}

fn move_style(move_index: usize, current_move_index: usize) -> Style {
    match move_state(move_index, current_move_index) {
        MoveState::Played => Style::default(),
        MoveState::Upcoming => Style::default().add_modifier(Modifier::DIM),
        MoveState::Current => Style::default().bold(),
    }
}

fn move_state(move_index: usize, current_move_index: usize) -> MoveState {
    match move_index.cmp(&current_move_index) {
        Ordering::Less => MoveState::Played,
        Ordering::Greater => MoveState::Upcoming,
        Ordering::Equal => MoveState::Current,
    }
}
