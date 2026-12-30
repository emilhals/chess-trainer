use ratatui::widgets::ListState;

use crate::state::{
    click_regions::{ClickRegions, ClickTarget},
    popup_state::{ConfirmationAction, PopupState, Popups},
};

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Views {
    #[default]
    Menu,
    Trainer,
}

pub struct UIState {
    pub current_view: Views,

    pub opening_list: ListState,
    pub selected_line: Option<usize>,

    pub popup: PopupState,
    pub confirmation_action: Option<ConfirmationAction>,

    pub regions: ClickRegions,
    pub hovered: Option<ClickTarget>,
    pub mouse_disabled: bool,
}

impl Default for UIState {
    fn default() -> Self {
        Self {
            current_view: Views::default(),
            opening_list: ListState::default().with_selected(Some(0)),
            selected_line: None,
            popup: PopupState::default(),
            confirmation_action: None,
            regions: ClickRegions::default(),
            hovered: None,
            mouse_disabled: false,
        }
    }
}

impl UIState {
    pub fn go_to_home_view(&mut self) {
        self.current_view = Views::Menu;
    }

    pub fn go_to_trainer_view(&mut self) {
        self.current_view = Views::Trainer;
    }

    pub fn toggle_settings_view(&mut self) {
        if self.popup.active_popup == Some(Popups::Settings) {
            self.popup.active_popup = None;
        } else {
            self.popup.active_popup = Some(Popups::Settings);
        }
    }
}
