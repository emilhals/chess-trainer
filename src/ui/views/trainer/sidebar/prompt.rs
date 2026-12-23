use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Paragraph, Wrap},
};

use crate::{
    skin::Skin,
    state::trainer_state::{MoveFeedback, TrainerMode},
    trainer::Trainer,
    ui::widgets::kbd::{Kbd, render_kbds},
};

pub fn render(frame: &mut Frame, area: Rect, trainer: &Trainer, skin: &Skin) {
    let [label_area, response_area] =
        Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(area);

    let label = if !trainer.is_completed() {
        Paragraph::new("YOUR MOVE").add_modifier(Modifier::DIM)
    } else {
        Paragraph::new(Line::from(vec![
            Span::styled("✓ ", Style::default().fg(skin.feedback_correct).bold()),
            Span::styled(
                "LINE COMPLETE",
                Style::default().add_modifier(Modifier::DIM),
            ),
        ]))
    };

    frame.render_widget(label, label_area);

    match trainer.state.mode.selected_mode {
        TrainerMode::Learn => render_learn_prompt(frame, response_area, trainer, skin),
        TrainerMode::Drill => render_drill_prompt(frame, response_area, trainer, skin),
    }
}

fn render_learn_prompt(frame: &mut Frame, area: Rect, trainer: &Trainer, skin: &Skin) {
    let [instruction_area, feedback_area] =
        Layout::vertical([Constraint::Min(0), Constraint::Length(1)])
            .spacing(2)
            .areas(area);

    if trainer.is_completed() {
        render_complete(frame, instruction_area, trainer);
    } else {
        let (reason, action) = trainer.current_instruction();
        let lines = vec![
            Line::styled(action, Style::new().bold()),
            Line::default(),
            Line::styled(reason, Style::new().italic()),
        ];
        frame.render_widget(
            Paragraph::new(lines).wrap(Wrap { trim: true }),
            instruction_area,
        );

        render_feedback(frame, feedback_area, trainer, skin);
    }
}

fn render_drill_prompt(frame: &mut Frame, area: Rect, trainer: &Trainer, skin: &Skin) {
    let [label_area, feedback_area] = Layout::vertical([Constraint::Min(0), Constraint::Length(1)])
        .spacing(2)
        .areas(area);

    if trainer.is_completed() {
        render_complete(frame, label_area, trainer);
    } else {
        frame.render_widget(
            Paragraph::new("What do you think the next move is?")
                .bold()
                .wrap(Wrap { trim: true }),
            label_area,
        );

        render_feedback(frame, feedback_area, trainer, skin);
    }
}

fn render_feedback(frame: &mut Frame, area: Rect, trainer: &Trainer, skin: &Skin) {
    let Some(move_feedback) = &trainer.state.move_feedback else {
        return;
    };

    let bot_color = trainer
        .state
        .mode
        .selected_color
        .other()
        .fold_wb("White", "Black");

    let mut spans = vec![];
    match (move_feedback, trainer.state.mode.selected_mode) {
        (MoveFeedback::Incorrect(_), TrainerMode::Learn) => {
            spans.push(Span::styled(
                "✘ ",
                Style::default().fg(skin.feedback_incorrect).bold(),
            ));

            spans.push(Span::styled(
                "Wrong move, try again.",
                Style::default().bold(),
            ));
        }
        (MoveFeedback::BotReplied { player: _, bot }, TrainerMode::Learn) => {
            spans.push(Span::styled(
                format!("{bot_color} plays {bot}."),
                Style::default().add_modifier(Modifier::DIM),
            ));
        }

        (MoveFeedback::Correct(m), TrainerMode::Drill) => {
            spans.push(Span::styled(
                "✓ ",
                Style::default().fg(skin.feedback_correct).bold(),
            ));
            spans.push(Span::raw(format!("{m}")));
        }
        (MoveFeedback::Incorrect(_), TrainerMode::Drill) => {
            spans.push(Span::styled(
                "✘ ",
                Style::default().fg(skin.feedback_incorrect).bold(),
            ));

            spans.push(Span::styled(
                "Wrong move, try again.",
                Style::default().bold().add_modifier(Modifier::DIM),
            ));
        }
        (MoveFeedback::BotReplied { player, bot }, TrainerMode::Drill) => {
            let Some(player) = player else {
                return frame.render_widget(
                    Line::from(Span::styled(
                        format!("{bot_color} plays {bot}."),
                        Style::default().add_modifier(Modifier::DIM),
                    )),
                    area,
                );
            };

            spans.push(Span::styled(
                "✓ ",
                Style::default().fg(skin.feedback_correct).bold(),
            ));
            spans.push(Span::raw(format!("{player}")));
            spans.push(Span::styled(
                format!(" · {bot_color} plays {bot}."),
                Style::default().add_modifier(Modifier::DIM),
            ));
        }
        _ => {}
    }
    frame.render_widget(Line::from(spans), area);
}

fn render_complete(frame: &mut Frame, area: Rect, trainer: &Trainer) {
    let [detail_area, _, keys_area] = Layout::vertical([Constraint::Length(1); 3]).areas(area);

    let dim = Style::default().add_modifier(Modifier::DIM);

    let mistakes = trainer.state.wrong_moves;
    let is_drill = trainer.state.mode.selected_mode == TrainerMode::Drill;

    let mut detail = vec![Span::raw("  ")];
    match mistakes {
        0 => detail.push(Span::raw("no mistakes")),
        1 => detail.push(Span::raw("1 mistake")),
        n => detail.push(Span::raw(format!("{n} mistakes"))),
    }
    if is_drill {
        let streak = if mistakes == 0 {
            format!(
                "streak {} → {}",
                trainer.state.current_streak,
                trainer.state.current_streak + 1
            )
        } else {
            "streak reset".to_string()
        };
        detail.push(Span::styled(" · ", dim));
        detail.push(Span::raw(streak));
    }
    frame.render_widget(Line::from(detail), detail_area);

    if is_drill {
        if mistakes > 0 {
            render_kbds(
                frame,
                keys_area,
                vec![Kbd::default().key("r").content("retry")],
            );
        }
    } else {
        render_kbds(
            frame,
            keys_area,
            vec![
                Kbd::default().key("n").content("next line"),
                Kbd::default().key("r").content("replay"),
            ],
        );
    }
}
