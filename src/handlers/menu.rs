use crate::{
    app::App, handlers::handler::fallback_key_handler, input::Key,
    state::trainer_state::TrainerMode,
};

pub fn handle_menu_key(app: &mut App, key: Key) {
    let opening_list = &mut app.ui_state.opening_list;

    match key {
        Key::Tab | Key::Char('m') => {
            app.trainer.state.mode.toggle_mode();
        }

        Key::Up | Key::Char('k') => {
            opening_list.select_previous();
            app.ui_state.selected_line = None;
        }

        Key::Down | Key::Char('j') => {
            let count = app.trainer.openings.get_openings().count();
            if count > 0 {
                let next = app
                    .ui_state
                    .opening_list
                    .selected()
                    .map_or(0, |i| (i + 1).min(count - 1));
                app.ui_state.opening_list.select(Some(next));
                app.ui_state.selected_line = None;
            }
        }

        Key::Left | Key::Char('h') | Key::Right | Key::Char('l') => {
            if app.trainer.state.mode.selected_mode == TrainerMode::Drill {
                return;
            }

            let (Some(lines), Some(current)) = (app.selected_opening_lines(), app.line_to_start())
            else {
                return;
            };

            let target = match key {
                Key::Left | Key::Char('h') => current.saturating_sub(1),
                _ => (current + 1).min(lines.count - 1),
            };
            app.ui_state.selected_line = Some(target);
        }

        Key::Enter | Key::Char(' ') => {
            let Some(selected_opening) = opening_list.selected() else {
                return;
            };

            app.start_trainer(selected_opening);
        }

        _ => fallback_key_handler(app, key),
    }
}
