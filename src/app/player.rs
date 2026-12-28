use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Default, Debug)]
#[serde(default)]
pub struct PlayerData {
    pub highest_streak: u32,
    pub openings: HashMap<String, OpeningStats>,
}

impl PlayerData {
    pub fn best_streak(&self, opening_name: &str) -> u32 {
        self.openings
            .get(opening_name)
            .map_or(0, |opening| opening.highest_streak)
    }

    pub fn set_best_streak(&mut self, opening_name: &str, current_streak: u32) {
        let opening_stats = self.openings.entry(opening_name.to_string()).or_default();
        opening_stats.highest_streak = opening_stats.highest_streak.max(current_streak);
    }

    /// Amount of completed lines in the opening
    pub fn completed_lines(&self, opening_name: &str) -> usize {
        self.openings
            .get(opening_name)
            .map_or(0, OpeningStats::completed_lines)
    }

    pub fn is_line_completed(&self, opening_name: &str, line_name: &str) -> bool {
        self.openings
            .get(opening_name)
            .is_some_and(|opening| opening.lines.contains_key(line_name))
    }

    pub fn set_completed(&mut self, opening_name: &str, line_name: &str) {
        let opening_stats = self.openings.entry(opening_name.to_string()).or_default();
        let line_stats = opening_stats
            .lines
            .entry(line_name.to_string())
            .or_default();

        if line_stats.completed {
            return;
        }

        line_stats.completed = true;
    }
}

#[derive(Serialize, Deserialize, Default, Debug)]
pub struct OpeningStats {
    pub highest_streak: u32,
    pub lines: HashMap<String, LineStats>,
}

impl OpeningStats {
    pub fn completed_lines(&self) -> usize {
        self.lines.len()
    }

    pub fn is_line_completed(&self, line_name: &str) -> bool {
        self.lines.contains_key(line_name)
    }
}

#[derive(Serialize, Deserialize, Default, Debug)]
pub struct LineStats {
    pub completed: bool,
}
